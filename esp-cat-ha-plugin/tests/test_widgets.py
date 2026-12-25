from __future__ import annotations

import unittest

from .widgets_support import (
    DEFAULT_ICONS,
    DEFAULT_SLOT_TYPES,
    DEFAULT_UNITS,
    DEFAULT_WIDGETS,
    FALLBACK_ENTITIES,
    ICONS,
    LEGACY_SENSOR_OFFSET,
    NOW,
    ROOM_STATUS_OFFLINE,
    ROOM_STATUS_ONLINE,
    SLOT_COUNT,
    SLOT_FIELDS,
    UNITS,
    WIDGET_FIELDS,
    WIDGET_TYPES,
    assert_segment_contract,
    clean_room_status_text,
    clean_widgets_settings,
    compile_widget_segment,
    default_profile,
    default_widget_config,
    format_value,
    format_widget_segment,
    legacy_config,
    profile_config,
    protocol_truthy,
    snap,
    truthy,
    validate_widgets_settings,
    widget_key,
    widgets,
)


class DefaultProfileTests(unittest.TestCase):
    def test_internet_outside_network_slots(self) -> None:
        cfg = {
            "wan_down_entity": "sensor.down",
            "wan_up_entity": "sensor.up",
            "latency_entity": "sensor.ping",
            "panel_widgets": {
                "1": {"type": "internet", "enabled": True},
                "7": {
                    "type": "sensor",
                    "entity_id": "sensor.watt",
                    "unit": "w",
                    "icon": "generic",
                    "enabled": True,
                },
                "8": {"type": "sensor", "entity_id": "sensor.another", "enabled": False},
            },
        }
        snapshot = {
            f"sensor.{k}": {"state": str(v)}
            for k, v in {"watt": 640, "down": 300, "up": 150, "ping": 8, "another": 45}.items()
        }
        self.assertFalse(validate_widgets_settings(cfg))
        self.assertIn("1=calendar:N_300_150_8", format_widget_segment(cfg, snapshot))
        self.assertEqual(widgets.widget_entity_ids(cfg), ["sensor.watt"])

    def test_default_profile_matches_current_layout(self) -> None:
        profile = default_profile()
        self.assertEqual(default_widget_config(), profile)
        self.assertEqual(set(profile), {str(slot) for slot in range(9)})
        expected_types = (
            "clock",
            "calendar",
            "room_status",
            "pet",
            "meeting",
            "sensor",
            "sensor",
            "sensor",
            "sensor",
        )
        self.assertEqual(expected_types, DEFAULT_SLOT_TYPES)
        for slot in range(SLOT_COUNT):
            item = profile[str(slot)]
            self.assertTrue(item["enabled"])
            self.assertEqual(item["type"], expected_types[slot])
            self.assertEqual(item["entity_id"], "")
            self.assertEqual(item["alert_entity"], "")
            self.assertEqual(item["text"], "")
            self.assertEqual(item["label"], "")
            self.assertEqual(set(item), set(SLOT_FIELDS))
        for index in range(4):
            slot = LEGACY_SENSOR_OFFSET + index
            self.assertEqual(profile[str(slot)]["icon"], DEFAULT_ICONS[index])
        self.assertEqual(len(DEFAULT_UNITS), 4)
        self.assertEqual(len(FALLBACK_ENTITIES), 4)
        self.assertEqual(len(DEFAULT_WIDGETS), 4)
        self.assertEqual(len(WIDGET_FIELDS), 4 * 5)
        self.assertEqual(ICONS[0], "thermo")
        self.assertEqual(UNITS[0], "C")
        self.assertEqual(
            set(WIDGET_TYPES), {"clock", "calendar", "room_status", "pet", "meeting", "sensor"}
        )

    def test_default_profile_has_no_hardcoded_entities(self) -> None:
        profile = default_profile()
        for item in profile.values():
            self.assertEqual(item["entity_id"], "")
            self.assertEqual(item["alert_entity"], "")
            self.assertEqual(item["label"], "")
            self.assertEqual(item["text"], "")

    def test_default_profile_compiles_clock_and_legacy_sensors(self) -> None:
        snapshot = {
            "sensor.temp": snap("21.8", {"unit_of_measurement": "°C"}),
            "sensor.humidity": snap("42.6", {"unit_of_measurement": "%"}),
            "sensor.wan_down": snap("34.3", {"unit_of_measurement": "Mbit/s"}),
            "sensor.wan_up": snap("7.8", {"unit_of_measurement": "Mbps"}),
        }
        segment = format_widget_segment(legacy_config(), snapshot, now=NOW)
        self.assertEqual(
            segment,
            "0=clock:1400,1=calendar:-,2=room_status:-,3=pet:-,4=meeting:-,"
            "5=sensor:21.8:C:thermo::0,6=sensor:42.6:pct:drop::0,"
            "7=sensor:34.3:mbit:down::0,8=sensor:7.8:mbit:up::0",
        )
        assert_segment_contract(self, segment)
        self.assertEqual(compile_widget_segment(legacy_config(), snapshot, now=NOW), segment)

    def test_malformed_slot_numbers_are_ignored(self) -> None:
        for slot in ("²", "9" * 5000):
            with self.subTest(slot=slot[:4]):
                config = {"panel_widgets": {slot: {"type": "sensor"}}}
                self.assertEqual(clean_widgets_settings(config), clean_widgets_settings({}))

    def test_clean_defaults_and_legacy_widget_keys(self) -> None:
        cleaned = clean_widgets_settings({})
        self.assertEqual(cleaned, default_profile())
        legacy = legacy_config(
            **{
                widget_key(0, "entity_id"): " sensor.room_temp ",
                widget_key(0, "label"): "ROOM_TMP",
                widget_key(0, "unit"): "°C",
                widget_key(0, "icon"): "thermometer",
                widget_key(0, "alert_entity"): " binary_sensor.window ",
                widget_key(1, "entity_id"): "sensor.room_humidity",
                widget_key(2, "label"): "WAN_DOWN",
                widget_key(3, "icon"): "upload",
            }
        )
        migrated = clean_widgets_settings(legacy)
        self.assertEqual(migrated["5"]["entity_id"], "sensor.room_temp")
        self.assertEqual(migrated["5"]["label"], "ROOM_TMP")
        self.assertEqual(migrated["5"]["unit"], "C")
        self.assertEqual(migrated["5"]["icon"], "thermo")
        self.assertEqual(migrated["5"]["alert_entity"], "binary_sensor.window")
        self.assertEqual(migrated["6"]["entity_id"], "sensor.room_humidity")
        self.assertEqual(migrated["7"]["label"], "WAN_DOWN")
        self.assertEqual(migrated["8"]["icon"], "up")
        self.assertEqual(validate_widgets_settings(legacy), {})
        self.assertEqual(validate_widgets_settings(migrated), {})
        sanitized = clean_widgets_settings(
            {widget_key(0, "label"): "room temp!", widget_key(0, "unit"): "nonsense unit"}
        )
        self.assertEqual(sanitized["5"]["label"], "ROOM_TEM")
        self.assertEqual(sanitized["5"]["unit"], "nonsenseunit")
        self.assertEqual(validate_widgets_settings(sanitized), {})
        self.assertEqual(validate_widgets_settings({}), {})

    def test_nested_panel_widgets_override_legacy_keys(self) -> None:
        config = legacy_config(
            widget_5_entity_id="sensor.legacy",
            **{
                widget_key(0, "entity_id"): "sensor.legacy",
                "panel_widgets": {
                    "5": {"entity_id": "sensor.new", "label": "NEW", "icon": "co2"},
                },
            },
        )
        cleaned = clean_widgets_settings(config)
        self.assertEqual(cleaned["5"]["entity_id"], "sensor.new")
        self.assertEqual(cleaned["5"]["label"], "NEW")
        self.assertEqual(cleaned["5"]["icon"], "co2")


class FormatTests(unittest.TestCase):
    def test_custom_sensor_replaces_legacy_entity(self) -> None:
        config = profile_config(
            **{
                "5": {
                    "entity_id": "sensor.co2",
                    "label": "co2",
                    "icon": "co2",
                    "unit": "ppm",
                }
            }
        )
        config.update(legacy_config())
        snapshot = {
            "sensor.temp": snap("99", {"unit_of_measurement": "°C"}),
            "sensor.co2": snap("812", {"unit_of_measurement": "ppm"}),
        }
        segment = format_widget_segment(config, snapshot, now=NOW)
        self.assertIn("5=sensor:812:ppm:co2:CO2:0", segment)
        self.assertEqual(segment.count("sensor:"), 4)
        assert_segment_contract(self, segment)

    def test_sensor_unit_resolution_and_defaults(self) -> None:
        config = profile_config(
            **{
                "5": {"entity_id": "sensor.power", "unit": "kW", "icon": "power"},
                "6": {"entity_id": "sensor.other"},
                "7": {"entity_id": "sensor.raw"},
            }
        )
        snapshot = {
            "sensor.power": snap("512", {"unit_of_measurement": "W"}),
            "sensor.other": snap("12"),
            "sensor.raw": "21.5",
        }
        segment = format_widget_segment(config, snapshot, now=NOW)
        self.assertIn("5=sensor:512:kW:power::0", segment)
        self.assertIn("6=sensor:12:pct:drop::0", segment)
        self.assertIn("7=sensor:21.5:mbit:down::0", segment)

    def test_custom_sensor_in_fixed_slot_uses_generic_defaults(self) -> None:
        config = profile_config(
            **{
                "0": {"type": "sensor", "entity_id": "sensor.custom"},
            }
        )
        snapshot = {"sensor.custom": snap("3.5")}
        segment = format_widget_segment(config, snapshot, now=NOW)
        self.assertTrue(segment.startswith("0=sensor:3.5:generic:generic::0,"))
        assert_segment_contract(self, segment)

    def test_unknown_unavailable_and_missing_values(self) -> None:
        config = profile_config(
            **{
                "5": {"entity_id": "sensor.a"},
                "6": {"entity_id": "sensor.b"},
                "7": {"entity_id": "sensor.c"},
                "8": {"entity_id": "sensor.d"},
            }
        )
        snapshot = {
            "sensor.a": snap("unknown"),
            "sensor.b": snap("unavailable"),
            "sensor.c": snap("abc"),
            "sensor.d": snap(None),
        }
        segment = format_widget_segment(config, snapshot, now=NOW)
        self.assertEqual(
            segment,
            "0=clock:1400,1=calendar:-,2=room_status:-,3=pet:-,4=meeting:-,"
            "5=sensor:-:C:thermo::0,6=sensor:-:pct:drop::0,"
            "7=sensor:-:mbit:down::0,8=sensor:-:mbit:up::0",
        )
        self.assertEqual(
            format_widget_segment(default_profile(), {}, now=NOW),
            "0=clock:1400,1=calendar:-,2=room_status:-,3=pet:-,4=meeting:-,"
            "5=sensor:-:C:thermo::0,6=sensor:-:pct:drop::0,"
            "7=sensor:-:mbit:down::0,8=sensor:-:mbit:up::0",
        )

    def test_alert_window_example_and_shared_truthiness(self) -> None:
        config = profile_config(
            **{
                "5": {
                    "entity_id": "sensor.room_temperature",
                    "label": "ROOM_TMP",
                    "icon": "thermo",
                    "alert_entity": "binary_sensor.window_open_recommended",
                }
            }
        )
        for state in (
            "on",
            "true",
            "yes",
            "1",
            "open",
            "home",
            "occupied",
            "active",
            "detected",
            True,
            1,
        ):
            snapshot = {
                "sensor.room_temperature": snap("27.4", {"unit_of_measurement": "°C"}),
                "binary_sensor.window_open_recommended": snap(state),
            }
            segment = format_widget_segment(config, snapshot, now=NOW)
            self.assertIn("5=sensor:27.4:C:thermo:ROOM_TMP:1", segment)
        for inactive in (
            "off",
            "false",
            "no",
            "0",
            "closed",
            "unknown",
            "unavailable",
            False,
            0,
            2,
            None,
        ):
            snapshot = {
                "sensor.room_temperature": snap("27.4", {"unit_of_measurement": "°C"}),
                "binary_sensor.window_open_recommended": snap(inactive),
            }
            segment = format_widget_segment(config, snapshot, now=NOW)
            self.assertIn("5=sensor:27.4:C:thermo:ROOM_TMP:0", segment)
        snapshot = {
            "sensor.room_temperature": snap("21.8", {"unit_of_measurement": "°C"}),
            "binary_sensor.window_open_recommended": snap("on"),
        }
        self.assertEqual(
            format_widget_segment(config, snapshot, now=NOW),
            "0=clock:1400,1=calendar:-,2=room_status:-,3=pet:-,4=meeting:-,"
            "5=sensor:21.8:C:thermo:ROOM_TMP:1,6=sensor:-:pct:drop::0,"
            "7=sensor:-:mbit:down::0,8=sensor:-:mbit:up::0",
        )

    def test_widgets_and_protocol_share_truthiness(self) -> None:
        self.assertEqual(widgets.TRUTHY_STATES, protocol_truthy.__globals__["TRUTHY_STATES"])
        for value in ("ON", " true ", 1, 2, None, False, "open", "off", 0.0):
            self.assertEqual(truthy(value), protocol_truthy(value), value)

    def test_all_seven_areas_support_the_same_sources(self) -> None:
        for i in widgets.AREAS:
            self.assertEqual(set(widgets.slot_types(i)), set(widgets.slot_types(0)))
            for kind, token in (
                ("wifi_rssi", "room_status:WIFI_RSSI"),
                ("weather", "calendar:WXT7_OSLO"),
                ("entity_state", "calendar:TXT_7"),
                ("internet", "calendar:INTERNET"),
                ("climate", "calendar:CLIMATE"),
            ):
                config = profile_config(
                    **{str(i): {"type": kind, "entity_id": "sensor.example", "text": "OSLO"}}
                )
                self.assertEqual(validate_widgets_settings(config), {})
                self.assertIn(
                    f"{i}={token}", format_widget_segment(config, {"sensor.example": "7"}, now=NOW)
                )

    def test_prepared_widgets_follow_live_values_and_negotiated_limits(self) -> None:
        config = profile_config(**{"2": {"type": "wifi_rssi", "text": "BUERO"}})
        config.update(
            latency_entity="sensor.ping", wan_down_entity="sensor.d", wan_up_entity="sensor.u"
        )
        profile = clean_widgets_settings(config)
        for latency, caps in (("9", None), ("unknown", {"widget_types": ["sensor"]}), ("2", None)):
            snapshot = {"sensor.ping": latency, "sensor.d": "300", "sensor.u": "50"}
            self.assertEqual(
                format_widget_segment(config, snapshot, NOW, caps, profile=profile),
                format_widget_segment(config, snapshot, NOW, caps),
            )
            self.assertEqual(profile, clean_widgets_settings(config))

    def test_internet_latency(self) -> None:
        config = profile_config()
        config.update(
            latency_entity="sensor.ping", wan_down_entity="sensor.d", wan_up_entity="sensor.u"
        )
        snapshot = {"sensor.d": "304.8", "sensor.u": "136.5", "sensor.ping": "8.238"}
        self.assertIn(
            "7=calendar:N_305_137_8,8=calendar:WIDE", format_widget_segment(config, snapshot)
        )
        snapshot["sensor.ping"] = "unavailable"
        self.assertIn("N_305_137_--", format_widget_segment(config, snapshot))
        config["panel_widgets"]["8"]["label"] = "CUSTOM"
        self.assertNotIn("calendar:N_", format_widget_segment(config, snapshot))

    def test_weather_header(self) -> None:
        slot = {"type": "weather", "text": "Berlin", "entity_id": "weather.home"}
        config = profile_config(**{"1": slot})
        self.assertEqual(validate_widgets_settings(config), {})
        self.assertEqual(validate_widgets_settings(profile_config(**{"2": slot})), {})
        for state, attrs, expected in (
            ("rainy", {"temperature": -2.7}, "R-3"),
            ("sunny", {"temperature": 68, "temperature_unit": "°F"}, "S20"),
            ("unavailable", {"temperature": 5}, "T--"),
            ("8.6", {}, "T9"),
        ):
            snapshot = {"weather.home": {"state": state, "attributes": attrs}}
            self.assertIn(
                f"1=calendar:WX{expected}_BERLIN", format_widget_segment(config, snapshot, now=NOW)
            )

    def test_wifi_icon_uses_local_signal(self) -> None:
        slot = {"type": "wifi_rssi", "text": "BUERO", "entity_id": "sensor.room"}
        config = profile_config(**{"2": slot})
        self.assertEqual(validate_widgets_settings(config), {})
        self.assertEqual(widgets.widget_entity_ids(config), [])
        self.assertEqual(validate_widgets_settings(profile_config(**{"1": slot})), {})
        self.assertIn("2=room_status:WIFI_RSSI", format_widget_segment(config, {}, now=NOW))
        self.assertEqual(config["panel_widgets"]["2"]["text"], "BUERO")

    def test_room_status_overrides_and_entity_status(self) -> None:
        text_config = profile_config(**{"2": {"text": "Büro West"}})
        self.assertIn("2=room_status:B_RO_WEST", format_widget_segment(text_config, {}, now=NOW))
        label_config = profile_config(**{"2": {"label": "room_a"}})
        self.assertIn("2=room_status:ROOM_A", format_widget_segment(label_config, {}, now=NOW))
        entity_config = profile_config(
            **{"2": {"entity_id": "binary_sensor.room_online", "text": ""}}
        )
        self.assertIn(
            f"2=room_status:{ROOM_STATUS_ONLINE}",
            format_widget_segment(
                entity_config, {"binary_sensor.room_online": snap("on")}, now=NOW
            ),
        )
        self.assertIn(
            f"2=room_status:{ROOM_STATUS_OFFLINE}",
            format_widget_segment(
                entity_config, {"binary_sensor.room_online": snap("off")}, now=NOW
            ),
        )
        self.assertIn(
            "2=room_status:-",
            format_widget_segment(
                entity_config, {"binary_sensor.room_online": snap("unavailable")}, now=NOW
            ),
        )
        self.assertEqual(clean_room_status_text("büro"), "B_RO")

    def test_disabled_slots_clear_legacy_pixels(self) -> None:
        config = profile_config(
            **{
                "0": {"enabled": False},
                "3": {"enabled": False},
                "5": {"enabled": False},
            }
        )
        segment = format_widget_segment(config, {}, now=NOW)
        for i in (0, 3, 5):
            self.assertIn(f"{i}=calendar:BLANK", segment)
        all_disabled = {
            "panel_widgets": {str(slot): {"enabled": False} for slot in range(SLOT_COUNT)}
        }
        hidden = format_widget_segment(all_disabled, {}, now=NOW)
        self.assertEqual(hidden.count("BLANK"), 7)
        self.assertEqual(hidden.count("WIDE"), 2)

    def test_value_formatting_rounding_and_clamping(self) -> None:
        self.assertEqual(format_value("21"), "21")
        self.assertEqual(format_value("21.0"), "21")
        self.assertEqual(format_value("21.5"), "21.5")
        self.assertEqual(format_value("21.777"), "21.78")
        self.assertEqual(format_value("-0.001"), "0")
        self.assertEqual(format_value("+3.14159"), "3.14")
        self.assertEqual(format_value("-12.345"), "-12.35")
        self.assertEqual(format_value(99999.99), "99999.99")
        self.assertEqual(format_value(99999.994), "99999.99")
        self.assertEqual(format_value(100000.005), "-")
        self.assertEqual(format_value(100000), "-")
        self.assertEqual(format_value(-100000), "-")
        self.assertEqual(format_value("nan"), "-")
        self.assertEqual(format_value("inf"), "-")
        self.assertEqual(format_value(True), "-")
        self.assertEqual(format_value("1e3"), "1000")
        self.assertEqual(format_value("21.5 C"), "-")
        self.assertEqual(format_value("10/2"), "-")
        self.assertEqual(format_value(None), "-")
        self.assertEqual(format_value([1]), "-")
