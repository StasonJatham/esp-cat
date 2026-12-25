from __future__ import annotations

import asyncio
import time
from datetime import timedelta
from unittest.mock import AsyncMock, patch

import pytest
from freezegun.api import FrozenDateTimeFactory
from homeassistant import config_entries, data_entry_flow
from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import ServiceValidationError
from homeassistant.helpers import entity_registry as er

from custom_components.esp_cat.api import (
    PanelAuthError,
    PanelConnectionError,
)
from custom_components.esp_cat.const import (
    CONF_AI_BASE_URL,
    CONF_API_KEY,
    CONF_COFFEE_TRIGGER_STATE,
    CONF_HOST,
    CONF_MEETING_ENTITY,
    CONF_PANEL_WIDGETS,
    CONF_PORT,
    CONF_PUSH_INTERVAL,
    CONF_REACTION_RULES,
    DOMAIN,
)
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics
from custom_components.esp_cat.widgets import AREAS, default_profile, format_widget_segment

from .integration_support import (
    VALID_DATA,
    _add_entry,
    _choose_menu,
    _flat_options,
    _last_path,
    _nested_options,
    _open_options_menu,
    _setup_with_push,
)


@pytest.mark.asyncio
async def test_user_flow_creates_entry_and_validates_connection(hass: HomeAssistant) -> None:
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": config_entries.SOURCE_USER}
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "user"
    validate = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_validate", validate):
        result = await hass.config_entries.flow.async_configure(
            result["flow_id"],
            user_input={CONF_HOST: "10.0.0.5", CONF_PORT: 8080, CONF_API_KEY: "sekret-key"},
        )
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    assert result["data"] == {**VALID_DATA, CONF_PANEL_WIDGETS: result["data"][CONF_PANEL_WIDGETS]}
    assert result["data"][CONF_PANEL_WIDGETS]["1"]["type"] == "weather"
    assert result["data"][CONF_PANEL_WIDGETS]["2"]["type"] == "wifi_rssi"
    assert result["title"] == "ESP Cat Panel (10.0.0.5:8080)"
    validate.assert_awaited_once()


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("error", "expected"),
    [
        (PanelAuthError("HTTP 403"), "invalid_auth"),
        (PanelConnectionError("timeout"), "cannot_connect"),
    ],
)
async def test_user_flow_connection_errors_preserve_form(
    hass: HomeAssistant, error: Exception, expected: str
) -> None:
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": config_entries.SOURCE_USER}
    )
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_validate",
        AsyncMock(side_effect=error),
    ):
        result = await hass.config_entries.flow.async_configure(
            result["flow_id"],
            user_input={CONF_HOST: "10.0.0.5", CONF_PORT: 8080, CONF_API_KEY: "bad"},
        )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["errors"] == {"base": expected}


@pytest.mark.asyncio
async def test_user_flow_validation_errors_and_duplicate(hass: HomeAssistant) -> None:
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": config_entries.SOURCE_USER}
    )
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"],
        user_input={CONF_HOST: "http://bad", CONF_PORT: 8080, CONF_API_KEY: ""},
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert set(result["errors"] or {}) == {"host", "api_key"}

    await _add_entry(hass)
    validate = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_validate", validate):
        result = await hass.config_entries.flow.async_init(
            DOMAIN, context={"source": config_entries.SOURCE_USER}
        )
        validate.reset_mock()
        with patch("custom_components.esp_cat.api.PanelClient.async_validate", validate):
            result = await hass.config_entries.flow.async_configure(
                result["flow_id"],
                user_input={CONF_HOST: "10.0.0.5", CONF_PORT: 8080, CONF_API_KEY: "sekret-key"},
            )
    assert result["type"] is data_entry_flow.FlowResultType.ABORT
    assert result["reason"] == "already_configured"


@pytest.mark.asyncio
async def test_options_flow_sections_and_preserve_values(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "entities")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "entities"
    payload = _nested_options()
    payload["stocks"].update(stock_gain_threshold=2.1, stock_loss_threshold=3.0)
    payload["weather"]["room_theme"] = "berlin"
    payload["idle"] = {
        "learn_habits": True,
        "idle_widget": "printer",
        "print_progress_entity": "sensor.progress",
        "print_end_entity": "sensor.finish",
    }
    payload["weather"]["room_weather_entity"] = "weather.local"
    payload["core"]["meeting_entity"] = "bad entity"
    with pytest.raises(data_entry_flow.InvalidData):
        await hass.config_entries.options.async_configure(flow_id, user_input=payload)

    payload["core"]["meeting_entity"] = "binary_sensor.meeting"
    payload["coffee"][CONF_COFFEE_TRIGGER_STATE] = ""
    result = await hass.config_entries.options.async_configure(flow_id, user_input=payload)
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["errors"] == {CONF_COFFEE_TRIGGER_STATE: "invalid_trigger"}

    payload["coffee"][CONF_COFFEE_TRIGGER_STATE] = "on, finished"
    result = await hass.config_entries.options.async_configure(flow_id, user_input=payload)
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "init"
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    assert result["data"][CONF_MEETING_ENTITY] == "binary_sensor.meeting"
    assert result["data"]["stock_gain_threshold"] == 2.1
    assert result["data"]["stock_loss_threshold"] == 3.0
    assert result["data"]["room_theme"] == "berlin"
    assert result["data"]["learn_habits"] is True
    assert result["data"]["idle_widget"] == "printer"
    assert result["data"]["print_progress_entity"] == "sensor.progress"
    assert result["data"]["room_weather_entity"] == "weather.local"
    assert result["data"][CONF_COFFEE_TRIGGER_STATE] == "on, finished"
    assert result["data"][CONF_PUSH_INTERVAL] == 5
    assert result["data"][CONF_REACTION_RULES] == []
    assert result["data"][CONF_AI_BASE_URL] == ""


@pytest.mark.asyncio
async def test_sensor_assignment_reaches_panel_and_preserves_overrides(hass: HomeAssistant) -> None:
    profile = default_profile()
    profile["5"]["entity_id"] = "sensor.temp"
    profile["1"]["type"] = "weather"
    profile["6"]["entity_id"] = "sensor.custom"
    entry = await _add_entry(hass, options=_flat_options(panel_widgets=profile))
    hass.states.async_set("sensor.temp", "20.4")
    flow = (await _open_options_menu(hass, entry))["flow_id"]
    form = await _choose_menu(hass, flow, "entities")
    assert form["description_placeholders"] is not None
    assert form["description_placeholders"]["temperature_entity"] == "20.4"
    payload = _nested_options()
    payload["climate"] = {"temperature_entity": "sensor.room"}
    payload["sources"] = {"source_1": "weather.local", "source_6": "sensor.custom"}
    await hass.config_entries.options.async_configure(flow, user_input=payload)
    data = (await _choose_menu(hass, flow, "save"))["data"]
    assert data["humidity_entity"] == ""
    assert data[CONF_PANEL_WIDGETS]["1"]["entity_id"] == "weather.local"
    assert data[CONF_PANEL_WIDGETS]["6"]["entity_id"] == "sensor.custom"
    segment = format_widget_segment(data, {"sensor.room": {"state": "22.3"}})
    assert "5=sensor:22.3:" in segment


@pytest.mark.asyncio
async def test_wifi_icon_widget_option(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    flow_id = (await _open_options_menu(hass, entry))["flow_id"]
    await _choose_menu(hass, flow_id, "widgets")
    await _choose_menu(hass, flow_id, "slot_2")
    result = await hass.config_entries.options.async_configure(
        flow_id, user_input={"enabled": True, "type": "wifi_rssi"}
    )
    assert result["step_id"] == "widgets"
    await _choose_menu(hass, flow_id, "back")
    saved = await _choose_menu(hass, flow_id, "save")
    assert saved["data"][CONF_PANEL_WIDGETS]["2"]["type"] == "wifi_rssi"


@pytest.mark.asyncio
async def test_options_flow_widgets_editor_validation_preserve_and_save(
    hass: HomeAssistant,
) -> None:
    entry = await _add_entry(hass)
    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "widgets")
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "widgets"
    assert isinstance(result["menu_options"], (list, dict))
    assert set(result["menu_options"]) == {
        *(f"slot_{slot}" for slot in AREAS),
        "back",
    }
    result = await _choose_menu(hass, flow_id, "slot_5")
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "widget_edit"
    assert result["description_placeholders"] is not None
    assert result["description_placeholders"]["slot"] == "5"
    bad_payload = {
        "enabled": True,
        "type": "sensor",
        "entity_id": "sensor.room_temperature",
        "label": "bad label",
        "unit": "",
        "icon": "thermo",
        "alert_entity": "",
        "text": "",
    }
    with pytest.raises(data_entry_flow.InvalidData):
        await hass.config_entries.options.async_configure(
            flow_id,
            user_input={
                **bad_payload,
                "entity_id": "bad entity",
            },
        )
    result = await hass.config_entries.options.async_configure(flow_id, user_input=bad_payload)
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "widget_edit"
    assert result["errors"] == {"label": "invalid_label"}
    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "enabled": True,
            "type": "sensor",
            "entity_id": "sensor.room_temperature",
            "label": "ROOM_TMP",
            "unit": "°C",
            "icon": "thermo",
            "alert_entity": "binary_sensor.window_open_recommended",
            "text": "",
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert result["step_id"] == "widgets"
    result = await _choose_menu(hass, flow_id, "slot_2")
    assert result["step_id"] == "widget_edit"
    result = await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "enabled": True,
            "type": "room_status",
            "entity_id": "",
            "label": "",
            "unit": "",
            "icon": "",
            "alert_entity": "",
            "text": "BUERO",
        },
    )
    assert result["step_id"] == "widgets"
    result = await _choose_menu(hass, flow_id, "back")
    assert result["step_id"] == "init"
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    saved = result["data"][CONF_PANEL_WIDGETS]
    assert saved["5"] == {
        "enabled": True,
        "type": "sensor",
        "entity_id": "sensor.room_temperature",
        "label": "ROOM_TMP",
        "unit": "C",
        "icon": "thermo",
        "alert_entity": "binary_sensor.window_open_recommended",
        "text": "",
    }
    assert saved["2"]["type"] == "room_status"
    assert saved["2"]["text"] == "BUERO"
    assert saved["0"]["type"] == "clock"
    assert saved["1"]["type"] == "calendar"
    assert saved["3"]["type"] == "pet"
    assert saved["4"]["type"] == "meeting"
    assert saved["6"]["icon"] == "drop"
    assert not any(str(key).startswith("widget_") for key in result["data"])


@pytest.mark.asyncio
async def test_options_flow_widget_default_profile_and_legacy_migration(
    hass: HomeAssistant,
) -> None:
    entry = await _add_entry(hass)
    result = await _open_options_menu(hass, entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    saved = result["data"][CONF_PANEL_WIDGETS]
    expected = default_profile()
    assert saved == expected
    for slot in expected.values():
        assert slot["entity_id"] == ""
        assert slot["alert_entity"] == ""
        assert slot["enabled"] is True
    assert saved["0"]["type"] == "clock"
    assert saved["1"]["type"] == "calendar"
    assert saved["2"]["type"] == "room_status"
    assert saved["3"]["type"] == "pet"
    assert saved["4"]["type"] == "meeting"
    for index in range(5, 9):
        assert saved[str(index)]["type"] == "sensor"

    legacy_entry = await _add_entry(
        hass,
        options=_flat_options(
            widget_0_entity_id="sensor.legacy_room_temp",
            widget_0_label="ROOM_TMP",
            widget_0_alert_entity="binary_sensor.window_open_recommended",
            widget_2_label="WAN_DOWN",
        ),
    )
    result = await _open_options_menu(hass, legacy_entry)
    flow_id = result["flow_id"]
    result = await _choose_menu(hass, flow_id, "save")
    assert result["type"] is data_entry_flow.FlowResultType.CREATE_ENTRY
    migrated = result["data"][CONF_PANEL_WIDGETS]
    assert migrated["5"]["entity_id"] == "sensor.legacy_room_temp"
    assert migrated["5"]["label"] == "ROOM_TMP"
    assert migrated["5"]["alert_entity"] == "binary_sensor.window_open_recommended"
    assert migrated["7"]["label"] == "WAN_DOWN"
    assert migrated["0"]["type"] == "clock"
    assert not any(str(key).startswith("widget_") for key in result["data"])


@pytest.mark.asyncio
async def test_reconfigure_flow_updates_existing_entry(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    result = await hass.config_entries.flow.async_init(
        DOMAIN,
        context={
            "source": config_entries.SOURCE_RECONFIGURE,
            "entry_id": entry.entry_id,
        },
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "reconfigure"
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_validate", AsyncMock(return_value=None)
    ):
        result = await hass.config_entries.flow.async_configure(
            result["flow_id"],
            user_input={CONF_HOST: "10.0.0.9", CONF_PORT: 8081, CONF_API_KEY: "new-key"},
        )
    assert result["type"] is data_entry_flow.FlowResultType.ABORT
    assert result["reason"] == "reconfigure_successful"
    assert entry.data == {CONF_HOST: "10.0.0.9", CONF_PORT: 8081, CONF_API_KEY: "new-key"}
    assert entry.unique_id == "10.0.0.9:8081"
    assert entry.title == "ESP Cat Panel (10.0.0.9:8081)"


@pytest.mark.asyncio
async def test_reconfigure_rejects_duplicate_and_auth_error(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    other = await _add_entry(hass, data={CONF_HOST: "10.0.0.9", CONF_PORT: 8081, CONF_API_KEY: "x"})
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": config_entries.SOURCE_RECONFIGURE, "entry_id": entry.entry_id}
    )
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"], user_input={CONF_HOST: "10.0.0.9", CONF_PORT: 8081, CONF_API_KEY: "x"}
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["errors"] == {"base": "already_configured"}

    with patch(
        "custom_components.esp_cat.api.PanelClient.async_validate",
        AsyncMock(side_effect=PanelAuthError("403")),
    ):
        result = await hass.config_entries.flow.async_configure(
            result["flow_id"],
            user_input={CONF_HOST: "10.0.0.7", CONF_PORT: 8080, CONF_API_KEY: "bad"},
        )
    assert result["errors"] == {"base": "invalid_auth"}
    assert other.entry_id != entry.entry_id


@pytest.mark.asyncio
async def test_reauth_flow_updates_key(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": config_entries.SOURCE_REAUTH, "entry_id": entry.entry_id}
    )
    assert result["type"] is data_entry_flow.FlowResultType.FORM
    assert result["step_id"] == "reauth_confirm"
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_validate", AsyncMock(return_value=None)
    ):
        result = await hass.config_entries.flow.async_configure(
            result["flow_id"], user_input={CONF_API_KEY: "fresh-key"}
        )
    assert result["type"] is data_entry_flow.FlowResultType.ABORT
    assert result["reason"] == "reauth_successful"
    assert entry.data[CONF_API_KEY] == "fresh-key"


@pytest.mark.asyncio
async def test_import_last_meeting_only_when_history_is_empty(hass: HomeAssistant) -> None:
    sensor = "binary_sensor.meeting"
    entry = await _add_entry(hass, options={CONF_MEETING_ENTITY: sensor})
    now = int(time.time())
    valid = {"last_meeting_start": now - 90000, "last_meeting_end": now - 86400}
    hass.states.async_set(sensor, "off", {**valid, "last_meeting_end": now + 600})
    push = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        assert await hass.config_entries.async_setup(entry.entry_id)
        coordinator = entry.runtime_data
        previous_session = coordinator.timers.last_session
        assert previous_session is None
        hass.states.async_set(sensor, "off", valid)
        await coordinator.async_push()
        saved = {"start": now - 90000, "end": now - 86400}
        assert coordinator.timers.last_session == saved
        assert coordinator.timers.total_seconds == 0
        assert "/disabled/-/" not in push.await_args_list[-1].args[0]
        hass.states.async_set(sensor, "off", {**valid, "last_meeting_start": now - 95000})
        await coordinator.async_push()
        assert coordinator.timers.last_session == saved
        await hass.async_block_till_done()
        assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_setup_unload_and_entity_state(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    push = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    loaded_state = entry.state
    assert loaded_state is ConfigEntryState.LOADED
    coordinator = entry.runtime_data
    assert coordinator.connected is True
    assert push.await_count == 1
    state = hass.states.get("binary_sensor.esp_cat_panel_connected")
    assert state is not None
    assert state.state == "on"
    registry = er.async_get(hass)
    entity_entry = registry.async_get("binary_sensor.esp_cat_panel_connected")
    assert entity_entry is not None
    assert entity_entry.unique_id == f"{entry.entry_id}_connected"

    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()
    current = hass.config_entries.async_get_entry(entry.entry_id)
    assert current is entry
    assert entry.state is ConfigEntryState.NOT_LOADED
    assert coordinator._unsubs == []
    assert coordinator._push_task is None


@pytest.mark.asyncio
@pytest.mark.expected_log("coordinator", "WARNING", "ESP Cat panel ", 1)
async def test_setup_auth_failure_triggers_reauth(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push",
        AsyncMock(side_effect=PanelAuthError("HTTP 403")),
    ):
        assert not await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    assert entry.state is ConfigEntryState.SETUP_ERROR
    flows = hass.config_entries.flow.async_progress()
    assert any(flow["context"].get("source") == config_entries.SOURCE_REAUTH for flow in flows)


@pytest.mark.asyncio
@pytest.mark.expected_log("coordinator", "WARNING", "ESP Cat panel ", 1)
async def test_setup_connection_failure_retries(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push",
        AsyncMock(side_effect=PanelConnectionError("offline")),
    ):
        assert not await hass.config_entries.async_setup(entry.entry_id)
    assert entry.state is ConfigEntryState.SETUP_RETRY


@pytest.mark.asyncio
async def test_state_change_pushes_and_coffee_window(
    hass: HomeAssistant, freezer: FrozenDateTimeFactory
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    hass.states.async_set("binary_sensor.coffee", "off")
    options = _nested_options()
    entry = await _add_entry(
        hass, options={k: v for section in options.values() for k, v in section.items()}
    )
    push = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
        push.reset_mock()
        hass.states.async_set("binary_sensor.coffee", "on")
        await hass.async_block_till_done()
        assert push.await_count >= 1
        call = push.await_args_list[-1]
        last_path = call.args[-1] if call.args else call.kwargs.get("path")
        assert isinstance(last_path, str)
        assert (
            "/k" in last_path
            or last_path.rstrip("/").split("/")[-2] == "k"
            or "k" in last_path.split("/")[-2]
        )

        made_at = entry.runtime_data.timers.coffee_made_at
        freezer.move_to(freezer() + timedelta(minutes=10))
        hass.states.async_set("binary_sensor.coffee", "on", {"progress": 100})
        await hass.async_block_till_done()
        after_attribute = entry.runtime_data.timers.coffee_made_at
        freezer.move_to(freezer() + timedelta(minutes=11))
        push.reset_mock()
        await entry.runtime_data.async_push()
        call = push.await_args_list[-1]
        path = call.args[-1] if call.args else call.kwargs.get("path")
        assert isinstance(path, str)
        parts = path.lstrip("/").split("/")
        assert await hass.config_entries.async_unload(entry.entry_id)
        assert after_attribute == made_at
        assert "k" not in parts[11]


@pytest.mark.asyncio
async def test_diagnostics_redacts_key(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    result = await async_get_config_entry_diagnostics(hass, entry)
    assert result["entry"]["data"][CONF_API_KEY] == "**REDACTED**"
    assert "sekret-key" not in str(result)
    assert result["coordinator"]["connected"] is True
    assert "timers" in result["coordinator"]


@pytest.mark.asyncio
async def test_fetch_logs_service_and_multiple_entries(hass: HomeAssistant) -> None:
    entry1 = await _add_entry(hass)
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry1.entry_id)
        await hass.async_block_till_done()
    fetch = AsyncMock(return_value="{}")
    with patch("custom_components.esp_cat.api.PanelClient.async_fetch_logs", fetch):
        result = await hass.services.async_call(
            DOMAIN,
            "fetch_logs",
            {"level": "info"},
            blocking=True,
            return_response=True,
        )
        assert result is not None
    assert result == {"status": 200, "body": "{}"}
    fetch.assert_awaited_once_with("info")

    entry2 = await _add_entry(
        hass, data={CONF_HOST: "10.0.0.6", CONF_PORT: 8080, CONF_API_KEY: "x"}
    )
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry2.entry_id)
        await hass.async_block_till_done()
    with pytest.raises(ServiceValidationError):
        await hass.services.async_call(
            DOMAIN, "fetch_logs", {"level": "info"}, blocking=True, return_response=True
        )


@pytest.mark.asyncio
async def test_migration_v1_to_v2(hass: HomeAssistant) -> None:
    entry = await _add_entry(
        hass,
        data={**VALID_DATA, CONF_PUSH_INTERVAL: 9},
        version=1,
    )
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    assert entry.version == 2
    assert CONF_PUSH_INTERVAL not in entry.data
    assert entry.options[CONF_PUSH_INTERVAL] == 9
    assert entry.runtime_data.config[CONF_PUSH_INTERVAL] == 9


@pytest.mark.asyncio
async def test_direct_sensor_changes_drive_panel_without_local_history(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    roles = {
        "meeting_entity": "input_boolean.call",
        "meeting_elapsed_entity": "sensor.seconds",
        "meeting_total_entity": "input_number.minutes",
        "meeting_last_start_entity": "sensor.previous_start",
        "meeting_last_end_entity": "sensor.previous_end",
        "coffee_kind_entity": "input_select.drink",
        "stock_slot_entity": "sensor.selection",
        "stock_price_entity": "sensor.price",
        "stock_change_entity": "sensor.change",
    }
    entry = await _add_entry(hass, options=roles)
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    before = coordinator.timers.to_dict()
    for key, value in zip(
        roles.values(),
        ["on", "3723", "80", "unknown", "unknown", "latte_macchiato", "2", "42.30", "1.5"],
        strict=True,
    ):
        hass.states.async_set(key, value)
    await hass.async_block_till_done()
    assert _last_path(push).split("/")[9:13] == ["s3723", "80", "n", "l"]
    for change, expected in (("-1.5", "l2-4230-15"), ("1.6", "q2-4230-16")):
        hass.states.async_set("sensor.change", change)
        await hass.async_block_till_done()
        assert _last_path(push).split("/")[11] == expected
    push.reset_mock()
    hass.states.async_set("input_number.minutes", "81")
    await hass.async_block_till_done()
    assert _last_path(push).split("/")[10] == "81"
    hass.states.async_set("input_boolean.call", "off")
    await hass.async_block_till_done()
    assert _last_path(push).split("/")[9] == "-"
    assert coordinator.timers.to_dict() == before
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_two_bottom_card_editors(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass)
    flow_id = (await _open_options_menu(hass, entry))["flow_id"]
    await _choose_menu(hass, flow_id, "widgets")
    await _choose_menu(hass, flow_id, "slot_5")
    await hass.config_entries.options.async_configure(
        flow_id,
        user_input={
            "type": "sensor",
            "entity_id": "sensor.office",
            "second_enabled": True,
            "second_entity_id": "sensor.study",
            "second_label": "STUDY",
        },
    )
    await _choose_menu(hass, flow_id, "slot_7")
    await hass.config_entries.options.async_configure(
        flow_id, user_input={"type": "entity_state", "entity_id": "sensor.printer"}
    )
    await _choose_menu(hass, flow_id, "back")
    profile = (await _choose_menu(hass, flow_id, "save"))["data"][CONF_PANEL_WIDGETS]
    assert profile["5"]["entity_id"] == "sensor.office"
    assert profile["6"]["entity_id"] == "sensor.study"
    assert profile["6"]["label"] == "STUDY"
    assert profile["7"]["type"] == "entity_state"
    assert not profile["8"]["enabled"]


@pytest.mark.asyncio
async def test_forward_failure_leaves_no_duplicate_listeners(hass: HomeAssistant) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    push = AsyncMock()
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        with patch.object(
            hass.config_entries, "async_forward_entry_setups", side_effect=RuntimeError("failed")
        ):
            assert not await hass.config_entries.async_setup(entry.entry_id)
        assert await hass.config_entries.async_reload(entry.entry_id)
        await hass.async_block_till_done()
        push.reset_mock()
        hass.states.async_set("binary_sensor.meeting", "on")
        await hass.async_block_till_done()
        push.assert_awaited_once()


@pytest.mark.asyncio
async def test_remove_stores_after_unload(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    coordinator, _ = await _setup_with_push(hass, entry, monkeypatch)
    assert await hass.config_entries.async_unload(entry.entry_id)
    stores = coordinator._store, coordinator._personality_store, coordinator.inbox._store
    for store in stores:
        await store.async_save({"id": 5})
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_notify",
        side_effect=PanelConnectionError("offline"),
    ):
        await hass.config_entries.async_remove(entry.entry_id)
    for store in stores:
        assert await store.async_load() is None


async def test_pending_dashboard_coalesces_during_transfer(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    async with coordinator.transfer_lock:
        for i in range(10):
            hass.states.async_set("sensor.temp", str(20 + i))
            await asyncio.sleep(0)
        push.assert_not_awaited()
    await hass.async_block_till_done()
    push.assert_awaited_once()
    assert _last_path(push).split("/")[1] == "29.0"
    assert await hass.config_entries.async_unload(entry.entry_id)


async def test_dashboard_retry_sends_latest_meeting_state(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    attempts: list[str] = []

    async def send(path: str) -> None:
        attempts.append(path.split("/")[2])
        if len(attempts) == 1:
            hass.states.async_set("binary_sensor.meeting", "on")
            await asyncio.sleep(0)
            raise PanelConnectionError("offline")

    push.side_effect = send
    hass.states.async_set("sensor.temp", "20.5")
    await hass.async_block_till_done()
    assert attempts == ["off", "on"]
    assert coordinator.connected
    assert await hass.config_entries.async_unload(entry.entry_id)


async def test_identical_payloads_once_per_second(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, freezer: FrozenDateTimeFactory
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    _, push = await _setup_with_push(hass, entry, monkeypatch)
    for i in range(3):
        hass.states.async_set("sensor.temp", "20.5", {"sequence": i})
        await hass.async_block_till_done()
    push.assert_awaited_once()
    freezer.tick(timedelta(seconds=1))
    hass.states.async_set("sensor.temp", "20.5", {"sequence": 4})
    await hass.async_block_till_done()
    assert push.await_count == 2
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.parametrize(("interval", "seconds"), [(2, 2), (5, 5), (300, 20)])
async def test_heartbeat_precedes_panel_offline_timeout(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, interval: int, seconds: int
) -> None:
    entry = await _add_entry(hass, options=_flat_options(push_interval=interval))
    with patch("custom_components.esp_cat.coordinator.async_track_time_interval") as schedule:
        await _setup_with_push(hass, entry, monkeypatch)
    assert schedule.call_args.args[2] == timedelta(seconds=seconds)
    assert await hass.config_entries.async_unload(entry.entry_id)
