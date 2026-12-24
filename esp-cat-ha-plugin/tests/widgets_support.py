from __future__ import annotations

import re
import sys
import unittest
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING, Any

COMPONENT_DIR = Path(__file__).resolve().parents[1] / "custom_components" / "esp_cat"
sys.path.insert(0, str(COMPONENT_DIR))

if TYPE_CHECKING:
    from custom_components.esp_cat import widgets
    from custom_components.esp_cat.protocol import truthy as protocol_truthy
    from custom_components.esp_cat.widgets import (
        DEFAULT_ICONS,
        DEFAULT_SLOT_TYPES,
        DEFAULT_UNITS,
        DEFAULT_WIDGETS,
        FALLBACK_ENTITIES,
        ICONS,
        LEGACY_SENSOR_OFFSET,
        MAX_SEGMENT_BYTES,
        ROOM_STATUS_OFFLINE,
        ROOM_STATUS_ONLINE,
        SLOT_COUNT,
        SLOT_FIELDS,
        UNITS,
        WIDGET_FIELDS,
        WIDGET_TYPES,
        clean_label,
        clean_room_status_text,
        clean_widgets_settings,
        compile_widget_segment,
        default_profile,
        default_widget_config,
        format_value,
        format_widget_segment,
        normalize_icon,
        normalize_unit,
        truthy,
        validate_widget_slot,
        validate_widgets_settings,
        widget_entity_ids,
        widget_key,
    )
else:
    import widgets
    from protocol import truthy as protocol_truthy
    from widgets import (
        DEFAULT_ICONS,
        DEFAULT_SLOT_TYPES,
        DEFAULT_UNITS,
        DEFAULT_WIDGETS,
        FALLBACK_ENTITIES,
        ICONS,
        LEGACY_SENSOR_OFFSET,
        MAX_SEGMENT_BYTES,
        ROOM_STATUS_OFFLINE,
        ROOM_STATUS_ONLINE,
        SLOT_COUNT,
        SLOT_FIELDS,
        UNITS,
        WIDGET_FIELDS,
        WIDGET_TYPES,
        clean_label,
        clean_room_status_text,
        clean_widgets_settings,
        compile_widget_segment,
        default_profile,
        default_widget_config,
        format_value,
        format_widget_segment,
        normalize_icon,
        normalize_unit,
        truthy,
        validate_widget_slot,
        validate_widgets_settings,
        widget_entity_ids,
        widget_key,
    )

NOW = datetime(2026, 12, 23, 14, 0, 30, tzinfo=UTC)
SENSOR_PAYLOAD = r"(?:-|[+-]?[0-9]+(?:\.[0-9]+)?):[A-Za-z0-9._-]+:[a-z0-9]+:[A-Z0-9_]{0,8}:[01]"


def entry_pattern(slot: int) -> re.Pattern[str]:
    payloads = (
        r"clock:[0-9]{4}",
        r"calendar:-",
        r"room_status:(?:-|[A-Z0-9_.-]{1,12})",
        r"pet:-",
        r"meeting:-",
        rf"sensor:{SENSOR_PAYLOAD}",
    )
    return re.compile(rf"{slot}=(?:{'|'.join(payloads)})")


def snap(state: object = "unknown", attributes: dict[str, Any] | None = None) -> dict[str, Any]:
    return {"state": state, "attributes": attributes or {}}


def legacy_config(**overrides: object) -> dict[str, Any]:
    config: dict[str, Any] = {
        "temperature_entity": "sensor.temp",
        "humidity_entity": "sensor.humidity",
        "wan_down_entity": "sensor.wan_down",
        "wan_up_entity": "sensor.wan_up",
    }
    config.update(overrides)
    return config


def profile_config(**slot_overrides: dict[str, Any]) -> dict[str, Any]:
    profile = default_profile()
    for slot, values in slot_overrides.items():
        profile[slot].update(values)
    return {"panel_widgets": profile}


def assert_segment_contract(test: unittest.TestCase, segment: str) -> None:
    test.assertLessEqual(len(segment.encode("ascii")), MAX_SEGMENT_BYTES)
    test.assertTrue(segment.isascii())
    test.assertNotRegex(segment, r"[^A-Za-z0-9=:,._+-]")
    slots = []
    for part in segment.split(","):
        raw_slot, _entry = part.split("=", 1)
        slot = int(raw_slot)
        slots.append(slot)
        test.assertRegex(part, entry_pattern(slot).pattern)
    test.assertEqual(slots, sorted(set(slots)))


__all__ = [
    "DEFAULT_ICONS",
    "DEFAULT_SLOT_TYPES",
    "DEFAULT_UNITS",
    "DEFAULT_WIDGETS",
    "FALLBACK_ENTITIES",
    "ICONS",
    "LEGACY_SENSOR_OFFSET",
    "MAX_SEGMENT_BYTES",
    "NOW",
    "ROOM_STATUS_OFFLINE",
    "ROOM_STATUS_ONLINE",
    "SLOT_COUNT",
    "SLOT_FIELDS",
    "UNITS",
    "WIDGET_FIELDS",
    "WIDGET_TYPES",
    "assert_segment_contract",
    "clean_label",
    "clean_room_status_text",
    "clean_widgets_settings",
    "compile_widget_segment",
    "default_profile",
    "default_widget_config",
    "format_value",
    "format_widget_segment",
    "legacy_config",
    "normalize_icon",
    "normalize_unit",
    "profile_config",
    "protocol_truthy",
    "snap",
    "truthy",
    "validate_widget_slot",
    "validate_widgets_settings",
    "widget_entity_ids",
    "widget_key",
    "widgets",
]
