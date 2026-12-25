from datetime import UTC, datetime, timedelta
from unittest.mock import AsyncMock, patch

import pytest
from homeassistant.core import HomeAssistant, State

from custom_components.esp_cat.idle_history import load_idle_history
from custom_components.esp_cat.protocol import PanelTimers, build_panel_url, normalize_config
from custom_components.esp_cat.protocol.config import validate_entities_settings
from custom_components.esp_cat.protocol.idle import idle_segment
from custom_components.esp_cat.protocol.schema import EXTRA_IDLE

from .integration_support import (
    _add_entry,
    _flat_options,
    _last_path,
    _setup_with_caps,
    _widget_caps_payload,
)

NOW = datetime(2026, 12, 25, 10, 30, tzinfo=UTC)


@pytest.mark.parametrize("theme", ["berlin", "mountains"])
@pytest.mark.parametrize(
    ("mode", "expected"),
    [
        ("daylight", "S7,5h_25_Min.,15:55_D@mmerung_16:37"),
        ("printer", "P7,71_!,Fertig_ca._12:48"),
        ("waste", "B0,Hausm~ll,28.12.__in_3_Tagen"),
        ("window", "W1,43_Min.,Seit_09:47"),
        ("cat", "C1,10:30_Uhr,Jetzt_erkannt"),
    ],
)
def test_idle_sources_and_gates(theme: str, mode: str, expected: str) -> None:
    cfg = normalize_config(
        {
            "room_theme": theme,
            "idle_widget": mode,
            "window_entity": "binary_sensor.window",
            "hall_cat_entity": "binary_sensor.cat",
            "print_progress_entity": "sensor.progress",
            "print_end_entity": "sensor.end",
            "waste_entity": "sensor.bin",
            "meeting_entity": "binary_sensor.meeting",
        }
    )
    snap = {
        "sun.sun": {
            "state": "above_horizon",
            "attributes": {
                "next_setting": NOW.replace(hour=15, minute=55),
                "next_dusk": NOW.replace(hour=16, minute=37),
                "elevation": 12.5,
            },
        },
        "binary_sensor.cat": {"state": "on", "last_changed": NOW},
        "binary_sensor.window": {"state": "on", "last_changed": NOW - timedelta(minutes=43)},
        "sensor.progress": {"state": "71"},
        "sensor.end": {"state": "2026-12-25T12:48:00Z"},
        "sensor.bin": {
            "state": "Hausmüll in 3 days",
            "attributes": {
                "2026-12-23": "Glas",
                "2026-12-31": "Wertstoffe",
                "2026-12-28": "Hausmüll",
            },
        },
    }
    timers = PanelTimers()
    assert idle_segment(cfg, snap, NOW, timers) == f",{expected},"

    def path(enabled: bool) -> str:
        return build_panel_url(cfg, snap, NOW, timers, rooms=True, idle_widgets=enabled)

    assert expected in path(True)
    assert expected not in path(False)
    snap["binary_sensor.meeting"] = {"state": "on"}
    assert expected not in path(True)


async def test_history_restored_from_selected_entities_only(hass: HomeAssistant) -> None:
    cfg = normalize_config(
        {"window_entity": "binary_sensor.window", "hall_cat_entity": "binary_sensor.cat"}
    )
    timers = PanelTimers()

    def event(entity: str, state: str, minutes: int) -> State:
        return State(entity, state, last_changed=NOW - timedelta(minutes=minutes))

    cat = "binary_sensor.cat"
    window = "binary_sensor.window"
    executor = AsyncMock(
        side_effect=[
            {cat: [event(cat, "on", 119), event(cat, "off", 118)]},
            {window: [event(window, "off", 3), event(window, "on", 46)]},
        ]
    )
    with (
        patch.object(hass.config, "components", {"recorder"}),
        patch("custom_components.esp_cat.idle_history.get_instance") as recorder,
    ):
        recorder.return_value.async_add_executor_job = executor
        await load_idle_history(hass, cfg, timers)
    restored = PanelTimers.from_dict(timers.to_dict())
    cfg["idle_widget"] = "window"
    assert "43_Min." in idle_segment(cfg, {}, NOW, restored)
    cfg["idle_widget"] = "cat"
    assert "08:31_Uhr" in idle_segment(cfg, {}, NOW, restored)
    cfg["hall_cat_entity"] = "binary_sensor.other"
    assert not idle_segment(cfg, {}, NOW, restored)


def test_dark_and_missing_config() -> None:
    cfg = normalize_config({"idle_widget": "daylight"})
    snap = {
        "sun.sun": {
            "state": "below_horizon",
            "attributes": {"next_rising": NOW + timedelta(hours=14)},
        }
    }
    assert idle_segment(cfg, snap, NOW, PanelTimers()) == ",N0,14h_00_Min.,00:30,"
    cfg["idle_widget"] = "printer"
    assert validate_entities_settings(cfg)["base"] == "idle_source_required"


async def test_printer_progress_push(hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch) -> None:
    options = _flat_options(
        room_theme="berlin",
        idle_widget="printer",
        print_progress_entity="sensor.progress",
        print_end_entity="sensor.end",
    )
    entry = await _add_entry(hass, options=options)
    hass.states.async_set("sensor.progress", "67")
    hass.states.async_set("sensor.end", "2026-12-25T12:48:00+00:00")
    caps = _widget_caps_payload()
    caps["features"].extend(["rooms_v1", "idle_v1"])
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    await coordinator.async_push()
    assert ",P6,67_!," in _last_path(push)
    hass.states.async_set("sensor.progress", "75")
    await hass.async_block_till_done()
    assert ",P7,75_!," in _last_path(push)
    await hass.config_entries.async_unload(entry.entry_id)


async def test_live_solar(hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch) -> None:
    options = _flat_options(
        room_theme="berlin",
        idle_widget="solar",
        battery_soc_entity="sensor.soc",
        solar_power_entity="sensor.pv",
        home_power_entity="sensor.load",
    )
    entry = await _add_entry(hass, options=options)
    hass.states.async_set("sensor.soc", "9.7")
    hass.states.async_set("sensor.pv", "1.01", {"unit_of_measurement": "kW"})
    hass.states.async_set("sensor.load", "229")
    caps = _widget_caps_payload()
    caps["features"].extend(["rooms_v1", "office_v1"])
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    await coordinator.async_push()
    assert ",E1,9.7,1010_229," in _last_path(push)
    hass.states.async_set("sensor.load", "319")
    await hass.async_block_till_done()
    assert ",E1,9.7,1010_319," in _last_path(push)
    await hass.config_entries.async_unload(entry.entry_id)


def test_office_cards() -> None:
    timers = PanelTimers()

    def card(mode: str, *states: str) -> str:
        fields = EXTRA_IDLE[mode]
        cfg = normalize_config({"idle_widget": mode, **dict(zip(fields, fields, strict=True))})
        return idle_segment(cfg, dict(zip(fields, states, strict=True)), NOW, timers)

    assert card("solar", "0", "0", "0") == ",E0,0.0,0_0,"
    assert card("solar", "unavailable", "1", "2") == ""
    assert card("forecast", "372", "466", "2026-12-26T12:00:00+00:00") == ",F0,372,466_12:00,"
    assert card("office_status", "present", "without").startswith(",A1,")
    assert card("office_status", "unclear", "unclear").startswith(",A1,")
    assert card("office_status", "empty", "without").startswith(",A0,")
    assert card("workstation", "98", "156") == ",R6,98,156_9,"
    assert card("ups", "1056", "100", "30") == ",U9,17:36,100_30,"
    timers.office.record("office_time", NOW - timedelta(minutes=40), "present")
    timers.office.record("office_time", NOW - timedelta(minutes=10), "unclear")
    assert ",0h_30_Min.," in card("office_time", "unclear")
    timers.office.record("climate_trend", NOW - timedelta(hours=12), "21")
    timers.office.record("climate_trend", NOW - timedelta(hours=1), "21.21")
    assert card("climate_trend", "21.21") == ",T0,0.21,000000000009,"


def test_hourly_bars_weight_elapsed_time_and_ignore_brief_outages() -> None:
    history = PanelTimers().office
    for minutes, value in [(721, "20"), (105, "24"), (60, "29"), (45, "unavailable"), (40, "29")]:
        history.record("climate_trend", NOW - timedelta(minutes=minutes), value)
    assert history.trend(NOW.timestamp()) == ",T0,9.00,000000000039,"
    history.record("climate_trend", NOW, "unknown")
    assert history.trend(NOW.timestamp()) == ""


def test_twelve_hours_fit_in_bounded_temperature_history() -> None:
    history = PanelTimers().office
    for seconds in range(43260, -1, -5):
        history.record("climate_trend", NOW - timedelta(seconds=seconds), "21")
    assert history.trend(NOW.timestamp()) == ",T0,0.00,000000000000,"


@pytest.mark.parametrize(
    ("minutes", "angle", "level"),
    [(150, 25.0, 9), (120, 9.0, 6), (60, 4.0, 4), (5, 0.3, 1), (5, 6.0, 1), (1, -0.5, 0)],
)
def test_solar_height_tracks_elevation_and_set_time(minutes: int, angle: float, level: int) -> None:
    config = normalize_config({"idle_widget": "daylight"})
    attrs = {"next_setting": NOW + timedelta(minutes=minutes), "elevation": angle}
    snap = {"sun.sun": {"state": "above_horizon", "attributes": attrs}}
    assert idle_segment(config, snap, NOW, PanelTimers()).startswith(f",S{level},")
