from datetime import UTC, datetime, timedelta

import pytest
from homeassistant.core import HomeAssistant

from custom_components.esp_cat.protocol import PanelTimers, build_panel_url, normalize_config
from custom_components.esp_cat.protocol.config import validate_entities_settings
from custom_components.esp_cat.protocol.idle import idle_segment

from .integration_support import (
    _add_entry,
    _flat_options,
    _last_path,
    _setup_with_caps,
    _widget_caps_payload,
)

NOW = datetime(2026, 12, 25, 11, tzinfo=UTC)


def test_loop_and_preemption() -> None:
    modes = ["climate_trend", "office_time", "daylight", "printer", "solar"]
    config = normalize_config(
        {
            "room_theme": "berlin",
            "idle_widget": "slideshow",
            "idle_slides": modes,
            "temperature_entity": "sensor.temp",
            "office_presence_entity": "sensor.office",
            "print_status_entity": "sensor.status",
            "print_progress_entity": "sensor.progress",
            "print_end_entity": "sensor.end",
            "sun_entity": "sun.sun",
            "battery_soc_entity": "sensor.soc",
            "solar_power_entity": "sensor.pv",
            "home_power_entity": "sensor.load",
            "meeting_entity": "binary_sensor.meeting",
        }
    )
    snap: dict[str, object] = {
        "sensor.temp": "21",
        "sensor.office": "present",
        "sensor.status": "running",
        "sensor.progress": "82",
        "sensor.end": "2026-12-25T13:00:00+00:00",
        "sun.sun": {
            "state": "above_horizon",
            "attributes": {"next_setting": "2026-12-25T16:00:00+00:00"},
        },
        "sensor.soc": "10",
        "sensor.pv": "1010",
        "sensor.load": "219",
    }
    timers = PanelTimers()
    timers.office.record("climate_trend", NOW - timedelta(hours=13), "21")
    timers.office.record("office_time", NOW - timedelta(hours=1), "present")

    def wire(sec: int) -> str:
        return idle_segment(config, snap, NOW + timedelta(seconds=sec), timers)

    for i, letter in enumerate("THSPETHS"):
        assert wire(i * 60).startswith("," + letter)
        assert wire(i * 60 + 59).startswith("," + letter)
    snap["sensor.status"] = "idle"
    assert wire(480).startswith(",E")
    snap["sensor.status"] = "running"
    assert wire(481).startswith(",E")
    timers.bulletin = ",X1,Paul,_,"
    timers.bulletin_until = NOW.timestamp() + 488
    assert wire(487) == timers.bulletin
    assert timers.next_slide == timers.bulletin_until
    assert wire(488).startswith(",E")
    assert timers.next_slide == timers.slide_until
    timers.bulletin = ",X1,Paul,_,"
    timers.bulletin_until = NOW.timestamp() + 520
    snap["binary_sensor.meeting"] = "on"
    build_panel_url(
        config, snap, NOW + timedelta(seconds=490), timers, rooms=True, idle_widgets=True
    )
    assert not timers.bulletin and not timers.next_slide
    assert not timers.slide_until and not timers.slide_name
    assert wire(650).startswith(",E")
    assert wire(710).startswith(",T")
    assert validate_entities_settings({**config, "idle_slides": []})["base"] == "slides_required"
    assert (
        validate_entities_settings({**config, "print_status_entity": ""})["base"]
        == "idle_source_required"
    )


async def test_active_print_ends_immediately(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    options = _flat_options(
        room_theme="berlin",
        idle_widget="slideshow",
        idle_slides=["printer", "solar"],
        slide_seconds=17,
        print_status_entity="sensor.status",
        print_progress_entity="sensor.progress",
        print_end_entity="sensor.end",
        battery_soc_entity="sensor.soc",
        solar_power_entity="sensor.pv",
        home_power_entity="sensor.load",
    )
    entry = await _add_entry(hass, options=options)
    for k, v in {
        "status": "running",
        "progress": "37",
        "end": "2026-12-25T12:48:00+00:00",
        "soc": "15",
        "pv": "800",
        "load": "240",
    }.items():
        hass.states.async_set("sensor." + k, v)
    caps = _widget_caps_payload()
    caps["features"].extend(["rooms_v1", "office_v1", "idle_v1"])
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    await coordinator.async_push()
    assert ",P3,37_!," in _last_path(push)
    hass.states.async_set("sensor.status", "finish")
    await hass.async_block_till_done()
    assert ",E1,15.0,800_240," in _last_path(push)
    assert coordinator.sent_slide == "solar"
    assert 15 < coordinator.timers.slide_until - datetime.now(UTC).timestamp() <= 17
    await hass.config_entries.async_unload(entry.entry_id)
