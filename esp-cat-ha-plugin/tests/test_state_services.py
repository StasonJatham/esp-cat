from __future__ import annotations

import json
import time
from datetime import UTC, datetime
from unittest.mock import AsyncMock, patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError

from custom_components.esp_cat.api import PanelConnectError, PanelConnectionError
from custom_components.esp_cat.const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_MODEL,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TIMEOUT_SECONDS,
    CONF_PANEL_WIDGETS,
    DOMAIN,
)
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics
from custom_components.esp_cat.dispatch import _send_v2_state_payload
from custom_components.esp_cat.protocol import PanelTimers
from custom_components.esp_cat.widgets import default_profile

from .integration_support import (
    _ack,
    _add_entry,
    _caps_payload,
    _FakeSession,
    _flat_options,
    _last_path,
    _setup_with_caps,
    _setup_with_push,
    _widget_caps_payload,
)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("theme", "prefix"),
    [("berlin", "@"), ("mountains", "@M"), ("retreat", "@P"), ("office", "@O"), ("sign", "@D")],
)
async def test_room_weather_subscription(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, theme: str, prefix: str
) -> None:
    widgets = default_profile()
    widgets["1"].update(type="weather", entity_id="sensor.outdoor", text="Berlin")
    options = _flat_options(
        panel_widgets=widgets,
        room_theme=theme,
        room_weather_entity="weather.local",
        weather_warning_entity="sensor.warning",
        pollen_entity="sensor.pollen",
        rain_entity="sensor.conditions",
    )
    entry = await _add_entry(hass, options=options)
    hass.states.async_set("sensor.outdoor", "8")
    hass.states.async_set("sensor.conditions", "cloudy")
    hass.states.async_set("weather.local", "sunny")
    caps = _widget_caps_payload()
    caps["features"].extend(["rooms_v1", "weather_fx_v1"])
    if theme in ("retreat", "office", "sign"):
        caps["features"].append("layouts_v1")
    if theme == "mountains":
        caps["features"].append("mountains_v1")
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    await coordinator.async_push()
    assert "WXS8_BERLIN" in _last_path(push)
    hass.states.async_set("weather.local", "rainy")
    await hass.async_block_till_done()
    path = _last_path(push)
    signals = path.split("/")[12]
    assert signals.startswith(prefix) and signals[len(prefix) + 1] == "R"
    assert "WXR8_BERLIN" in path
    hass.states.async_set("weather.local", "snowy-rainy")
    await hass.async_block_till_done()
    assert _last_path(push).split("/")[12][len(prefix) + 1] == "M"
    hass.states.async_set("sensor.warning", "3")
    await hass.async_block_till_done()
    assert _last_path(push).split("/")[12][len(prefix) + 1 : len(prefix) + 4] == "M~3"
    for value, expected in (
        ("1", ".1"),
        ("1.5", ".2"),
        ("hoch", ".3"),
        ("unknown", ""),
        ("92", ""),
        ("0", ""),
    ):
        hass.states.async_set("sensor.pollen", value)
        await hass.async_block_till_done()
        assert (
            _last_path(push)
            .split("/")[12][len(prefix) + 1 :]
            .split("!")[0]
            .startswith("M~3" + expected)
        )
        assert ("." in _last_path(push).split("/")[12]) == bool(expected)
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_widget_snapshot_values_push_segment_and_state_listeners(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("sensor.legacy_temp", "99", {"unit_of_measurement": "°C"})
    hass.states.async_set("sensor.room_temp", "27.4", {"unit_of_measurement": "°C"})
    hass.states.async_set("sensor.co2", "812", {"unit_of_measurement": "ppm"})
    hass.states.async_set("binary_sensor.window_open_recommended", "on")
    widgets = default_profile()
    widgets["5"].update(
        {
            "entity_id": "sensor.room_temp",
            "label": "ROOM_TMP",
            "alert_entity": "binary_sensor.window_open_recommended",
        }
    )
    widgets["6"].update(
        {
            "entity_id": "sensor.co2",
            "label": "CO2",
            "icon": "co2",
        }
    )
    options = _flat_options(
        **{
            CONF_PANEL_WIDGETS: widgets,
            "temperature_entity": "sensor.legacy_temp",
            "humidity_entity": "sensor.legacy_humidity",
        }
    )
    entry = await _add_entry(hass, options=options)
    coordinator, push, _post_state = await _setup_with_caps(
        hass, entry, monkeypatch, _widget_caps_payload()
    )
    snapshot = coordinator.capabilities_snapshot()
    assert snapshot["widgets_supported"] is True
    assert snapshot["widget_types"] == [
        "clock",
        "calendar",
        "room_status",
        "pet",
        "meeting",
        "sensor",
    ]
    assert snapshot["widget_slots"] == list(range(9))
    assert snapshot["max_widget_bytes"] == 512

    await coordinator.async_push()
    path = _last_path(push)
    parts = path.lstrip("/").split("/")
    assert len(parts) == 14
    segment = parts[13]
    assert "0=clock:" in segment
    assert "2=room_status:-" in segment
    assert "3=pet:-" in segment
    assert "4=meeting:-" in segment
    assert "5=sensor:27.4:C:thermo:ROOM_TMP:1" in segment
    assert "6=sensor:812:ppm:co2:CO2:0" in segment
    assert "99" not in segment
    assert len(segment.encode("ascii")) <= 512

    built = coordinator._build_snapshot()
    assert built["sensor.room_temp"]["state"] == "27.4"
    assert built["sensor.room_temp"]["attributes"]["unit_of_measurement"] == "°C"
    assert built["sensor.co2"]["state"] == "812"
    assert built["binary_sensor.window_open_recommended"]["state"] == "on"

    push.reset_mock()
    hass.states.async_set("binary_sensor.window_open_recommended", "off")
    await hass.async_block_till_done()
    assert push.await_count >= 1
    last_segment = _last_path(push).lstrip("/").split("/")[13]
    assert "5=sensor:27.4:C:thermo:ROOM_TMP:0" in last_segment

    push.reset_mock()
    hass.states.async_set("sensor.room_temp", "28.2", {"unit_of_measurement": "°C"})
    await hass.async_block_till_done()
    assert push.await_count >= 1
    last_segment = _last_path(push).lstrip("/").split("/")[13]
    assert "5=sensor:28.2:C:thermo:ROOM_TMP:0" in last_segment

    push.reset_mock()
    hass.states.async_set("sensor.co2", "unknown", {"unit_of_measurement": "ppm"})
    await hass.async_block_till_done()
    assert push.await_count >= 1
    last_segment = _last_path(push).lstrip("/").split("/")[13]
    assert "6=sensor:-:ppm:co2:CO2:0" in last_segment
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_legacy_caps_omit_widget_segment_until_negotiated_widgets(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("sensor.temp", "21.8", {"unit_of_measurement": "°C"})
    entry = await _add_entry(
        hass,
        options=_flat_options(
            **{
                CONF_PANEL_WIDGETS: default_profile(),
                "temperature_entity": "sensor.temp",
            }
        ),
    )
    coordinator, push, _post_state = await _setup_with_caps(
        hass, entry, monkeypatch, _caps_payload()
    )
    assert coordinator.capabilities_snapshot()["widgets_supported"] is False
    await coordinator.async_push()
    legacy_parts = _last_path(push).lstrip("/").split("/")
    assert len(legacy_parts) == 13
    assert "=" not in legacy_parts[-1]

    monkeypatch.setattr(
        coordinator.client,
        "async_get_caps",
        AsyncMock(return_value=_widget_caps_payload()),
    )
    await coordinator.async_refresh_capabilities()
    assert coordinator.capabilities_snapshot()["widgets_supported"] is True
    push.reset_mock()
    await coordinator.async_push()
    widget_parts = _last_path(push).lstrip("/").split("/")
    assert len(widget_parts) == 14
    assert widget_parts[13].startswith("0=clock:")
    assert "5=sensor:21.8:C:thermo::0" in widget_parts[13]
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_v2_capabilities_state_dispatch_acks_preview_and_duration_sync(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    coordinator, _push, post_state = await _setup_with_caps(
        hass, entry, monkeypatch, _caps_payload()
    )
    assert coordinator.capabilities_negotiated is True
    snapshot = coordinator.capabilities_snapshot()
    assert snapshot["negotiated"] is True
    assert snapshot["state_wire_enabled"] is True
    assert "celebrate" in snapshot["animations"]

    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "intensity": 60}},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert result["protocol"] == "v2-state"
    assert result["status"] == 200
    assert result["outcome"] == "played"
    assert result["received"] is True and result["accepted"] is True and result["played"] is True
    assert result["reason"] == "started"
    assert result["dispatched"] is True
    assert isinstance(result["payload"], str)
    assert result["payload"].startswith("v2|happy|wave|60|0|100|")
    assert post_state.await_count == 1
    assert post_state.await_args is not None
    sent_payload = post_state.await_args.args[0]
    assert sent_payload == result["payload"]

    post_state.reset_mock()
    post_state.return_value = _ack(409, False, False, "meeting")
    rejected = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "intensity": 70}},
        blocking=True,
        return_response=True,
    )
    assert rejected is not None
    assert rejected["status"] == 409
    assert rejected["outcome"] == "rejected"
    assert rejected["dispatched"] is False
    assert rejected["received"] is True
    assert rejected["accepted"] is False and rejected["played"] is False
    assert rejected["reason"] == "meeting"

    post_state.return_value = _ack(200, False, False, "no_reaction")
    no_react = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "intensity": 71}},
        blocking=True,
        return_response=True,
    )
    assert no_react is not None
    assert no_react["outcome"] == "no_reaction"
    assert no_react["dispatched"] is False
    assert no_react["no_reaction"] is True

    post_state.return_value = _ack(200, True, False, "queued")
    accepted = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "intensity": 72}},
        blocking=True,
        return_response=True,
    )
    assert accepted is not None
    assert accepted["outcome"] == "accepted"
    assert accepted["dispatched"] is True

    post_state.reset_mock()
    preview = await hass.services.async_call(
        DOMAIN,
        "react",
        {
            "reaction": {"emotion": "excited", "action": "dance", "intensity": 90},
            "preview": True,
        },
        blocking=True,
        return_response=True,
    )
    assert preview is not None
    assert preview["preview"] is True
    assert preview["dispatched"] is False
    assert preview["outcome"] == "preview"
    assert isinstance(preview["payload"], str)
    assert preview["payload"].startswith("v2|excited|dance|90|0|100|")
    assert post_state.await_count == 0

    coordinator._clear_active_reaction()
    post_state.return_value = _ack(200, True, True, "started")
    state_result = await coordinator.async_dispatch_state(
        {"version": 2, "emotion": "excited", "action": "celebrate", "duration_ms": 0}
    )
    assert state_result["outcome"] == "played"
    assert coordinator._active_until is not None
    remaining = coordinator._active_until - time.monotonic()
    assert 7.0 < remaining <= 8.6
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_v2_caps_failure_falls_back_to_v1_and_meeting_preempts(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    entry = await _add_entry(hass, options=_flat_options())
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    assert coordinator.capabilities_negotiated is False
    assert "error" in coordinator.capabilities_snapshot()
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave"}},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert result["protocol"] == "v1"
    assert result["dispatched"] is True
    assert result["received"] is True
    assert result["accepted"] is None and result["played"] is None
    assert _last_path(push) == "/react/happy/wave/50/0/none/none/none/orange/normal/classic"

    hass.states.async_set("binary_sensor.meeting", "on")
    await hass.async_block_till_done()
    push.reset_mock()
    blocked = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "priority": 1000}},
        blocking=True,
        return_response=True,
    )
    assert blocked is not None
    assert blocked["dispatched"] is False
    assert blocked["reason"] == "meeting"
    assert blocked["outcome"] == "suppressed"
    assert push.await_count == 0
    fake = _FakeSession(content='{"emotion":"happy"}')
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake):
        ai_blocked = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": {}},
            blocking=True,
            return_response=True,
        )
        assert ai_blocked is not None
    assert ai_blocked["reason"] == "meeting"
    assert ai_blocked["dispatched"] is False
    assert fake.calls == []
    assert push.await_count == 0
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
@pytest.mark.expected_log("ai", "ERROR", "ESP Cat AI validation failed. No dispatch.", 1)
async def test_v2_ai_director_capability_prompt_preview_binding_and_no_reaction(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    hass.states.async_set(
        "sensor.stock0",
        "187.42",
        {
            "change_pct": 4.82,
            "traded_today": True,
            "currency": "EUR",
            "symbol": "NVDA",
        },
    )
    options = _flat_options(
        stock_0_entity="sensor.stock0",
        **{
            CONF_AI_BASE_URL: "http://localhost:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret-key",
            CONF_AI_TIMEOUT_SECONDS: 15,
            CONF_AI_SYSTEM_PROMPT: "",
            "ai_temperature": 0.7,
            "ai_max_tokens": 900,
            "ai_json_schema": True,
        },
    )
    entry = await _add_entry(hass, options=options)
    coordinator, _push, post_state = await _setup_with_caps(
        hass, entry, monkeypatch, _caps_payload(with_backflip=True)
    )
    ai_state = {
        "version": 2,
        "emotion": "excited",
        "action": "backflip",
        "intensity": 88,
        "look": {"fur": "orange", "build": "fluffy", "hat": "crown", "glasses": "shades"},
        "face": {"eyes": "happy", "mouth": "smile", "ears": "upright", "gaze": "up_right"},
        "tracks": [
            {"target": "body", "motion": "bounce", "repeat": 3},
            {"target": "tail", "motion": "wag", "intensity": 80},
        ],
        "bubble": {
            "type": "thought",
            "style": "pixel",
            "icon": "stock_up",
            "text": "NVDA",
            "value": "187.42",
            "secondary": "+4.82%",
        },
        "effects": [{"type": "coin_rain", "intensity": 60, "duration_ms": 4000}],
        "transition": {"enter": "pop_in", "exit": "settle", "restore_previous": True},
    }
    fake = _FakeSession(content=json.dumps(ai_state))
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Excellent stock result for NVDA", "preview": True},
            blocking=True,
            return_response=True,
        )
        assert result is not None
    assert fake.calls
    url, kwargs = fake.calls[0]
    assert url == "http://localhost:11434/v1/chat/completions"
    body = kwargs["json"]
    assert body["temperature"] == 0.7
    assert body["max_tokens"] == 900
    system = body["messages"][0]["content"]
    assert "fluffy orange pixel-art cat" in system
    assert "Allowed animations:" in system
    assert "backflip" in system
    schema_enum = body["response_format"]["json_schema"]["schema"]["properties"]["action"]["enum"]
    assert "backflip" in schema_enum
    user_context = json.loads(body["messages"][1]["content"])
    assert user_context["entities"]["sensor.stock0"]["state"] == "187.42"
    assert "ai-secret-key" not in kwargs["json"]["messages"][1]["content"]
    assert result["preview"] is True
    assert result["dispatched"] is False
    assert result["outcome"] == "preview"
    assert isinstance(result["state"], dict)
    assert result["state"]["action"] == "backflip"
    assert isinstance(result["payload"], str)
    assert result["payload"].startswith("v2|excited|backflip|88|0|100|")
    assert "thought,pixel,stock_up,NVDA,187.42,+4.82%" in result["payload"]
    assert post_state.await_count == 0
    assert isinstance(result["director"], dict)
    assert result["director"]["capabilities_negotiated"] is True

    bad_state = json.loads(json.dumps(ai_state))
    bad_state["bubble"]["value"] = "999.99"
    fake_bad = _FakeSession(content=json.dumps(bad_state))
    with (
        patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_bad),
        pytest.raises(HomeAssistantError) as failed,
    ):
        await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Hallucinated price", "preview": True},
            blocking=True,
            return_response=True,
        )
    assert failed.value.translation_key == "ai_invalid_reaction"
    assert len(fake_bad.calls) == 3
    assert "bubble.value" in fake_bad.calls[-1][1]["json"]["messages"][-1]["content"]
    assert post_state.await_count == 0

    fake_no = _FakeSession(content=json.dumps({"no_reaction": True, "reason": "quiet"}))
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_no):
        no_react = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "nothing notable"},
            blocking=True,
            return_response=True,
        )
        assert no_react is not None
    assert no_react["outcome"] == "no_reaction"
    assert no_react["dispatched"] is False
    assert no_react["no_reaction"] is True
    assert post_state.await_count == 0

    coordinator.director_cache.clear()
    fake_ok = _FakeSession(content='{"emotion":"happy","action":"wave"}')
    post_state.reset_mock()
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_ok):
        first = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "same event"},
            blocking=True,
            return_response=True,
        )
        assert first is not None
        second = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "same event"},
            blocking=True,
            return_response=True,
        )
        assert second is not None
    assert first["outcome"] == "played"
    assert len(fake_ok.calls) == 1
    assert second["dispatched"] is False
    assert second["reason"] == "cooldown"
    assert isinstance(second["director"], dict)
    assert second["director"]["cached"] is True
    assert post_state.await_count == 1
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_personality_service_persistence_and_reset(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    coordinator, _push = await _setup_with_push(hass, entry, monkeypatch)
    result = await hass.services.async_call(
        DOMAIN,
        "personality",
        {
            "energy": 10,
            "hunger": 90,
            "happiness": "45",
            "curiosity": 55,
            "fatigue": 80,
            "boredom": 20,
            "social_engagement": 70,
        },
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert isinstance(result["personality"], dict)
    assert isinstance(result["personality"]["metrics"], dict)
    assert result["personality"]["metrics"]["energy"] == 10.0
    assert result["personality"]["metrics"]["hunger"] == 90.0
    assert result["personality"]["metrics"]["happiness"] == 45.0
    assert coordinator.personality.metrics["fatigue"] == 80.0
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    reloaded = entry.runtime_data
    assert reloaded.personality.metrics["energy"] == 10.0
    assert reloaded.personality.metrics["hunger"] == 90.0
    reset = await hass.services.async_call(
        DOMAIN,
        "personality",
        {"reset": True},
        blocking=True,
        return_response=True,
    )
    assert reset is not None
    assert isinstance(reset["personality"], dict)
    assert isinstance(reset["personality"]["metrics"], dict)
    assert reset["personality"]["metrics"]["energy"] == 70.0
    assert reset["personality"]["metrics"]["hunger"] == 30.0
    diagnostics = await async_get_config_entry_diagnostics(hass, entry)
    assert "personality" in diagnostics
    assert "energy" in diagnostics["personality"]["metrics"]
    assert "ai-secret-key" not in json.dumps(diagnostics)
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_manual_runtime_controls_and_visual_cooldown(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    state = {
        "version": 2,
        "emotion": "happy",
        "action": "wave",
        "intensity": 50,
        "randomness": {"seed": 55, "variation": 10},
        "cooldown_ms": 60000,
        "priority": 100,
    }
    sent = await hass.services.async_call(
        DOMAIN, "react", {"reaction": state}, blocking=True, return_response=True
    )
    assert sent is not None and sent["dispatched"]
    assert isinstance(sent["state"], dict)
    assert isinstance(sent["payload"], str)
    assert sent["state"]["randomness"] == state["randomness"]
    assert sent["payload"].split("|")[3] != "50"
    for overrides in ({"priority": 101}, {"interrupt": True, "cooldown_ms": 59000}):
        repeated = await hass.services.async_call(
            DOMAIN,
            "react",
            {"reaction": {**state, **overrides}},
            blocking=True,
            return_response=True,
        )
        assert repeated is not None and repeated["reason"] == "cooldown"
        assert isinstance(repeated["payload"], str)
        assert repeated["payload"].split("|")[3] == sent["payload"].split("|")[3]
        assert repeated["payload"].split("|")[-2] == ("1000" if "interrupt" in overrides else "101")
    assert post.await_count == 1


@pytest.mark.asyncio
async def test_theme_recovers_after_capability_outage(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options(room_theme="mountains"))
    caps = _widget_caps_payload()
    caps["features"].extend(["rooms_v1", "mountains_v1"])
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    probe = AsyncMock(side_effect=[PanelConnectionError("offline"), caps])
    monkeypatch.setattr(coordinator.client, "async_get_caps", probe)
    coordinator._caps_retry_at = 0
    await coordinator.async_push()
    assert not coordinator.capabilities_negotiated
    await coordinator.async_push()
    assert probe.await_count == 1
    coordinator._caps_retry_at = 0
    await coordinator.async_push()
    assert coordinator.capabilities_negotiated
    assert _last_path(push).split("/")[12].startswith("@M")
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
@pytest.mark.expected_log("coordinator", "WARNING", "ESP Cat panel ", 1)
async def test_lost_ack_does_not_replay_post(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    coordinator, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    post.side_effect = [PanelConnectionError("ack lost"), (204, "")]
    with pytest.raises(PanelConnectionError):
        await _send_v2_state_payload(coordinator, "dance")
    post.assert_awaited_once()
    post.reset_mock()
    post.side_effect = [PanelConnectError("refused"), (204, "")]
    assert await _send_v2_state_payload(coordinator, "dance") == (204, "")
    assert post.await_count == 2
    legacy = AsyncMock(side_effect=[PanelConnectionError("ack lost"), None])
    monkeypatch.setattr(coordinator.client, "async_push", legacy)
    with pytest.raises(PanelConnectionError):
        await coordinator._post_with_retry("/react/wave")
    legacy.assert_awaited_once()


def test_invalid_last_end_does_not_break_dashboard() -> None:
    now = datetime.now(UTC)
    for end in (1e100, now.timestamp() + 60):
        timers = PanelTimers.from_dict(
            {
                "day": now.date().isoformat(),
                "last_session": {"start": now.timestamp() - 120, "end": end},
                "total_seconds": 120,
            }
        )
        assert timers.meeting_fields(now) == ("-", 2)


@pytest.mark.asyncio
async def test_snapshot_reuses_read_only_attributes_until_state_changes(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entity = "sensor.room_temp"
    entry = await _add_entry(hass, options=_flat_options(temperature_entity=entity))
    coordinator, _push = await _setup_with_push(hass, entry, monkeypatch)
    assert coordinator._build_snapshot()[entity]["attributes"] == {}
    hass.states.async_set(entity, "20", {"unit_of_measurement": "°C"})
    state = hass.states.get(entity)
    assert state is not None
    original = coordinator._build_snapshot()[entity]["attributes"]
    assert original is state.attributes
    hass.states.async_set(entity, "68", {"unit_of_measurement": "°F"})
    await hass.async_block_till_done()
    updated = coordinator._build_snapshot()[entity]["attributes"]
    assert updated["unit_of_measurement"] == "°F"
    assert original["unit_of_measurement"] == "°C"
    assert await hass.config_entries.async_unload(entry.entry_id)
