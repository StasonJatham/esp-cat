from __future__ import annotations

from unittest.mock import patch

import pytest
from homeassistant.const import STATE_UNAVAILABLE
from homeassistant.core import HomeAssistant
from homeassistant.helpers import entity_registry as er

from custom_components.esp_cat.api import PanelConnectionError
from custom_components.esp_cat.const import DOMAIN
from custom_components.esp_cat.personality import METRIC_NAMES

from .integration_support import (
    _add_entry,
    _flat_options,
    _last_path,
    _setup_with_caps,
    _setup_with_push,
    _widget_caps_payload,
)


async def test_device_controls(hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch) -> None:
    options = _flat_options()
    entry = await _add_entry(hass, options=options)
    registry = er.async_get(hass)
    for metric in METRIC_NAMES:
        registry.async_get_or_create(
            "number",
            DOMAIN,
            f"{entry.entry_id}_{metric}",
            suggested_object_id=f"esp_cat_panel_{metric}",
            config_entry=entry,
        )
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)

    def state(entity_id: str) -> str:
        value = hass.states.get(entity_id)
        assert value is not None, hass.states.async_entity_ids()
        return value.state

    assert state("sensor.esp_cat_panel_reaction_protocol") == "v1"
    assert state("binary_sensor.esp_cat_panel_widget_support") == "off"
    for metric in METRIC_NAMES:
        assert float(state(f"number.esp_cat_panel_{metric}")) == round(
            coordinator.personality.metrics[metric]
        )
    hunger = "number.esp_cat_panel_hunger"
    await hass.services.async_call(
        "number", "set_value", {"entity_id": hunger, "value": 54}, blocking=True
    )
    assert coordinator.personality.metrics["hunger"] == 54
    push.assert_not_awaited()
    feed = "button.esp_cat_panel_feed"
    await hass.services.async_call("button", "press", {"entity_id": feed}, blocking=True)
    assert "/react/happy/eat/" in _last_path(push)
    assert state("sensor.esp_cat_panel_last_interaction") == "eat"
    assert float(state(hunger)) == 42
    hass.states.async_set("binary_sensor.meeting", "on")
    await hass.async_block_till_done()
    assert state("binary_sensor.esp_cat_panel_meeting_mode") == "on"
    assert state(feed) == STATE_UNAVAILABLE
    hass.states.async_set("binary_sensor.meeting", "off")
    await hass.async_block_till_done()
    assert state(feed) != STATE_UNAVAILABLE
    interval = "number.esp_cat_panel_push_interval"
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        await hass.services.async_call(
            "number", "set_value", {"entity_id": interval, "value": 20}, blocking=True
        )
        await hass.async_block_till_done()
    assert entry.options == {**options, "push_interval": 20}
    assert entry.runtime_data.config["push_interval"] == 20
    assert float(state(interval)) == 20
    delay = "number.esp_cat_panel_door_delay"
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        await hass.services.async_call(
            "number", "set_value", {"entity_id": delay, "value": 7}, blocking=True
        )
        await hass.async_block_till_done()
    assert entry.options == {**options, "push_interval": 20, "door_delay_minutes": 7}
    assert float(state(delay)) == 7
    assert float(state(hunger)) == 42
    assert await hass.config_entries.async_unload(entry.entry_id)


async def test_metric_sliders_are_opt_in(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    await _setup_with_push(hass, entry, monkeypatch)
    registry = er.async_get(hass)
    for key in METRIC_NAMES:
        row = registry.async_get(f"number.esp_cat_panel_{key}")
        assert row and row.disabled_by == er.RegistryEntryDisabler.INTEGRATION
    assert hass.states.get("number.esp_cat_panel_push_interval") is not None


@pytest.mark.parametrize("v2", [False, True])
async def test_meeting_stops_retries(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, v2: bool
) -> None:
    entry = await _add_entry(hass, options=_flat_options())
    if v2:
        coordinator, _, send = await _setup_with_caps(
            hass, entry, monkeypatch, _widget_caps_payload()
        )
        assert hass.states.is_state("sensor.esp_cat_panel_reaction_protocol", "v2")
        assert hass.states.is_state("binary_sensor.esp_cat_panel_widget_support", "on")
    else:
        coordinator, send = await _setup_with_push(hass, entry, monkeypatch)

    def start_meeting(payload: str) -> None:
        if v2 or payload.startswith("/react/"):
            hass.states.async_set("binary_sensor.meeting", "on")
            raise PanelConnectionError("timeout")

    send.side_effect = start_meeting
    result = await coordinator.async_dispatch_reaction({"action": "wave", "emotion": "happy"})
    assert result["reason"] == "meeting"
    assert not result["dispatched"]
    assert sum(v2 or call.args[0].startswith("/react/") for call in send.await_args_list) == 1
    assert coordinator.connected
    await hass.async_block_till_done()
    assert await hass.config_entries.async_unload(entry.entry_id)
