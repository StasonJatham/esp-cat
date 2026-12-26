from __future__ import annotations

import json
import unittest
from datetime import UTC, datetime, timedelta

from .protocol_support import (
    COFFEE_KIND_COFFEE,
    COFFEE_KIND_ESPRESSO,
    COFFEE_KIND_LATTE_MACCHIATO,
    COFFEE_KINDS,
    COFFEE_SIGNAL_LETTERS,
    COMPONENT_DIR,
    DEFAULTS,
    ENTITY_FIELDS,
    PanelTimers,
    base_config,
    build_panel_url,
    build_signals,
    coffee_kind_for_state,
    match_coffee_kind,
    normalize_coffee_kind,
    normalize_config,
    snap,
)


class CoffeeTests(unittest.TestCase):
    def test_coffee_kinds_and_timer_persistence(self) -> None:
        self.assertEqual(COFFEE_KINDS, ("coffee", "espresso", "latte_macchiato"))
        self.assertEqual(
            COFFEE_SIGNAL_LETTERS,
            {"coffee": "k", "espresso": "e", "latte_macchiato": "l"},
        )
        self.assertEqual(normalize_coffee_kind(" Espresso "), "espresso")
        self.assertEqual(normalize_coffee_kind("Latte_Macchiato"), "latte_macchiato")
        self.assertEqual(normalize_coffee_kind("unknown"), "coffee")
        self.assertEqual(normalize_coffee_kind(None), "coffee")
        timers = PanelTimers()
        self.assertEqual(timers.coffee_kind, COFFEE_KIND_COFFEE)
        self.assertIsNone(timers.active_coffee_kind(1000, 10))
        timers.note_coffee(1000, COFFEE_KIND_ESPRESSO)
        self.assertEqual(timers.coffee_kind, COFFEE_KIND_ESPRESSO)
        self.assertEqual(timers.active_coffee_kind(1000, 10), COFFEE_KIND_ESPRESSO)
        self.assertEqual(timers.active_coffee_kind(1599, 10), COFFEE_KIND_ESPRESSO)
        self.assertIsNone(timers.active_coffee_kind(1600, 10))
        self.assertEqual(timers.coffee_signal(1000, 10), "e")
        self.assertEqual(timers.coffee_signal(1599, 10), "e")
        self.assertEqual(timers.coffee_signal(1600, 10), "")
        timers.note_coffee(2000, COFFEE_KIND_LATTE_MACCHIATO)
        self.assertEqual(timers.coffee_signal(2000, 10), "l")
        timers.note_coffee(3000)
        self.assertEqual(timers.coffee_signal(3000, 10), "k")
        timers.note_coffee(4000, "invalid")
        self.assertEqual(timers.coffee_signal(4000, 10), "k")
        data = timers.to_dict()
        self.assertEqual(data["version"], 1)
        self.assertEqual(data["coffee_kind"], "coffee")
        restored = PanelTimers.from_dict(json.loads(json.dumps(data)))
        self.assertEqual(restored.coffee_kind, "coffee")
        espresso = PanelTimers()
        espresso.note_coffee(5000, "espresso")
        restored_espresso = PanelTimers.from_dict(json.loads(json.dumps(espresso.to_dict())))
        self.assertEqual(restored_espresso.coffee_kind, "espresso")
        self.assertEqual(restored_espresso.coffee_made_at, 5000)
        old_data = {
            "version": 1,
            "meeting_start": None,
            "total_seconds": 0,
            "day": None,
            "last_session": None,
            "coffee_made_at": 1234,
        }
        old = PanelTimers.from_dict(old_data)
        self.assertEqual(old.coffee_kind, "coffee")
        self.assertEqual(old.coffee_made_at, 1234)
        bad = PanelTimers.from_dict({**old_data, "coffee_kind": "mocha"})
        self.assertEqual(bad.coffee_kind, "coffee")

    def test_coffee_signals_and_panel_url(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(
            coffee_window_minutes=10,
            hot_threshold=20.0,
        )
        snapshot = {
            "binary_sensor.rain": snap("rainy"),
            "binary_sensor.parcel": snap("on"),
            "sensor.temp": snap("25"),
            "sensor.humidity": snap("40"),
            "sun.sun": snap("on"),
            "sensor.down": snap("1"),
            "sensor.up": snap("2"),
        }
        expected_by_kind = {
            "coffee": "rpk",
            "espresso": "rpe",
            "latte_macchiato": "rpl",
        }
        for kind, expected in expected_by_kind.items():
            with self.subTest(kind=kind):
                timers = PanelTimers()
                timers.note_coffee(now.timestamp(), kind)
                signals = build_signals(cfg, snapshot, now, timers)
                self.assertEqual(signals, expected)
                coffee_letters = [letter for letter in signals if letter in "kel"]
                self.assertEqual(len(coffee_letters), 1)
                self.assertEqual(coffee_letters[0], COFFEE_SIGNAL_LETTERS[kind])
                path = build_panel_url(cfg, snapshot, now, timers)
                parts = path.lstrip("/").split("/")
                self.assertEqual(parts[11], expected)
                self.assertIn(COFFEE_SIGNAL_LETTERS[kind], parts[11])
                plus_599 = now + timedelta(seconds=599)
                self.assertEqual(build_signals(cfg, snapshot, plus_599, timers), expected)
                plus_600 = now + timedelta(seconds=600)
                no_coffee = build_signals(cfg, snapshot, plus_600, timers)
                self.assertEqual(no_coffee, "rp")
                self.assertFalse(any(letter in no_coffee for letter in "kel"))
        timers = PanelTimers()
        timers.note_coffee(now.timestamp(), "espresso")
        no_snacks = {
            "sensor.temp": snap("19"),
            "sensor.humidity": snap("40"),
            "sun.sun": snap("on"),
            "sensor.down": snap("1"),
            "sensor.up": snap("2"),
        }
        self.assertEqual(build_signals(cfg, no_snacks, now, timers), "e")

    def test_coffee_program_state_matching(self) -> None:
        cfg = normalize_config(
            {},
            {
                "coffee_espresso_states": "Espresso, Doppio",
                "coffee_latte_states": "Latte Macchiato, Latte, Caffè Latte",
                "coffee_coffee_states": "Coffee, Kaffee",
            },
        )
        self.assertEqual(match_coffee_kind(cfg, "espresso"), "espresso")
        self.assertEqual(match_coffee_kind(cfg, " DOPPIO "), "espresso")
        self.assertEqual(match_coffee_kind(cfg, "latte"), "latte_macchiato")
        self.assertEqual(match_coffee_kind(cfg, "Latte Macchiato"), "latte_macchiato")
        self.assertEqual(match_coffee_kind(cfg, "kaffee"), "coffee")
        self.assertIsNone(match_coffee_kind(cfg, "Rinsing"))
        self.assertIsNone(match_coffee_kind(cfg, ""))
        self.assertIsNone(match_coffee_kind(cfg, None))
        self.assertEqual(coffee_kind_for_state(cfg, "Latte"), COFFEE_KIND_LATTE_MACCHIATO)
        self.assertEqual(coffee_kind_for_state(cfg, "Rinsing"), COFFEE_KIND_COFFEE)
        self.assertEqual(DEFAULTS["coffee_window_minutes"], 10)
        self.assertEqual(DEFAULTS["coffee_espresso_states"], "Espresso")
        for program in ("Latte Macchiato", "Latte", "Cappuccino", "Milk froth"):
            self.assertIn(program, str(DEFAULTS["coffee_latte_states"]).split(", "))
        self.assertEqual(DEFAULTS["coffee_coffee_states"], "Coffee, Kaffee")
        self.assertEqual(DEFAULTS["coffee_program_entity"], "")
        self.assertIn("coffee_program_entity", ENTITY_FIELDS)


class PackagingTests(unittest.TestCase):
    def test_manifest_and_translations(self) -> None:
        manifest = json.loads((COMPONENT_DIR / "manifest.json").read_text())
        self.assertEqual(manifest["domain"], "esp_cat")
        self.assertEqual(manifest["name"], "ESP Cat Panel")
        self.assertTrue(manifest["config_flow"])
        self.assertEqual(manifest["iot_class"], "local_push")
        self.assertEqual(manifest["requirements"], [])
        self.assertTrue(manifest["codeowners"])
        self.assertEqual(manifest["integration_type"], "hub")
        self.assertNotIn("example", json.dumps(manifest))
        if "documentation" in manifest:
            self.assertNotIn("example", manifest["documentation"])
        if "issue_tracker" in manifest:
            self.assertNotIn("example", manifest["issue_tracker"])
        self.assertIsInstance(manifest["version"], str)

        strings = json.loads((COMPONENT_DIR / "strings.json").read_text())
        en = json.loads((COMPONENT_DIR / "translations" / "en.json").read_text())
        de = json.loads((COMPONENT_DIR / "translations" / "de.json").read_text())
        self.assertEqual(strings, en)
        self.assertEqual(set(strings), set(de))
        self.assertEqual(
            set(strings["config"]["error"]),
            set(de["config"]["error"]),
        )
        self.assertEqual(
            set(strings["options"]["error"]),
            set(de["options"]["error"]),
        )
        for step in ("user",):
            self.assertIn(step, strings["config"]["step"])
            self.assertIn(step, de["config"]["step"])
        for step in ("reconfigure", "reauth_confirm"):
            self.assertIn(step, strings["config"]["step"])
            self.assertIn(step, de["config"]["step"])
        expected_steps = {
            "init",
            "entities",
            "widgets",
            "widget_edit",
            "ai",
            "rules",
            "add_rule",
            "edit_rule",
            "delete_rule",
        }
        self.assertEqual(set(strings["options"]["step"]), expected_steps)
        self.assertEqual(set(de["options"]["step"]), expected_steps)
        self.assertEqual(
            set(strings["options"]["step"]["init"]["menu_options"]),
            {"entities", "widgets", "ai", "rules", "save"},
        )
        self.assertEqual(
            set(strings["options"]["step"]["init"]["menu_options"]),
            set(de["options"]["step"]["init"]["menu_options"]),
        )
        widget_menu = set(strings["options"]["step"]["widgets"]["menu_options"])
        self.assertEqual(widget_menu, {*(f"slot_{slot}" for slot in (0, 1, 2, 3, 4, 5, 7)), "back"})
        self.assertEqual(widget_menu, set(de["options"]["step"]["widgets"]["menu_options"]))
        widget_fields = {
            *(
                f"second_{key}"
                for key in ("enabled", "entity_id", "label", "unit", "icon", "alert_entity")
            ),
            "enabled",
            "type",
            "entity_id",
            "label",
            "unit",
            "icon",
            "alert_entity",
            "text",
        }
        self.assertEqual(set(strings["options"]["step"]["widget_edit"]["data"]), widget_fields)
        self.assertEqual(
            set(strings["options"]["step"]["widget_edit"]["data_description"]), widget_fields
        )
        self.assertEqual(widget_fields, set(de["options"]["step"]["widget_edit"]["data"]))
        self.assertEqual(
            widget_fields, set(de["options"]["step"]["widget_edit"]["data_description"])
        )
        for error_key in ("invalid_widget_type", "invalid_widget_enabled", "invalid_widget_text"):
            self.assertIn(error_key, strings["options"]["error"])
            self.assertIn(error_key, de["options"]["error"])
        sections = strings["options"]["step"]["entities"]["sections"]
        de_sections = de["options"]["step"]["entities"]["sections"]
        expected_sections = {
            "core",
            "climate",
            "events",
            "stocks",
            "advanced",
            "sources",
            "security",
            "coffee",
            "weather",
            "idle",
        }
        self.assertEqual(set(sections), expected_sections)
        self.assertEqual(set(de_sections), expected_sections)
        ai_data = set(strings["options"]["step"]["ai"]["data"])
        self.assertEqual(
            ai_data,
            {
                "ai_base_url",
                "ai_model",
                "ai_api_key",
                "ai_timeout_seconds",
                "ai_system_prompt",
                "ai_temperature",
                "ai_max_tokens",
                "ai_json_schema",
                "ai_thinking",
            },
        )
        self.assertEqual(ai_data, set(de["options"]["step"]["ai"]["data"]))
        self.assertEqual(
            set(strings["options"]["step"]["add_rule"]["data"]),
            set(de["options"]["step"]["add_rule"]["data"]),
        )
        self.assertIn("emotion", strings["options"]["step"]["add_rule"]["data"])
        self.assertIn("cooldown_ms", strings["options"]["step"]["add_rule"]["data"])
        self.assertIn("rule_id", strings["options"]["step"]["edit_rule"]["data"])
        expected_fields = {
            "meeting_elapsed_entity",
            "meeting_last_start_entity",
            "meeting_last_end_entity",
            "meeting_total_entity",
            "coffee_kind_entity",
            "cold_entity",
            "hot_entity",
            "stock_slot_entity",
            "stock_price_entity",
            "stock_change_entity",
            "meeting_entity",
            "coffee_entity",
            "coffee_program_entity",
            "coffee_trigger_state",
            "bonus_seconds",
            "coffee_window_minutes",
            "coffee_espresso_states",
            "coffee_latte_states",
            "coffee_coffee_states",
            "door_entity",
            "visitor_framing",
            "visitor_entity",
            "visitor_property_entity",
            "gate_person_entity",
            "replay_gate",
            "doorbell_entity",
            "replay_camera",
            "replay_zone",
            "replay_topic",
            "visitor_camera_entity",
            "door_delay_minutes",
            "guard_entity",
            "temperature_entity",
            "cold_temperature_entity",
            "humidity_entity",
            "sun_entity",
            "wan_down_entity",
            "wan_up_entity",
            "latency_entity",
            "internet_entity",
            "holiday_entity",
            "rain_entity",
            "room_theme",
            "room_weather_entity",
            "weather_warning_entity",
            "pollen_entity",
            "learn_habits",
            "idle_widget",
            "idle_slides",
            "slide_seconds",
            "reading_speed_wpm",
            "print_status_entity",
            "window_entity",
            "print_progress_entity",
            "print_end_entity",
            "waste_entity",
            "hall_cat_entity",
            "battery_soc_entity",
            "solar_power_entity",
            "home_power_entity",
            "solar_remaining_entity",
            "solar_tomorrow_entity",
            "solar_peak_entity",
            "office_presence_entity",
            "headphones_entity",
            "pc_power_entity",
            "rack_power_entity",
            "ups_runtime_entity",
            "ups_charge_entity",
            "ups_load_entity",
            "vacuum_entity",
            "parcel_entity",
            "stock_0_entity",
            "stock_1_entity",
            "stock_2_entity",
            "stock_3_entity",
            "cold_threshold",
            "hot_threshold",
            "stock_gain_threshold",
            "stock_loss_threshold",
            "firmware_auto_update",
            "push_interval",
        }
        found_fields = set()
        for section in sections.values():
            found_fields.update(section["data"])
            self.assertIn("name", section)
            self.assertIn("description", section)
            self.assertEqual(set(section["data"]), set(section["data_description"]))
        expected_fields.update(f"source_{slot}" for slot in range(9))
        self.assertEqual(found_fields, expected_fields)
        for section in expected_sections:
            self.assertEqual(
                set(sections[section]["data"]),
                set(de_sections[section]["data"]),
            )
        self.assertIn("connected", strings["entity"]["binary_sensor"])
        self.assertEqual(
            set(strings["exceptions"]),
            set(de["exceptions"]),
        )
        for key in (
            "invalid_reaction",
            "ai_not_configured",
            "ai_invalid_base_url",
            "ai_request_failed",
            "ai_invalid_json",
            "ai_bad_response",
            "ai_invalid_reaction",
            "debug_disabled",
        ):
            self.assertIn(key, strings["exceptions"])
            self.assertIn(key, de["exceptions"])
        self.assertEqual(
            set(strings["services"]),
            {"fetch_logs", "fetch_debug", "notify", "react", "personality"},
        )
        self.assertEqual(
            set(de["services"]),
            {"fetch_logs", "fetch_debug", "notify", "react", "personality"},
        )
        fields = set(strings["services"]["react"]["fields"])
        self.assertEqual(fields, set(de["services"]["react"]["fields"]))
        self.assertTrue(
            {
                "input",
                "reaction",
                "context",
                "entities",
                "preview",
                "fallback",
                "base_url",
                "api_key",
                "model",
            }
            <= fields
        )
        icons = json.loads((COMPONENT_DIR / "icons.json").read_text())
        self.assertIn("notify", icons["services"])
        for locale in (strings, de):
            self.assertIn("inbox_full", locale["exceptions"])
            self.assertEqual(
                set(locale["services"]["notify"]["fields"]),
                {"entry_id", "message", "duration_seconds", "require_ack"},
            )
        self.assertIn("react", icons["services"])
        self.assertNotIn("react_ai", icons["services"])
        self.assertIn("entities", icons["options"]["step"])
        self.assertIn("widgets", icons["options"]["step"])
        self.assertIn("widget_edit", icons["options"]["step"])
        services_yaml = (COMPONENT_DIR / "services.yaml").read_text()
        self.assertNotIn("react_ai:", services_yaml)
        for name in (
            "notify:",
            "fetch_logs:",
            "fetch_debug:",
            "react:",
            "personality:",
        ):
            self.assertIn(name, services_yaml)
        self.assertTrue((COMPONENT_DIR / "brand" / "icon.png").is_file())
        self.assertTrue((COMPONENT_DIR / "brand" / "logo.png").is_file())
        self.assertTrue((COMPONENT_DIR / "icons.json").is_file())
        self.assertEqual(manifest["version"], "2.29.5")
