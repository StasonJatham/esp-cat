from datetime import UTC, datetime
from pathlib import Path

from homeassistant.core import HomeAssistant
from homeassistant.helpers.template import Template
from homeassistant.util.yaml import load_yaml_dict

from .protocol_support import base_config, build_mood, snap


async def test_guard_helper_drives_generic_mood(hass: HomeAssistant) -> None:
    example = Path(__file__).parents[1] / "examples/esp_cat_helpers.example.yaml"
    package = await hass.async_add_executor_job(load_yaml_dict, example)
    assert "office_guard_mode" in package["input_boolean"]
    guard = next(
        sensor
        for group in package["template"]
        for sensor in group.get("binary_sensor", [])
        if sensor["unique_id"] == "office_guard_active"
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
        hass.states.async_set("sensor.office_presence", room)
        hass.states.async_set("input_boolean.office_guard_mode", manual)
        active = template.async_render(strict=True)
        assert isinstance(active, bool)
        snapshot = {entity: snap("on" if active else "off")}
        assert build_mood(cfg, snapshot, now) == expected
