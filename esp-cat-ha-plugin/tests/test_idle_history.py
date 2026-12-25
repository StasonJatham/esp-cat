from datetime import UTC, datetime, timedelta

import pytest
from homeassistant.core import HomeAssistant, State

from custom_components.esp_cat.idle_history import remember
from custom_components.esp_cat.protocol import PanelTimers

from .integration_support import _add_entry, _flat_options, _setup_with_caps, _widget_caps_payload


async def test_first_cat_detection_survives_departure(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entity = "binary_sensor.cat"
    options = _flat_options(room_theme="berlin", idle_widget="cat", hall_cat_entity=entity)
    entry = await _add_entry(hass, options=options)
    coordinator, _, _ = await _setup_with_caps(hass, entry, monkeypatch, _widget_caps_payload())
    hass.states.async_set(entity, "on")
    hass.states.async_set(entity, "off")
    await hass.async_block_till_done()
    await hass.config_entries.async_unload(entry.entry_id)
    assert coordinator.timers.idle_events["cat"][0] == entity


async def test_removing_presence_sensor_stops_office_time(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entity = "binary_sensor.presence"
    options = _flat_options(
        room_theme="berlin", idle_widget="office_time", office_presence_entity=entity
    )
    entry = await _add_entry(hass, options=options)
    coordinator, _, _ = await _setup_with_caps(hass, entry, monkeypatch, _widget_caps_payload())
    hass.states.async_set(entity, "on")
    await hass.async_block_till_done()
    assert coordinator.timers.office.since is not None
    hass.states.async_remove(entity)
    await hass.async_block_till_done()
    await hass.config_entries.async_unload(entry.entry_id)
    assert coordinator.timers.office.since is None


@pytest.mark.parametrize("key", ["window", "cat"])
def test_recorder_lag_cannot_replace_newer_event(key: str) -> None:
    timers = PanelTimers()
    now = datetime.now(UTC)
    source = "binary_sensor.contact"
    latest = (source, now.timestamp() - 10, now.timestamp())
    timers.idle_events[key] = latest
    states = [
        State(source, "on", last_changed=now - timedelta(minutes=5)),
        State(source, "off", last_changed=now - timedelta(minutes=2)),
    ]
    remember(timers, key, source, states)
    assert timers.idle_events[key] == latest
    remember(timers, key, "binary_sensor.other", states)
    assert timers.idle_events[key][0] == "binary_sensor.other"


def test_extreme_temperature_does_not_break_push() -> None:
    history = PanelTimers().office
    now = datetime.now(UTC)
    history.record("climate_trend", now - timedelta(hours=13), "1e308")
    assert history.trend(now.timestamp()) == ""
