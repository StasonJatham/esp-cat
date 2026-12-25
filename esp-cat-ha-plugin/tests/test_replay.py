from __future__ import annotations

import asyncio
import json
from collections.abc import Callable
from unittest.mock import AsyncMock, MagicMock, patch

import pytest
from homeassistant.components.http.server import HomeAssistantHTTP
from homeassistant.components.mqtt import ReceiveMessage
from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant

from custom_components.esp_cat import replay
from custom_components.esp_cat.api import PanelClient
from custom_components.esp_cat.config_schema import clean_entities
from custom_components.esp_cat.protocol.config import replay_errors

from .integration_support import _add_entry, _flat_options, _setup_with_push

SETTINGS = {"replay_camera": "front", "replay_zone": "door", "replay_topic": "home/reviews"}
CLIP = b"\x00\x00\x00 ftypisom"


def event(**overrides: object) -> str:
    after = {
        "camera": "front",
        "severity": "alert",
        "id": "test",
        "start_time": 100.4,
        "end_time": 100.4,
        "data": {"objects": ["person"], "zones": ["door"]},
    }
    return json.dumps({"type": "end", "after": after | overrides})


def test_replay_configuration_and_window() -> None:
    config = clean_entities(SETTINGS)
    assert all(config[key] == value for key, value in SETTINGS.items())
    assert not replay_errors(config)
    assert replay_errors({"replay_camera": "../front", "replay_topic": "#"}) == dict.fromkeys(
        SETTINGS, "invalid_replay"
    )
    assert replay.review(event(), "front", "door") == ("test", 98, 103)
    assert replay.review(event(end_time=500), "front", "door") == ("test", 98, 502)
    for payload in (
        "{}",
        "bad",
        event(camera="other"),
        event(severity="detection"),
        event(data={"objects": ["cat"], "zones": ["door"]}),
        event(data={"objects": ["person"], "zones": ["back"]}),
        event(data={"objects": "person", "zones": ["door"]}),
        event(end_time=None),
        event(end_time=False),
        event(end_time=90),
        event().replace('"end"', '"new"'),
    ):
        assert replay.review(payload, "front", "door") is None


async def test_exact_mqtt_subscription(hass: HomeAssistant) -> None:
    hass.config.components.add("mqtt")
    deliveries: asyncio.Queue[bytes] = asyncio.Queue()
    detach = MagicMock()
    message = ReceiveMessage("home/reviews", event(), 0, False, "home/reviews", 100.5)
    with (
        patch("homeassistant.components.mqtt.async_subscribe", return_value=detach) as attach,
        patch.object(replay, "preview", return_value=CLIP) as fetch,
    ):
        await replay.subscribe(hass, {}, deliveries.put_nowait)
        attach.assert_not_called()
        unsubscribe = await replay.subscribe(hass, SETTINGS, deliveries.put_nowait)
        assert attach.await_args is not None
        assert attach.await_args.args[1] == "home/reviews"
        receive: Callable[[ReceiveMessage], None] = attach.await_args.args[2]
        receive(ReceiveMessage("home/reviews", event(), 0, True, "home/reviews", 100.5))
        receive(message)
        receive(message)
        async with asyncio.timeout(1):
            assert await deliveries.get() == CLIP
        fetch.assert_awaited_once_with(hass, "front", 98, 103)
        assert deliveries.empty()
        unsubscribe()
        detach.assert_called_once_with()


async def test_long_event_already_played_never_fetches(hass: HomeAssistant) -> None:
    hass.config.components.add("mqtt")
    with (
        patch("homeassistant.components.mqtt.async_subscribe", return_value=MagicMock()) as attach,
        patch.object(replay, "preview") as fetch,
    ):
        stop = await replay.subscribe(
            hass, SETTINGS, MagicMock(), lambda start, end: start <= 101 <= end
        )
        assert attach.await_args is not None
        receive: Callable[[ReceiveMessage], None] = attach.await_args.args[2]
        receive(
            ReceiveMessage("home/reviews", event(end_time=180), 0, False, "home/reviews", 180.0)
        )
        await asyncio.sleep(0)
        fetch.assert_not_called()
        stop()


async def test_preview_uses_only_configured_frigate() -> None:
    hass = MagicMock()
    entry = MagicMock(
        state=ConfigEntryState.LOADED, entry_id="test", data={"url": "https://nvr.local/"}
    )
    hass.config_entries.async_entries.return_value = [entry]
    client = AsyncMock()
    client.get_auth_headers.return_value = {"Authorization": "Bearer test"}
    hass.data = {"frigate": {"test": {"client": client}}}
    response = MagicMock(status=200, content_length=None)
    response.content.iter_chunked.return_value.__aiter__.return_value = [CLIP[:4], CLIP[4:]]
    with patch.object(replay, "async_get_clientsession") as session:
        get = session.return_value.get
        get.return_value.__aenter__.return_value = response
        assert await replay.preview(hass, "../front", 20, 200) is None
        get.assert_not_called()
        assert await replay.preview(hass, "front", 20, 200) == CLIP
        assert get.call_args.args[0] == "https://nvr.local/api/front/start/140/end/200/preview.mp4"
        assert get.call_args.kwargs["allow_redirects"] is False
        assert get.call_args.kwargs["headers"] == client.get_auth_headers.return_value
        response.content_length = replay.MAX_BYTES + 1
        assert await replay.preview(hass, "front", 140, 200) is None
        response.content_length = None
        client.async_get_reviews.return_value = [{}, json.loads(event())["after"]]
        assert await replay.latest(hass, "front", "door") == CLIP
        assert await replay.latest(hass, "front", "elsewhere") is None
        with patch.object(replay, "last_detection", return_value=200):
            assert await replay.latest(hass, "front", "door", "binary_sensor.perimeter") == CLIP
            assert get.call_args.args[0].endswith("/start/194/end/204/preview.mp4")
        response.content.iter_chunked.return_value.__aiter__.return_value = [
            CLIP,
            bytes(replay.MAX_BYTES),
        ]
        assert await replay.preview(hass, "front", 140, 200) is None


async def test_replay_loops_bounded_frames(monkeypatch: pytest.MonkeyPatch) -> None:
    first = bytes(replay.FRAME_BYTES)
    second = bytes([32]) * replay.FRAME_BYTES
    process = MagicMock(returncode=0, communicate=AsyncMock(return_value=(first + second, b"")))
    monkeypatch.setattr(replay, "DURATION_SECONDS", 1)
    with patch("asyncio.create_subprocess_exec", return_value=process) as spawn:
        assert [x async for x in replay.frames(b"bad")] == []
        spawn.assert_not_called()
        assert [x async for x in replay.frames(CLIP)] == [first, second, first]
        process.communicate.assert_awaited_once_with(CLIP)


async def test_completed_review_starts_and_expires_panel_session(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.config.components.update({"http", "mqtt"})
    hass.http = HomeAssistantHTTP(hass, None, None, None, None, 8123, [], "modern")
    hass.states.async_set("binary_sensor.meeting", "off")
    entry = await _add_entry(hass, options=_flat_options(**SETTINGS))
    commands: asyncio.Queue[bytes] = asyncio.Queue()
    assert replay.DURATION_SECONDS == 60
    monkeypatch.setattr(replay, "DURATION_SECONDS", 1)
    with (
        patch("homeassistant.components.mqtt.async_subscribe", return_value=MagicMock()) as attach,
        patch.object(replay, "preview", return_value=CLIP) as fetch,
        patch.object(PanelClient, "async_visitor", side_effect=commands.put),
    ):
        await _setup_with_push(hass, entry, monkeypatch)
        assert attach.await_args is not None
        topic = SETTINGS["replay_topic"]
        assert attach.await_args.args[1] == topic
        receive: Callable[[ReceiveMessage], None] = attach.await_args.args[2]
        message = ReceiveMessage(topic, event(), 0, False, topic, 100.5)
        receive(message)
        async with asyncio.timeout(3):
            token = await commands.get()
            visitor = entry.runtime_data.visitor
            assert visitor.authorized(token) and visitor.clip == CLIP
            receive(message)
            assert await commands.get() == b""
            assert visitor.clip is None and not visitor.authorized(token)
            fetch.assert_awaited_once_with(hass, "front", 98, 103)
        assert await hass.config_entries.async_unload(entry.entry_id)
