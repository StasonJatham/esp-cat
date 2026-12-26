from __future__ import annotations

from unittest.mock import AsyncMock, patch

import pytest
from homeassistant.core import HomeAssistant

from custom_components.esp_cat.ai import AiClient
from custom_components.esp_cat.const import DOMAIN
from custom_components.esp_cat.presentation_playback import Channel
from custom_components.esp_cat.presentation_service import bind_contact

from .integration_support import _add_entry, _caps_payload, _flat_options, _setup_with_caps


async def test_present_api_and_ai(hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    entry = await _add_entry(
        hass,
        options=_flat_options(
            room_theme="berlin", ai_base_url="http://localhost:11434/v1", ai_model="test"
        ),
    )
    caps = _caps_payload()
    caps["features"].extend(
        ["rooms_v1", "idle_v1", "presentation_v3", "notice_pages_v1", "bubble_hex_v1"]
    )
    c, push, post = await _setup_with_caps(hass, entry, monkeypatch, caps)
    doc = {
        "version": 3,
        "widget": {"type": "rich_text", "content": "# Hallo\\n**Paul!**"},
        "speech": {"text": "Gut, danke! 😺"},
        "character": {"action": "wave"},
    }
    manual = await hass.services.async_call(
        DOMAIN, "present", {"document": doc, "preview": True}, blocking=True, return_response=True
    )
    assert manual and manual["valid"]
    push.assert_not_awaited()
    invalid = {"version": 3, "widget": {"content": "unknown 🛸"}}
    responses = AsyncMock(side_effect=[invalid, doc])
    with patch.object(AiClient, "async_generate_object", responses):
        result = await hass.services.async_call(
            DOMAIN, "present", {"input": "Hallo Paul!"}, blocking=True, return_response=True
        )
    assert result and result["document"] == manual["document"] and result["dispatched"]
    assert responses.await_count == 2
    assert ",Z" in str(push.await_args) and "$0" in str(push.await_args)
    post.assert_awaited_once()
    hass.states.async_set("binary_sensor.meeting", "on")
    await hass.async_block_till_done()
    assert not c.timers.bulletin and not c.timers.speech and c.playback.task is None


def test_touch_and_deadlines() -> None:
    channel = Channel.create([("a", 3000), ("b", 3000), ("c", 3000)], {}, 10, 9000)
    assert channel.frame(16.1, 0)[0] == "c"
    assert channel.frame(17, -1)[0] == "b"
    assert channel.frame(18, 1)[0] == "c"
    assert not channel.frame(19, 0)[0]


def test_device_label_and_state_are_bound_to_actual_contact() -> None:
    doc = {"speech": {"text": "Window open"}}
    key = "binary_sensor.fenster_buero_gross_oeffnung"
    bind_contact(
        doc,
        {
            "input": {"entity_id": key, "state": "open"},
            "entities": {
                key: {
                    "state": "off",
                    "attributes": {"friendly_name": "Öffnung", "device_class": "opening"},
                }
            },
        },
        "de",
    )
    assert doc["widget"]["content"] == "# Fenster Büro Groß\n**Geschlossen**"
    assert "speech" not in doc
    bind_contact(doc, {"input": {"device": "Kellerfenster West", "state": "closed"}}, "de")
    assert doc["widget"]["content"] == "# Kellerfenster West\n**Zu**"


async def test_summary_corrects_invented_values_and_rejects_bad_schema_before_ai(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(
        hass,
        options=_flat_options(
            room_theme="berlin", ai_base_url="http://localhost:11434/v1", ai_model="test"
        ),
    )
    caps = _caps_payload()
    caps["features"].extend(["rooms_v1", "idle_v1", "presentation_v3"])
    await _setup_with_caps(hass, entry, monkeypatch, caps)
    doc = {"version": 3, "widget": {"content": "Der Zug kommt später.", "overflow": "summarize"}}
    responses = AsyncMock(
        side_effect=[{"text": "10 Minuten!"}, {"text": "Unbekannt 🛸"}, {"text": "Zug verspätet"}]
    )
    with (
        patch.object(AiClient, "async_generate_object", responses),
        patch("custom_components.esp_cat.presentation_service._LOGGER.warning") as rejected,
    ):
        bad = await hass.services.async_call(
            DOMAIN,
            "present",
            {"document": {**doc, "service": "bad"}, "preview": True},
            blocking=True,
            return_response=True,
        )
        rejected.assert_called_once()
        assert bad and not bad["valid"]
        errors = bad["errors"]
        assert isinstance(errors, list) and isinstance(errors[0], dict)
        assert errors[0]["path"] == "document.service"
        responses.assert_not_awaited()
        result = await hass.services.async_call(
            DOMAIN,
            "present",
            {"document": doc, "preview": True},
            blocking=True,
            return_response=True,
        )
        assert result and result["valid"]
        diag, document = result["diagnostics"], result["document"]
        assert isinstance(diag, dict) and diag["repairs"] == 2
        assert isinstance(document, dict) and isinstance(document["widget"], dict)
        assert document["widget"]["content"] == "Zug verspätet"
        assert responses.await_count == 3


def test_manual_pages_poll_only_while_active() -> None:
    channel = Channel.create(
        [("a", 3000), ("b", 3000)], {"pagination": {"automatic": False}}, 0, 9000
    )
    assert channel.frame(0, 0) == ("a", 0.18)
    assert channel.frame(1, 1)[0] == "b"
    assert channel.frame(2, -1)[0] == "a"
    assert channel.frame(9, 1) == ("", float("inf"))
