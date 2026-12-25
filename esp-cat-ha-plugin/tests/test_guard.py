from datetime import UTC, datetime
from pathlib import Path

from homeassistant.core import HomeAssistant
from homeassistant.helpers.template import Template
from homeassistant.util.yaml import load_yaml_dict

from .protocol_support import base_config, build_mood, snap


async def test_guard_helper_drives_generic_mood(hass: HomeAssistant) -> None:
    example = Path(__file__).parents[1] / "examples/esp_cat_helpers.example.yaml"
    package = await hass.async_add_executor_job(load_yaml_dict, example)
    assert "buero_guard_mode" in package["input_boolean"]
    guard = next(
        sensor
        for group in package["template"]
        for sensor in group.get("binary_sensor", [])
        if sensor["unique_id"] == "buero_guard_active"
    )
    template = Template(guard["state"], hass)
    entity = guard["default_entity_id"]
    cfg = base_config(guard_entity=entity)
    now = datetime(2026, 12, 24, 10, tzinfo=UTC)
    for room, manual, expected in (
        ("empty", "off", "g"),
        ("empty", "on", "g"),
        ("present", "on", "g"),
        ("present", "off", "n"),
        ("unknown", "unavailable", "n"),
        ("unavailable", "on", "g"),
    ):
        hass.states.async_set("sensor.buero_raumstatus", room)
        hass.states.async_set("input_boolean.buero_guard_mode", manual)
        active = template.async_render(strict=True)
        assert isinstance(active, bool)
        snapshot = {entity: snap("on" if active else "off")}
        assert build_mood(cfg, snapshot, now) == expected


async def test_guard_duty_has_one_stable_two_minute_break_per_eight_minutes(
    hass: HomeAssistant,
) -> None:
    example = Path(__file__).parents[1] / "examples/esp_cat_helpers.example.yaml"
    package = await hass.async_add_executor_job(load_yaml_dict, example)
    source = next(
        sensor["state"]
        for group in package["template"]
        for sensor in group.get("binary_sensor", [])
        if sensor["unique_id"] == "esp_cat_wachkatze"
    )
    template = Template(source.replace("as_timestamp(now())", "stamp"), hass)
    guard = "binary_sensor.buero_guard_active"
    hass.states.async_set(guard, "on")
    state = hass.states.get(guard)
    assert state is not None
    start = state.last_changed.timestamp()
    for block in range(12):
        duty = [
            template.async_render({"stamp": start + 60 * (8 * block + minute)}, strict=True)
            for minute in range(8)
        ]
        assert [i for i, active in enumerate(duty) if not active] in ([2, 3], [4, 5])
    for inactive in ("off", "unavailable", "unknown"):
        hass.states.async_set(guard, inactive)
        assert template.async_render({"stamp": start}, strict=True) is False
