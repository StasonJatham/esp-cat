from __future__ import annotations

import sys
from datetime import datetime
from pathlib import Path
from typing import TYPE_CHECKING, Any

COMPONENT_DIR = Path(__file__).resolve().parents[1] / "custom_components" / "esp_cat"
sys.path.insert(0, str(COMPONENT_DIR))

if TYPE_CHECKING:
    from custom_components.esp_cat import (
        ai_protocol,
        capabilities,
        director,
        personality,
        reaction,
        rules,
    )
    from custom_components.esp_cat.protocol import (
        COFFEE_KIND_COFFEE,
        COFFEE_KIND_ESPRESSO,
        COFFEE_KIND_LATTE_MACCHIATO,
        COFFEE_KINDS,
        COFFEE_SIGNAL_LETTERS,
        DEFAULTS,
        ENTITY_FIELDS,
        ENTITY_ROLES,
        MOOD_RULES,
        ROLES_BY_SECTION,
        SIGNAL_RULES,
        PanelTimers,
        build_mood,
        build_panel_url,
        build_signals,
        coffee_kind_for_state,
        format_day,
        format_humidity,
        format_measure,
        format_speed,
        format_temp,
        is_rain,
        match_coffee_kind,
        migrate_entry,
        normalize_coffee_kind,
        normalize_config,
        parse_float,
        stock_gains,
        stock_mood,
        trigger_states,
        truthy,
        validate_entities_settings,
        validate_entity_id,
        validate_panel_settings,
    )
else:
    import ai_protocol
    import capabilities
    import director
    import personality
    import reaction
    import rules
    from protocol import (
        COFFEE_KIND_COFFEE,
        COFFEE_KIND_ESPRESSO,
        COFFEE_KIND_LATTE_MACCHIATO,
        COFFEE_KINDS,
        COFFEE_SIGNAL_LETTERS,
        DEFAULTS,
        ENTITY_FIELDS,
        ENTITY_ROLES,
        MOOD_RULES,
        ROLES_BY_SECTION,
        SIGNAL_RULES,
        PanelTimers,
        build_mood,
        build_panel_url,
        build_signals,
        coffee_kind_for_state,
        format_day,
        format_humidity,
        format_measure,
        format_speed,
        format_temp,
        is_rain,
        match_coffee_kind,
        migrate_entry,
        normalize_coffee_kind,
        normalize_config,
        parse_float,
        stock_gains,
        stock_mood,
        trigger_states,
        truthy,
        validate_entities_settings,
        validate_entity_id,
        validate_panel_settings,
    )


def snap(
    state: object = "unknown",
    attributes: dict[str, Any] | None = None,
    last_updated: datetime | None = None,
    last_changed: datetime | None = None,
) -> dict[str, Any]:
    return {
        "state": state,
        "attributes": attributes or {},
        "last_updated": last_updated,
        "last_changed": last_changed,
    }


def base_config(**overrides: object) -> dict[str, Any]:
    config = {
        "meeting_entity": "binary_sensor.meeting",
        "coffee_entity": "binary_sensor.coffee",
        "coffee_trigger_state": "on",
        "coffee_window_minutes": 20,
        "door_entity": "binary_sensor.door",
        "door_delay_minutes": 10,
        "guard_entity": "binary_sensor.guard",
        "temperature_entity": "sensor.temp",
        "cold_temperature_entity": "sensor.cold",
        "humidity_entity": "sensor.humidity",
        "sun_entity": "sun.sun",
        "wan_down_entity": "sensor.down",
        "wan_up_entity": "sensor.up",
        "rain_entity": "binary_sensor.rain",
        "parcel_entity": "binary_sensor.parcel",
        "stock_0_entity": "sensor.stock0",
        "stock_1_entity": "",
        "stock_2_entity": "",
        "stock_3_entity": "",
        "cold_threshold": 19.0,
        "hot_threshold": 26.0,
    }
    config.update(overrides)
    return config


__all__ = [
    "COFFEE_KINDS",
    "COFFEE_KIND_COFFEE",
    "COFFEE_KIND_ESPRESSO",
    "COFFEE_KIND_LATTE_MACCHIATO",
    "COFFEE_SIGNAL_LETTERS",
    "COMPONENT_DIR",
    "DEFAULTS",
    "ENTITY_FIELDS",
    "ENTITY_ROLES",
    "MOOD_RULES",
    "ROLES_BY_SECTION",
    "SIGNAL_RULES",
    "PanelTimers",
    "ai_protocol",
    "base_config",
    "build_mood",
    "build_panel_url",
    "build_signals",
    "capabilities",
    "coffee_kind_for_state",
    "director",
    "format_day",
    "format_humidity",
    "format_measure",
    "format_speed",
    "format_temp",
    "is_rain",
    "match_coffee_kind",
    "migrate_entry",
    "normalize_coffee_kind",
    "normalize_config",
    "parse_float",
    "personality",
    "reaction",
    "rules",
    "snap",
    "stock_gains",
    "stock_mood",
    "trigger_states",
    "truthy",
    "validate_entities_settings",
    "validate_entity_id",
    "validate_panel_settings",
]
