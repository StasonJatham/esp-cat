from __future__ import annotations

from unittest.mock import patch

import pytest
from homeassistant import config_entries, data_entry_flow
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError, ServiceValidationError

from custom_components.esp_cat.api import (
    PanelAuthError,
    PanelConnectionError,
    PanelResponseError,
)
from custom_components.esp_cat.const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_MODEL,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TIMEOUT_SECONDS,
    CONF_API_KEY,
    CONF_HOST,
    CONF_PORT,
    CONF_REACTION_RULES,
    DOMAIN,
)

from .integration_support import (
    _add_entry,
    _choose_menu,
    _flat_options,
    _last_path,
    _open_options_menu,
    _setup_with_push,
)


@pytest.mark.asyncio
async def test_options_flow_ai_defaults(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "ai")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "ai"

    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            CONF_AI_BASE_URL: "http://api.example.com/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret",
            CONF_AI_TIMEOUT_SECONDS: 20,
            CONF_AI_SYSTEM_PROMPT: "Be a cat.",
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["errors"] == {CONF_AI_BASE_URL: "invalid_ai_base_url"}

    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            CONF_AI_BASE_URL: "http://ollama.local:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret",
            CONF_AI_TIMEOUT_SECONDS: 20,
            CONF_AI_SYSTEM_PROMPT: "Be a cat.",
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    options = result["data"]
    assert options[CONF_AI_BASE_URL] == "http://ollama.local:11434/v1"
    assert options[CONF_AI_MODEL] == "cat-model"
    assert options[CONF_AI_API_KEY] == "ai-secret"
    assert options[CONF_AI_TIMEOUT_SECONDS] == 20
    assert options[CONF_AI_SYSTEM_PROMPT] == "Be a cat."


@pytest.mark.asyncio
async def test_options_flow_rule_editor_add_edit_delete_save(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "rules")
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert isinstance(result["menu_options"], (list, dict))
    assert set(result["menu_options"]) == {"add_rule", "edit_rule", "delete_rule", "back"}

    result = await _choose_menu(hass, flow_id, "add_rule")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "add_rule"
    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "name": "Motion wave",
            "enabled": True,
            "trigger_type": "state",
            "entity_id": "binary_sensor.motion",
            "to_state": "on",
            "emotion": "happy",
            "action": "wave",
            "intensity": 80,
            "hat": "party",
            "priority": 200,
            "duration_ms": 1500,
            "cooldown_ms": 5000,
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "rules"
    result = await _choose_menu(hass, flow_id, "add_rule")
    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "name": "Broken",
            "trigger_type": "state",
            "entity_id": "binary_sensor.motion",
            "emotion": "unknown",
            "hat": "sombrero",
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["errors"] is not None
    assert result["errors"]["emotion"] == "unknown_emotion"
    assert result["errors"]["hat"] == "unknown_hat"

    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "name": "Door event",
            "trigger_type": "event",
            "event_type": "custom_event",
            "event_data": "kind=door, flag=true",
            "condition_entity": "binary_sensor.away",
            "condition_op": "equal",
            "condition_value": "on",
            "emotion": "curious",
            "animation": "looking",
            "intensity": 60,
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    result = await _choose_menu(hass, flow_id, "back")
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "init"
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    saved_rules = result["data"][CONF_REACTION_RULES]
    assert len(saved_rules) == 2
    first = saved_rules[0]
    second = saved_rules[1]
    assert first["name"] == "Motion wave"
    assert first["action"] == "wave"
    assert first["hat"] == "party"
    assert first["priority"] == 200
    assert first["duration_ms"] == 1500
    assert first["cooldown_ms"] == 5000
    assert second["trigger_type"] == "event"
    assert second["event_data"] == {"kind": "door", "flag": "true"}
    assert second["action"] == "look"
    assert second["animation"] == "look"
    assert second["intensity"] == 60
    assert entry.options[CONF_REACTION_RULES] == saved_rules

    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "rules")
    result = await _choose_menu(hass, flow_id, "edit_rule")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["data_schema"] is not None
    assert "rule_id" in result["data_schema"].schema
    result = await hass.config_entries.options.async_configure(
        flow_id, user_input={"rule_id": first["id"]}
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "name": "Motion edited",
            "trigger_type": "state",
            "entity_id": "binary_sensor.motion",
            "to_state": "on",
            "emotion": "sad",
            "action": "sleep",
            "intensity": 30,
            "hat": "beanie",
            "priority": 250,
            "duration_ms": 2000,
            "cooldown_ms": 0,
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    result = await _choose_menu(hass, flow_id, "delete_rule")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    result = await hass.config_entries.options.async_configure(
        flow_id, user_input={"rule_id": second["id"]}
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "rules"
    result = await _choose_menu(hass, flow_id, "back")
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "init"
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    remaining = result["data"][CONF_REACTION_RULES]
    assert len(remaining) == 1
    assert remaining[0]["id"] == first["id"]
    assert remaining[0]["name"] == "Motion edited"
    assert remaining[0]["emotion"] == "sad"
    assert remaining[0]["action"] == "sleep"
    assert remaining[0]["intensity"] == 30
    assert remaining[0]["hat"] == "beanie"
    assert remaining[0]["priority"] == 250


@pytest.mark.asyncio
async def test_react_service_normalizes_and_dispatches(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, push = await _setup_with_push(hass, entry, monkeypatch)
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {
            "reaction": {
                "emotion": "Joyful",
                "action": "dancing",
                "intensity": 0.6,
                "look": {
                    "hat": "party hat",
                    "glasses": "shades",
                    "mouth_item": "cookie",
                    "fur": "grey",
                    "build": "fluffy",
                    "tail": "short",
                },
                "priority": 300,
                "duration_ms": 2500,
                "cooldown_ms": 0,
            }
        },
        blocking=True,
        return_response=True,
    )
    assert result is not None
    path = "/react/happy/dance/60/2500/party/shades/cookie/gray/fluffy/short"
    assert result["status"] == 204
    assert result["host"] == "10.0.0.5:8080"
    assert result["dispatched"] is True
    assert result["reason"] == "dispatched"
    assert result["path"] == path
    assert result["reaction"] == {
        "emotion": "happy",
        "action": "dance",
        "intensity": 60,
        "look": {
            "hat": "party",
            "glasses": "shades",
            "mouth_item": "cookie",
            "fur": "gray",
            "build": "fluffy",
            "tail": "short",
        },
        "priority": 300,
        "duration_ms": 2500,
        "cooldown_ms": 0,
    }
    assert push.await_count == 1
    assert _last_path(push) == path

    push.reset_mock()
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {
            "reaction": {
                "emotion": "sad",
                "action": "sleep",
                "intensity": 10,
                "look": {"hat": "cap"},
            },
            "emotion": "Happy",
            "action": "waving",
            "intensity": 0.5,
            "hat": "Crown",
            "priority": 400,
            "duration_ms": 4000,
        },
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert isinstance(result["reaction"], dict)
    assert result["reaction"]["emotion"] == "happy"
    assert result["reaction"]["action"] == "wave"
    assert result["reaction"]["intensity"] == 50
    assert isinstance(result["reaction"]["look"], dict)
    assert result["reaction"]["look"]["hat"] == "crown"
    assert result["reaction"]["priority"] == 400
    assert result["reaction"]["duration_ms"] == 4000
    assert result["reaction"]["cooldown_ms"] == 0
    assert result["path"] == "/react/happy/wave/50/4000/crown/none/none/orange/normal/classic"
    assert _last_path(push) == result["path"]

    push.reset_mock()
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "excited", "animation": "dancing", "priority": 500}},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert isinstance(result["reaction"], dict)
    assert result["reaction"]["action"] == "dance"
    assert result["path"] == "/react/excited/dance/50/0/none/none/none/orange/normal/classic"
    assert _last_path(push) == result["path"]


@pytest.mark.asyncio
async def test_react_service_validation_errors_do_not_dispatch(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, push = await _setup_with_push(hass, entry, monkeypatch)
    bad_payloads: list[dict[str, object]] = [
        {"reaction": {"emotion": "ecstatic"}},
        {"reaction": {"intensity": True}},
        {"reaction": {"priority": 1001}},
        {"reaction": {"look": {"hat": "sombrero"}}},
        {"reaction": {"duration_ms": 10}},
    ]
    for payload in bad_payloads:
        with pytest.raises(ServiceValidationError) as ctx:
            await hass.services.async_call(
                DOMAIN, "react", payload, blocking=True, return_response=True
            )
        assert ctx.value.translation_key == "invalid_reaction"
    assert push.await_count == 0


@pytest.mark.asyncio
@pytest.mark.expected_log("coordinator", "WARNING", "ESP Cat panel ", 1)
async def test_react_service_panel_errors_and_multiple_entries(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry1 = await _add_entry(hass)
    coordinator1, push1 = await _setup_with_push(hass, entry1, monkeypatch)
    for error, key in (
        (PanelAuthError("HTTP 403"), "panel_auth_failed"),
        (PanelConnectionError("offline"), "panel_unreachable"),
        (PanelResponseError("HTTP 500"), "panel_bad_response"),
    ):
        push1.reset_mock()
        push1.side_effect = error
        with (
            patch("custom_components.esp_cat.coordinator.RETRY_DELAYS", ()),
            pytest.raises(HomeAssistantError) as ctx,
        ):
            await hass.services.async_call(
                DOMAIN,
                "react",
                {"reaction": {"emotion": "happy", "action": "wave"}},
                blocking=True,
                return_response=True,
            )
        assert ctx.value.translation_key == key
        assert coordinator1.connected is False
    flows = hass.config_entries.flow.async_progress()
    assert any(flow["context"].get("source") == config_entries.SOURCE_REAUTH for flow in flows)
    assert "sekret-key" not in str(coordinator1.last_error)

    entry2 = await _add_entry(
        hass, data={CONF_HOST: "10.0.0.6", CONF_PORT: 8080, CONF_API_KEY: "other-key"}
    )
    _, push2 = await _setup_with_push(hass, entry2, monkeypatch)
    push1.reset_mock()
    push2.reset_mock()
    with pytest.raises(ServiceValidationError) as ctx:
        await hass.services.async_call(
            DOMAIN,
            "react",
            {"reaction": {"emotion": "happy", "action": "wave"}},
            blocking=True,
            return_response=True,
        )
    assert ctx.value.translation_key == "multiple_entries"
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {"entry_id": entry2.entry_id, "reaction": {"emotion": "happy", "action": "wave"}},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert result["host"] == "10.0.0.6:8080"
    assert push1.await_count == 0
    assert push2.await_count == 1
    assert _last_path(push2) == "/react/happy/wave/50/0/none/none/none/orange/normal/classic"


@pytest.mark.asyncio
async def test_reaction_priority_cooldown_and_unload_cleanup(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    high = await hass.services.async_call(
        DOMAIN,
        "react",
        {
            "reaction": {
                "emotion": "angry",
                "action": "shiver",
                "priority": 500,
                "duration_ms": 60000,
            }
        },
        blocking=True,
        return_response=True,
    )
    assert high is not None
    assert high["dispatched"] is True
    current = coordinator._reaction_timer
    assert current is not None
    low = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "priority": 100}},
        blocking=True,
        return_response=True,
    )
    assert low is not None
    assert low["dispatched"] is False
    assert low["reason"] == "priority"
    assert low["status"] == 200
    assert push.await_count == 1
    preempt = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "loved", "action": "purr", "priority": 500}},
        blocking=True,
        return_response=True,
    )
    assert preempt is not None
    assert preempt["dispatched"] is True
    assert push.await_count == 2
    active_timer = coordinator._reaction_timer
    assert active_timer is not None
    coordinator._clear_active_reaction()
    assert active_timer.cancelled()
    current = coordinator._reaction_timer
    assert current is None
    allowed = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "happy", "action": "wave", "priority": 100}},
        blocking=True,
        return_response=True,
    )
    assert allowed is not None
    assert allowed["dispatched"] is True

    push.reset_mock()
    first = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "excited", "action": "jump", "cooldown_ms": 60000}},
        blocking=True,
        return_response=True,
    )
    assert first is not None
    second = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"emotion": "excited", "action": "jump", "cooldown_ms": 60000}},
        blocking=True,
        return_response=True,
    )
    assert second is not None
    assert first["dispatched"] is True
    assert second["dispatched"] is False
    assert second["reason"] == "cooldown"
    assert push.await_count == 1
    current = coordinator._reaction_timer
    assert current is not None
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()
    assert current.cancelled()
    assert coordinator._reaction_timer is None
    assert coordinator._active_priority is None


@pytest.mark.asyncio
@pytest.mark.expected_log(
    "coordinator", "WARNING", "Skipping invalid ESP Cat reaction rule at index ", 1
)
async def test_rule_engine_state_trigger_threshold_condition_and_event(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.motion", "off")
    hass.states.async_set("binary_sensor.guard", "off")
    hass.states.async_set("sensor.power", "10")
    hass.states.async_set("binary_sensor.away", "on")
    rules = [
        {
            "id": "motion_wave",
            "name": "Motion",
            "trigger_type": "state",
            "entity_id": "binary_sensor.motion",
            "from_state": "off",
            "to_state": "on",
            "emotion": "happy",
            "action": "wave",
            "intensity": 80,
            "hat": "party",
            "priority": 100,
            "duration_ms": 60000,
        },
        {
            "id": "power_guard",
            "name": "Power and guard",
            "trigger_type": "state",
            "entity_id": "sensor.power",
            "threshold_op": "above",
            "threshold_value": "20",
            "condition_entity": "binary_sensor.guard",
            "condition_op": "equal",
            "condition_value": "on",
            "emotion": "excited",
            "action": "dance",
            "intensity": 90,
            "priority": 100,
            "duration_ms": 60000,
        },
        {
            "id": "door_event",
            "name": "Door event",
            "trigger_type": "event",
            "event_type": "esp_cat_test_event",
            "event_data": "kind=door, flag=true",
            "emotion": "curious",
            "action": "look",
            "priority": 100,
            "duration_ms": 1000,
        },
        {
            "id": "cool_rule",
            "name": "Cooldown",
            "trigger_type": "state",
            "entity_id": "binary_sensor.door",
            "to_state": "on",
            "emotion": "sleepy",
            "action": "sleep",
            "priority": 100,
            "duration_ms": 1000,
            "cooldown_ms": 60000,
        },
        {
            "id": "disabled_rule",
            "name": "Disabled",
            "enabled": False,
            "trigger_type": "state",
            "entity_id": "binary_sensor.motion",
            "emotion": "angry",
            "action": "shiver",
        },
        {"id": "broken_rule", "trigger_type": "state", "emotion": "bogus"},
    ]
    entry = await _add_entry(hass, options=_flat_options(**{CONF_REACTION_RULES: rules}))
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    assert [rule["id"] for rule in coordinator.rules] == [
        "motion_wave",
        "power_guard",
        "door_event",
        "cool_rule",
        "disabled_rule",
    ]

    hass.states.async_set("binary_sensor.motion", "on")
    await hass.async_block_till_done()
    assert push.await_count == 1
    assert _last_path(push) == "/react/happy/wave/80/60000/party/none/none/orange/normal/classic"

    push.reset_mock()
    hass.states.async_set("sensor.power", "25")
    await hass.async_block_till_done()
    assert push.await_count == 0
    hass.states.async_set("binary_sensor.guard", "on")
    await hass.async_block_till_done()
    assert push.await_count == 0
    hass.states.async_set("sensor.power", "30")
    await hass.async_block_till_done()
    assert push.await_count == 1
    assert _last_path(push) == "/react/excited/dance/90/60000/none/none/none/orange/normal/classic"

    push.reset_mock()
    hass.bus.async_fire("esp_cat_test_event", {"kind": "door", "flag": True})
    await hass.async_block_till_done()
    assert push.await_count == 1
    assert _last_path(push) == "/react/curious/look/50/1000/none/none/none/orange/normal/classic"
    push.reset_mock()
    hass.bus.async_fire("esp_cat_test_event", {"kind": "door", "flag": False})
    await hass.async_block_till_done()
    assert push.await_count == 0

    push.reset_mock()
    hass.states.async_set("binary_sensor.door", "on")
    await hass.async_block_till_done()
    assert push.await_count == 1
    hass.states.async_set("binary_sensor.door", "off")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.door", "on")
    await hass.async_block_till_done()
    assert push.await_count == 1
