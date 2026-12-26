from __future__ import annotations

from pathlib import Path
from unittest.mock import AsyncMock, call, patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError, ServiceValidationError
from homeassistant.util.yaml import load_yaml_dict

from custom_components.esp_cat.api import PanelClient, PanelConnectionError, PanelResponseError
from custom_components.esp_cat.const import CONF_API_KEY, CONF_HOST, DOMAIN
from custom_components.esp_cat.inbox import Inbox, inbox_store, notice_pages
from custom_components.esp_cat.validation import vol

from .integration_support import VALID_DATA, _add_entry, _FakeRequestSession, _setup_with_push


@pytest.mark.asyncio
async def test_notification_reaches_selected_inbox_during_meeting(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "on")
    entry = await _add_entry(hass, options={"meeting_entity": "binary_sensor.meeting"})
    coordinator, _ = await _setup_with_push(hass, entry, monkeypatch)
    session = _FakeRequestSession(200, '{"id":7,"status":"blocked","remaining_ms":86400000}')
    monkeypatch.setattr("custom_components.esp_cat.inbox.secrets.randbelow", lambda _: 6)
    monkeypatch.setattr(coordinator.client, "_session", session)
    message = "äöüÄÖÜß°€|" + "€" * 140
    data = {"message": message, "duration_seconds": 86400}
    await hass.services.async_call(DOMAIN, "notify", data, blocking=True)
    ((method, url, kwargs),) = session.calls
    assert (method, url) == ("POST", "http://10.0.0.5:8080/v2/notify")
    assert kwargs["headers"] == {
        "X-Panel-Key": VALID_DATA[CONF_API_KEY],
        "Content-Type": "text/plain",
    }
    assert kwargs["allow_redirects"] is False
    assert kwargs["data"] == f"7|1|86400000|0|{message}".encode()
    await _add_entry(hass, data={**VALID_DATA, CONF_HOST: "10.0.0.6"})
    with pytest.raises(ServiceValidationError) as error:
        await hass.services.async_call(DOMAIN, "notify", data, blocking=True)
    assert error.value.translation_key == "multiple_entries"
    await hass.services.async_call(
        DOMAIN,
        "notify",
        {"entry_id": entry.entry_id, "duration_seconds": 1, "message": "|", "require_ack": True},
        blocking=True,
    )
    assert len(session.calls) == 1
    stored = await inbox_store(hass, entry.entry_id).async_load()
    assert stored and stored["items"][1]["message"] == "|"
    await coordinator.inbox.stop()


@pytest.mark.asyncio
async def test_invalid_notification_never_sent(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    coordinator, _ = await _setup_with_push(hass, entry, monkeypatch)
    session = _FakeRequestSession()
    monkeypatch.setattr(coordinator.client, "_session", session)
    bad: list[dict[str, object]] = [
        {"message": "no duration"},
        {"duration_seconds": 1},
        {"message": "ok", "duration_seconds": 3, "require_ack": "false"},
    ]
    bad.extend(
        {"message": message, "duration_seconds": 1}
        for message in ("", " ", "Ä" * 151, "Hi\n", "🛸", "😺" * 113, 5)
    )
    bad.extend(
        {"message": "ok", "duration_seconds": duration} for duration in (0, 86401, 1.5, True, "2")
    )
    for data in bad:
        with pytest.raises(vol.Invalid):
            await hass.services.async_call(DOMAIN, "notify", data, blocking=True)
    assert not session.calls


@pytest.mark.asyncio
async def test_inbox_pauses_keeps_ack_and_reopens(hass: HomeAssistant) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "one", client)
    replies = AsyncMock(
        side_effect=[
            (7, "showing", 5000),
            (7, "blocked", 3600),
            (7, "blocked", 3600),
            (7, "ready", 3600),
            (7, "showing", 3600),
            (7, "expired", 0),
            (8, "badge", 0),
            (8, "open", 0),
            (9, "showing", 5000),
            (9, "read", 0),
            (0, "empty", 0),
        ]
    )
    with patch.object(client, "async_notify", replies), patch("secrets.randbelow", return_value=6):
        await inbox.enqueue("Hi", 5, True)
        await inbox.sync()
        await inbox.sync()
        assert replies.call_args_list == [call("7|1|5000|1|Hi"), call("?"), call("?")]
        await inbox.stop()
        restored = Inbox(hass, "one", client)
        await restored.load()
        await restored.sync()
        assert replies.call_args == call("7|1|3600|1|Hi")
        await restored.sync()
        assert replies.call_args == call("8|1|0|0|")
        await restored.stop()
        pending = Inbox(hass, "one", client)
        await pending.load()
        await pending.sync()
        assert replies.call_args == call("9|1|5000|1|Hi")
        await pending.sync()
        assert replies.call_args == call("0")
        await pending.sync()
        assert replies.await_count == 11
        assert await inbox_store(hass, "one").async_load() == {"id": 0, "items": []}
        await pending.stop()


@pytest.mark.asyncio
async def test_full_queue_defer_fifo_and_expiry(hass: HomeAssistant) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "fifo", client)
    replies = AsyncMock(
        side_effect=[
            (1, "blocked", 1000),
            (1, "ready", 1000),
            (1, "showing", 1000),
            (1, "later", 0),
            (2, "showing", 1000),
            (2, "expired", 0),
            (3, "showing", 1000),
        ]
    )
    with patch.object(client, "async_notify", replies), patch("secrets.randbelow", return_value=0):
        for text in "ABCD":
            await inbox.enqueue(text, 1, False)
        with pytest.raises(HomeAssistantError) as error:
            await inbox.enqueue("E", 1, False)
        assert error.value.translation_key == "inbox_full"
        assert replies.await_count == 1
        await inbox.sync()
        assert replies.call_args == call("1|4|1000|0|A")
        await inbox.sync()
        assert replies.call_args == call("2|4|1000|0|B")
        await inbox.sync()
        assert replies.call_args == call("3|3|1000|0|C")
        stored = await inbox_store(hass, "fifo").async_load()
        assert stored and stored["items"][-1]["pending"]
        await inbox.stop()


@pytest.mark.asyncio
@pytest.mark.expected_log("inbox", "WARNING", "ESP Cat inbox delivery interrupted, retrying", 2)
async def test_retry_lost_response_and_clear_after_restart(
    hass: HomeAssistant, caplog: pytest.LogCaptureFixture
) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "offline", client)
    replies = AsyncMock(
        side_effect=[
            PanelConnectionError("private text"),
            PanelConnectionError("offline"),
            (1, "showing", 1000),
            (1, "expired", 0),
            PanelConnectionError("offline"),
            PanelConnectionError("offline"),
            (0, "empty", 0),
        ]
    )
    with patch.object(client, "async_notify", replies), patch("secrets.randbelow", return_value=0):
        await inbox.enqueue("private text", 1, False)
        await inbox.sync()
        assert replies.call_args_list == [call("1|1|1000|0|private text")] * 3
        await inbox.sync()
        await inbox.stop()
        restored = Inbox(hass, "offline", client)
        await restored.load()
        await restored.sync()
        await restored.sync()
        assert replies.call_args_list[-2:] == [call("0"), call("0")]
        assert replies.await_count == 7
        messages = [
            record.getMessage()
            for record in caplog.records
            if record.name.startswith("custom_components.esp_cat")
        ]
        assert messages and all("private text" not in text for text in messages)
        await restored.stop()


@pytest.mark.asyncio
async def test_invalid_panel_reply() -> None:
    for body in (
        "",
        "[]",
        "{}",
        '{"id":true,"status":"empty","remaining_ms":0}',
        '{"id":1,"status":"other","remaining_ms":0}',
    ):
        client = PanelClient(_FakeRequestSession(200, body), "panel", 8080, "test")
        with pytest.raises(PanelResponseError):
            await client.async_notify("?")


def test_notification_form_requires_duration_without_a_default() -> None:
    path = Path(__file__).parents[1] / "custom_components/esp_cat/services.yaml"
    fields = load_yaml_dict(path)["notify"]["fields"]
    assert fields["entry_id"]["selector"]["config_entry"]["integration"] == DOMAIN
    assert fields["message"]["required"] is True
    assert fields["require_ack"]["default"] is False
    duration = fields["duration_seconds"]
    assert duration["required"] is True and "default" not in duration
    limits = duration["selector"]["number"]
    assert (limits["min"], limits["max"], limits["step"]) == (1, 86400, 1)


@pytest.mark.expected_log(
    "inbox", "ERROR", "ESP Cat panel rejected notification 4294967295, skipping", 1
)
async def test_max_notice_and_permanent_rejection(hass: HomeAssistant) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "bounds", client)
    with (
        patch.object(
            client,
            "_request",
            side_effect=[
                (200, '{"id":4294967295,"status":"blocked","remaining_ms":86400000}'),
                (200, '{"id":0,"status":"empty","remaining_ms":0}'),
                (400, ""),
                (200, '{"id":1,"status":"showing","remaining_ms":5000}'),
            ],
        ) as send,
        patch("secrets.randbelow", return_value=4294967294),
    ):
        await inbox.enqueue("€" * 150, 86400, True)
        assert len(send.call_args.kwargs["data"]) == 474
        await inbox.enqueue("next", 5, False)
        await inbox.sync()
        assert send.call_args.kwargs["data"] == b"1|1|5000|0|next"
    await inbox.stop()


def test_long_pages_preserve_content_and_bound_every_frame() -> None:
    text = ("Grüße, Paul! ❤️ 📰 🚀 😸 | ;: " * 200).strip()
    pages = notice_pages(text)
    assert len(pages) > 20
    assert " ".join(page.text.replace("\n", " ") for page in pages) == text.replace("\ufe0f", "")
    for page in pages:
        assert len(page.text.encode()) <= 420
        assert 1 <= len(page.text.splitlines()) <= 6
        assert all(len(line) <= 21 for line in page.text.splitlines())
    with pytest.raises(ValueError, match="6000"):
        notice_pages("x" * 6001)


@pytest.mark.asyncio
async def test_page_turn_persists_through_later_restart_and_automatic_advance(
    hass: HomeAssistant,
) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "paged", client)
    replies = AsyncMock(
        side_effect=[
            (7, "showing", 60000),
            (7, "next", 59000),
            (8, "showing", 59000),
            (8, "later", 58000),
            (9, "badge", 0),
            (9, "open", 0),
            (10, "showing", 60000),
            (10, "prev", 58500),
            (11, "showing", 58500),
            (11, "showing", 35000),
            (12, "showing", 35000),
            (12, "read", 33000),
            (0, "empty", 0),
        ]
    )
    text = "# News\n**Paul**\n*Bahn*\nD\nE\nF\nSecond"
    with patch.object(client, "async_notify", replies), patch("secrets.randbelow", return_value=6):
        await inbox.enqueue(text, 60, True, automatic=True)
        assert inbox._timer is not None and inbox._timer.when() - hass.loop.time() <= 0.10
        assert replies.call_args == call("7|1|60000|p15:1:2:3:4|News\nPaul\nBahn\nD\nE\nF")
        await inbox.sync()
        assert replies.call_args == call("8|1|59000|p15:2:2:0:0|Second")
        await inbox.sync()
        assert replies.call_args == call("9|1|0|0|")
        await inbox.stop()
        restored = Inbox(hass, "paged", client)
        await restored.load()
        await restored.sync()
        assert replies.call_args == call("10|1|60000|p15:2:2:0:0|Second")
        await restored.sync()
        assert replies.call_args == call("11|1|58500|p15:1:2:3:4|News\nPaul\nBahn\nD\nE\nF")
        await restored.sync()
        assert replies.call_args == call("12|1|35000|p15:2:2:0:0|Second")
        await restored.sync()
        assert replies.call_args == call("0")
        await restored.stop()


@pytest.mark.asyncio
async def test_prefetch_next_without_losing_page_or_repeating_a_read(hass: HomeAssistant) -> None:
    session = _FakeRequestSession()
    client = PanelClient(session, "panel", 8080, "test")
    inbox = Inbox(hass, "cache", client)
    inbox.cache_enabled = True
    replies = AsyncMock(
        side_effect=[
            (7, "showing", 60000),
            (7, "showing", 59900),
            (7, "showing", 59000),
            (7, "showing", 58900),
            (7, "later", 57000),
            (8, "badge", 0),
        ]
    )
    with patch.object(client, "async_notify", replies), patch("secrets.randbelow", return_value=6):
        client.notice_page = 1
        await inbox.enqueue("A\nB\nC\nD\nE\nF\nG\nH\nI\nJ\nK\nL\nM", 60, True, rich=True)
        assert replies.call_args == call("+7|60000|p15:2:3:0:0|G\nH\nI\nJ\nK\nL")
        client.notice_page = 2
        await inbox.sync()
        assert replies.call_args == call("+7|59000|p15:3:3:0:0|M")
        client.notice_page = 3
        await inbox.sync()
        assert replies.call_args == call("8|1|0|0|")
        await inbox.stop()
    restored = Inbox(hass, "cache", client)
    await restored.load()
    assert restored._items[0].page == 2 and restored._items[0].pending
    await restored.stop()
