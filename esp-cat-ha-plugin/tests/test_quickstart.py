from datetime import UTC, datetime
from pathlib import Path

from homeassistant.core import HomeAssistant
from homeassistant.setup import async_setup_component
from homeassistant.util.yaml import load_yaml_dict

from .protocol_support import PanelTimers, build_panel_url, snap


async def test_quickstart_package_drives_panel(hass: HomeAssistant) -> None:
    example = Path(__file__).parents[1] / "examples/quickstart.yaml"
    package = await hass.async_add_executor_job(load_yaml_dict, example)
    for domain in ("input_boolean", "input_number"):
        assert await async_setup_component(hass, domain, package)
    meeting = "input_boolean.esp_cat_meeting"
    config = {
        "meeting_entity": meeting,
        "temperature_entity": "input_number.esp_cat_temperature",
        "humidity_entity": "input_number.esp_cat_humidity",
    }
    for mode in ("off", "on"):
        await hass.services.async_call(
            "input_boolean", f"turn_{mode}", {"entity_id": meeting}, blocking=True
        )
        snapshot = {}
        for key in config.values():
            state = hass.states.get(key)
            assert state is not None
            snapshot[key] = snap(state.state)
        path = build_panel_url(config, snapshot, datetime.now(UTC), PanelTimers())
        assert path.startswith(f"/21.0/{mode}/45.0/")
