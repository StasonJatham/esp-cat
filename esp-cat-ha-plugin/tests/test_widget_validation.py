from __future__ import annotations

import unittest
from typing import Any

from .widgets_support import (
    ICONS,
    LEGACY_SENSOR_OFFSET,
    MAX_SEGMENT_BYTES,
    NOW,
    SLOT_COUNT,
    UNITS,
    assert_segment_contract,
    clean_label,
    clean_room_status_text,
    clean_widgets_settings,
    default_profile,
    format_widget_segment,
    legacy_config,
    normalize_icon,
    normalize_unit,
    profile_config,
    snap,
    validate_widget_slot,
    validate_widgets_settings,
    widget_entity_ids,
    widget_key,
)


class NormalizationTests(unittest.TestCase):
    def test_unit_mapping_and_aliases(self) -> None:
        expected = {
            "°C": "C",
            "C": "C",
            "c": "C",
            "℃": "C",
            "%": "pct",
            "pct": "pct",
            "ppm": "ppm",
            "W": "W",
            "w": "W",
            "kW": "kW",
            "kw": "kW",
            "Mbit/s": "mbit",
            "Mbps": "mbit",
            "mbit": "mbit",
            "km/h": "kmh",
            "kmh": "kmh",
            "hPa": "hpa",
            "lx": "lux",
            "lux": "lux",
            "generic": "generic",
            "none": "none",
        }
        for raw, token in expected.items():
            self.assertEqual(normalize_unit(raw), token, raw)
        self.assertEqual(normalize_unit("dBm"), "dBm")
        self.assertEqual(normalize_unit(" V "), "V")
        self.assertEqual(normalize_unit("µg/m³"), "gm")
        self.assertEqual(normalize_unit("%%%"), "generic")
        self.assertEqual(normalize_unit("abcdefghijklmnop"), "abcdefghijkl")
        self.assertEqual(normalize_unit(""), "")
        self.assertEqual(normalize_unit(None), "")
        for token in UNITS:
            self.assertEqual(normalize_unit(token), token)

    def test_icon_aliases(self) -> None:
        self.assertEqual(normalize_icon("thermometer"), "thermo")
        self.assertEqual(normalize_icon("Temperature"), "thermo")
        self.assertEqual(normalize_icon("water"), "drop")
        self.assertEqual(normalize_icon("window_open"), "window")
        self.assertEqual(normalize_icon("solar"), "sun")
        self.assertEqual(normalize_icon("lightning"), "bolt")
        self.assertEqual(normalize_icon("plug"), "power")
        self.assertEqual(normalize_icon("air"), "wind")
        self.assertEqual(normalize_icon(""), "")
        for icon in ICONS:
            self.assertEqual(normalize_icon(icon), icon)

    def test_label_and_room_text_cleaning(self) -> None:
        self.assertEqual(clean_label(""), "")
        self.assertEqual(clean_label(None), "")
        self.assertEqual(clean_label("temp"), "TEMP")
        self.assertEqual(clean_label("room temp"), "ROOM_TEM")
        self.assertEqual(clean_label("  co2 level! "), "CO2_LEVE")
        self.assertEqual(clean_label("a__b"), "A_B")
        self.assertEqual(clean_label("___"), "")
        self.assertEqual(clean_label(123), "123")
        self.assertLessEqual(len(clean_label("abcdefghijkl")), 8)
        self.assertFalse(clean_label("a b c d e f g h").endswith("_"))
        self.assertEqual(clean_room_status_text("büro west"), "B_RO_WEST")
        self.assertEqual(clean_room_status_text(" room.a-b "), "ROOM.A-B")
        self.assertEqual(clean_room_status_text("a/b:c;d=e"), "A_B_C_D_E")
        self.assertLessEqual(len(clean_room_status_text("a_very_long_room_name")), 12)
        self.assertEqual(clean_room_status_text("___"), "")

    def test_clean_nested_and_invalid_types_fall_back(self) -> None:
        cleaned = clean_widgets_settings(
            {
                "panel_widgets": {
                    "0": {"type": "nope", "enabled": "off", "entity_id": 5, "text": "x/y"},
                    "99": {"type": "clock"},
                    "bad": {"type": "clock"},
                }
            }
        )
        self.assertEqual(set(cleaned), {str(slot) for slot in range(9)})
        self.assertEqual(cleaned["0"]["type"], "clock")
        self.assertFalse(cleaned["0"]["enabled"])
        self.assertEqual(cleaned["0"]["entity_id"], "")
        self.assertEqual(cleaned["0"]["text"], "X_Y")
        self.assertEqual(validate_widgets_settings(cleaned), {})
        list_form = clean_widgets_settings(
            {
                "panel_widgets": [
                    {"type": "sensor", "entity_id": "sensor.a"},
                    {"type": "pet", "enabled": False},
                ]
            }
        )
        self.assertEqual(list_form["0"]["type"], "sensor")
        self.assertFalse(list_form["1"]["enabled"])
        self.assertEqual(validate_widgets_settings(list_form), {})


class ValidationTests(unittest.TestCase):
    def test_valid_slot_settings(self) -> None:
        values = {
            "enabled": True,
            "type": "sensor",
            "entity_id": "sensor.room_temp",
            "label": "ROOM_TMP",
            "unit": "°C",
            "icon": "thermo",
            "alert_entity": "binary_sensor.window_open_recommended",
            "text": "BUERO",
        }
        self.assertEqual(validate_widget_slot(values, 5), {})
        self.assertEqual(validate_widget_slot({"unit": "dBm"}, 5), {})
        self.assertEqual(validate_widget_slot({"type": "room_status", "text": "A.B-C"}, 2), {})

    def test_invalid_slot_fields(self) -> None:
        for bad in ("sensor", "Sensor.Temp", "sensor.temp extra", "sensor.temp/", "sensor.temp!"):
            self.assertEqual(
                validate_widget_slot({"entity_id": bad, "alert_entity": bad}, 5),
                {"entity_id": "invalid_entity", "alert_entity": "invalid_entity"},
                bad,
            )
        self.assertEqual(
            validate_widget_slot({"entity_id": 123}, 5), {"entity_id": "invalid_entity"}
        )
        for bad in ("lower", "ABCDEFGHI", "A-B", "A B", "Ä", "A.B"):
            self.assertEqual(
                validate_widget_slot({"label": bad}, 5), {"label": "invalid_label"}, bad
            )
        self.assertEqual(validate_widget_slot({"label": 12}, 5), {"label": "invalid_label"})
        for bad in ("bad unit", "a:b", "a/b", "toolongunittoken"):
            self.assertEqual(validate_widget_slot({"unit": bad}, 5), {"unit": "invalid_unit"}, bad)
        self.assertEqual(validate_widget_slot({"unit": 5}, 5), {"unit": "invalid_unit"})
        for bad in ("sparkles", "thermo!", "a b"):
            self.assertEqual(validate_widget_slot({"icon": bad}, 5), {"icon": "invalid_icon"}, bad)
        self.assertEqual(validate_widget_slot({"icon": []}, 5), {"icon": "invalid_icon"})
        self.assertEqual(validate_widget_slot({"icon": "Thermometer"}, 5), {})
        for invalid_type in ("nope", 5, ""):
            self.assertEqual(
                validate_widget_slot({"type": invalid_type}, 0),
                {"type": "invalid_widget_type"},
                invalid_type,
            )
        self.assertEqual(validate_widget_slot({"type": "pet"}, 3), {})
        self.assertEqual(validate_widget_slot({"type": "Clock"}, 0), {})
        self.assertEqual(
            validate_widget_slot({"enabled": "maybe"}, 0), {"enabled": "invalid_widget_enabled"}
        )
        self.assertEqual(validate_widget_slot({"enabled": False}, 0), {})
        self.assertEqual(validate_widget_slot({"enabled": "off"}, 0), {})
        for bad in ("lower", "A B", "A/B", "TOOLONGTEXT123", "A:B"):
            self.assertEqual(
                validate_widget_slot({"text": bad}, 2), {"text": "invalid_widget_text"}, bad
            )
        self.assertEqual(validate_widget_slot({"text": 5}, 2), {"text": "invalid_widget_text"})

    def test_validate_whole_config_error_keys(self) -> None:
        profile = default_profile()
        profile["5"]["entity_id"] = "bad"
        profile["2"]["text"] = "bad token"
        errors = validate_widgets_settings({"panel_widgets": profile})
        self.assertEqual(errors["panel_widget_5_entity_id"], "invalid_entity")
        self.assertEqual(errors["panel_widget_2_text"], "invalid_widget_text")
        legacy_errors = validate_widgets_settings(
            {
                widget_key(0, "entity_id"): "bad",
                widget_key(2, "icon"): "nope",
                widget_key(3, "label"): "too_long_label",
            }
        )
        self.assertEqual(
            legacy_errors,
            {
                widget_key(0, "entity_id"): "invalid_entity",
                widget_key(2, "icon"): "invalid_icon",
                widget_key(3, "label"): "invalid_label",
            },
        )

    def test_malformed_input_types_do_not_raise(self) -> None:
        self.assertEqual(validate_widget_slot({"entity_id": None, "label": None}, 5), {})
        weird = {"label": ["ROOM"], "unit": {"x": 1}, "text": ["A"]}
        errors = validate_widget_slot(weird, 5)
        self.assertEqual(errors["label"], "invalid_label")
        self.assertEqual(errors["unit"], "invalid_unit")
        self.assertEqual(errors["text"], "invalid_widget_text")
        cleaned = clean_widgets_settings({"panel_widgets": {"5": weird}})
        self.assertEqual(validate_widgets_settings({"panel_widgets": cleaned}), {})


class GrammarAndCapsTests(unittest.TestCase):
    def test_all_slot_outputs_match_contract(self) -> None:
        config = profile_config(
            **{
                "0": {"type": "clock"},
                "1": {"type": "calendar"},
                "2": {"type": "room_status", "text": "BUERO"},
                "3": {"type": "pet"},
                "4": {"type": "meeting"},
                "5": {
                    "entity_id": "sensor.temp",
                    "label": "abcdefghij",
                    "icon": "co2",
                    "unit": "dBm",
                },
                "6": {"entity_id": "sensor.humidity", "alert_entity": "binary_sensor.alert"},
                "7": {"entity_id": "sensor.bad"},
                "8": {"entity_id": "sensor.wan_up"},
            }
        )
        snapshot = {
            "sensor.temp": snap("-12.345", {"unit_of_measurement": "°C"}),
            "sensor.humidity": snap("unknown"),
            "sensor.bad": snap("1/2"),
            "sensor.wan_up": snap("2"),
            "binary_sensor.alert": snap("on"),
        }
        segment = format_widget_segment(config, snapshot, now=NOW)
        self.assertEqual(
            segment,
            "0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,"
            "5=sensor:-12.35:dBm:co2:ABCDEFGH:0,6=sensor:-:pct:drop::1,"
            "7=sensor:-:mbit:down::0,8=sensor:2:mbit:up::0",
        )
        assert_segment_contract(self, segment)

    def test_malformed_config_cannot_inject_wire_tokens(self) -> None:
        config = {
            "panel_widgets": {
                "2": {"text": "evil/;:,=0=clock:0000"},
                "5": {
                    "entity_id": "sensor.temp",
                    "label": "BAD,LABEL=1/2",
                    "unit": "bad/unit:;",
                    "icon": "thermo/;=",
                    "alert_entity": "binary_sensor.a,=x",
                },
            }
        }
        segment = format_widget_segment(
            config,
            {
                "sensor.temp": snap("20", {"unit_of_measurement": "°C"}),
            },
            now=NOW,
        )
        assert_segment_contract(self, segment)
        self.assertIn("2=room_status:EVIL_0_CLOCK", segment)
        self.assertIn("5=sensor:20:badunit:thermo:BAD_LABE:0", segment)

    def test_caps_filter_slots_types_and_bytes(self) -> None:
        config = profile_config(**{"5": {"entity_id": "sensor.temp"}})
        snapshot = {"sensor.temp": snap("21")}
        caps_limited = {
            "widgets_supported": True,
            "widget_types": ["clock", "sensor"],
            "widget_slots": [0, 5],
            "max_widget_bytes": 512,
        }
        segment = format_widget_segment(config, snapshot, now=NOW, caps=caps_limited)
        self.assertEqual(segment, "0=clock:1400,5=sensor:21:C:thermo::0")
        fallback_type_caps = {
            "widgets_supported": True,
            "widget_types": ["sensor"],
            "widget_slots": [0, 5],
        }
        config_with_clock = profile_config(**{"0": {"type": "clock"}})
        segment = format_widget_segment(
            config_with_clock, snapshot, now=NOW, caps=fallback_type_caps
        )
        self.assertEqual(segment, "5=sensor:-:C:thermo::0")
        config_bad_type = profile_config(
            **{"0": {"type": "clock"}, "5": {"type": "pet", "entity_id": "sensor.temp"}}
        )
        segment = format_widget_segment(config_bad_type, snapshot, now=NOW, caps=fallback_type_caps)
        self.assertEqual(segment, "5=sensor:21:C:thermo::0")
        too_short = {
            "widgets_supported": True,
            "max_widget_bytes": 8,
        }
        self.assertEqual(format_widget_segment(config, snapshot, now=NOW, caps=too_short), "")

    def test_complete_default_segment_bounded(self) -> None:
        config = profile_config(
            **{
                "2": {"text": "ABCDEFGHIJKL"},
                **{
                    str(slot): {
                        "entity_id": f"sensor.entity_{slot}",
                        "label": "ABCDEFGH",
                        "unit": "abcdefghijkl",
                        "icon": "generic",
                        "alert_entity": "binary_sensor.alert",
                    }
                    for slot in range(LEGACY_SENSOR_OFFSET, SLOT_COUNT)
                },
            }
        )
        snapshot = {f"sensor.entity_{slot}": snap("-99999.99") for slot in range(5, 9)}
        snapshot["binary_sensor.alert"] = snap("on")
        segment = format_widget_segment(config, snapshot, now=NOW)
        assert_segment_contract(self, segment)
        self.assertLessEqual(len(segment.encode("ascii")), MAX_SEGMENT_BYTES)

    def test_widget_entity_ids_collects_sensor_and_alert_entities(self) -> None:
        overrides: dict[str, dict[str, Any]] = {
            "2": {"entity_id": "binary_sensor.room_online"},
            "5": {
                "entity_id": "sensor.co2",
                "alert_entity": "binary_sensor.window_open_recommended",
            },
            "6": {"enabled": False, "entity_id": "sensor.hidden"},
            "7": {"entity_id": "bad entity", "alert_entity": ""},
        }
        config = profile_config(**overrides)
        config.update(legacy_config())
        self.assertEqual(
            widget_entity_ids(config),
            [
                "binary_sensor.room_online",
                "binary_sensor.window_open_recommended",
                "sensor.co2",
                "sensor.hidden",
            ],
        )
        self.assertEqual(widget_entity_ids({}), [])
