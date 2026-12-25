from __future__ import annotations

import json
import unittest
from datetime import UTC, datetime, timedelta, timezone

from .protocol_support import (
    DEFAULTS,
    ENTITY_FIELDS,
    ENTITY_ROLES,
    MOOD_RULES,
    ROLES_BY_SECTION,
    SIGNAL_RULES,
    PanelTimers,
    base_config,
    build_mood,
    build_panel_url,
    build_signals,
    format_day,
    format_humidity,
    format_measure,
    format_speed,
    format_temp,
    is_rain,
    migrate_entry,
    normalize_config,
    parse_float,
    snap,
    stock_gains,
    stock_mood,
    trigger_states,
    truthy,
    validate_entities_settings,
    validate_entity_id,
    validate_panel_settings,
)


class UrlTests(unittest.TestCase):
    def test_generic_entities_are_authoritative(self) -> None:
        now = datetime(2026, 12, 24, 10, 0, tzinfo=UTC)
        timers = PanelTimers()
        timers.note_coffee(now.timestamp())
        before = timers.to_dict()
        values = {
            "meeting": "off",
            "meeting_elapsed": "3761",
            "meeting_total": "82",
            "meeting_last_start": "2026-12-23T08:59:00+00:00",
            "meeting_last_end": "2026-12-23T09:51:00+00:00",
            "coffee_kind": "espresso",
            "hot": "off",
            "cold": "off",
            "rain": "on",
            "temperature": "31",
            "stock_slot": "3",
            "stock_price": "127.32",
            "stock_change": "0.74",
        }
        cfg = {key + "_entity": "sensor." + key for key in values}
        snapshot = {"sensor." + key: snap(v) for key, v in values.items()}

        def fields() -> list[str]:
            return build_panel_url(cfg, snapshot, now, timers).split("/")[9:13]

        self.assertEqual(fields(), ["231208590951", "82", "n", "re"])
        snapshot["sensor.meeting"] = snap("on")
        snapshot["sensor.coffee_kind"] = snap("off")
        snapshot["sensor.cold"] = snap("on")
        self.assertEqual(fields(), ["s3761", "82", "c", "r"])
        for key in values:
            snapshot["sensor." + key] = snap("unavailable")
        self.assertEqual(fields(), ["-", "-", "n", ""])
        self.assertEqual(timers.to_dict(), before)

    def test_active_meeting_url_segments_count_signals_epoch_mood(self) -> None:
        now = datetime(2026, 12, 23, 18, 19, 30, tzinfo=UTC)
        start = datetime(2026, 12, 23, 18, 9, 30, tzinfo=UTC)
        timers = PanelTimers()
        timers.update_meeting(True, start)
        timers.note_coffee(now.timestamp() - 100)
        cfg = base_config(hot_threshold=20.0)
        snapshot = {
            "sensor.temp": snap("21.77"),
            "binary_sensor.meeting": snap("on"),
            "sensor.humidity": snap("42.61"),
            "sun.sun": snap("below_horizon"),
            "sensor.down": snap("34.3"),
            "sensor.up": snap("unknown"),
            "binary_sensor.rain": snap("rainy"),
            "binary_sensor.parcel": snap("on"),
            "binary_sensor.door": snap("off"),
            "binary_sensor.guard": snap("off"),
            "sensor.cold": snap("21.5"),
        }
        path = build_panel_url(cfg, snapshot, now, timers)
        self.assertTrue(path.startswith("/"))
        parts = path.lstrip("/").split("/")
        self.assertEqual(len(parts), 13)
        self.assertEqual(parts[0], "21.77")
        self.assertEqual(parts[1], "on")
        self.assertEqual(parts[2], "42.61")
        self.assertEqual(parts[3], "181923122026")
        self.assertEqual(parts[4], "below_horizon")
        self.assertEqual(parts[5], "34.3")
        self.assertEqual(parts[6], "unknown")
        self.assertEqual(parts[7], "disabled")
        self.assertEqual(parts[8], "s600")
        self.assertEqual(parts[9], "10")
        self.assertEqual(parts[10], "n")
        self.assertEqual(parts[11], "rpk")
        self.assertEqual(parts[12], str(int(now.timestamp())))

    def test_inactive_last_session_and_total(self) -> None:
        tz = timezone(timedelta(hours=1))
        start = datetime(2026, 12, 23, 8, 59, tzinfo=tz)
        end = datetime(2026, 12, 23, 9, 51, tzinfo=tz)
        now = datetime(2026, 12, 23, 12, 0, tzinfo=tz)
        timers = PanelTimers()
        timers.update_meeting(True, start)
        timers.update_meeting(False, end)
        snapshot = {
            "binary_sensor.meeting": snap("off"),
            "sensor.temp": snap("21"),
            "sensor.humidity": snap("42"),
            "sun.sun": snap("above_horizon"),
            "sensor.down": snap("34"),
            "sensor.up": snap("3"),
        }
        path = build_panel_url(base_config(), snapshot, now, timers)
        parts = path.lstrip("/").split("/")
        self.assertEqual(parts[1], "off")
        self.assertEqual(parts[3], "120023122026")
        self.assertEqual(parts[4], "above_horizon")
        self.assertEqual(parts[8], "231208590951")
        self.assertEqual(len(parts[8]), 12)
        self.assertTrue(parts[8].isdigit())
        self.assertEqual(parts[9], "52")

    def test_widget_segment_appends_after_epoch_when_valid(self) -> None:
        now = datetime(2026, 12, 23, 14, 0, 30, tzinfo=UTC)
        timers = PanelTimers()
        snapshot = {
            "binary_sensor.meeting": snap("off"),
            "sensor.temp": snap("21.8"),
            "sensor.humidity": snap("42.6"),
            "sun.sun": snap("above_horizon"),
            "sensor.down": snap("34.3"),
            "sensor.up": snap("7.8"),
        }
        segment = (
            "0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,"
            "5=sensor:21.8:C:thermo::0,6=sensor:42.6:pct:drop::0,"
            "7=sensor:34.3:mbit:down::0,8=sensor:7.8:mbit:up::0"
        )
        path = build_panel_url(base_config(), snapshot, now, timers, widget_segment=segment)
        parts = path.lstrip("/").split("/")
        self.assertEqual(len(parts), 14)
        self.assertEqual(parts[-1], segment)
        custom = build_panel_url(
            {**base_config(), "bonus_seconds": 125}, snapshot, now, timers, widget_segment=segment
        )
        self.assertTrue(custom.endswith(f"/b125/{segment}"))
        legacy_path = build_panel_url(base_config(), snapshot, now, timers)
        self.assertEqual(len(legacy_path.lstrip("/").split("/")), 13)
        for bad in ("bad/segment", "bad segment", "é", "x" * 513):
            ignored = build_panel_url(base_config(), snapshot, now, timers, widget_segment=bad)
            self.assertEqual(len(ignored.lstrip("/").split("/")), 13)

    def test_inactive_without_last_session_sends_dash(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        timers = PanelTimers()
        snapshot = {"binary_sensor.meeting": snap("off")}
        path = build_panel_url(base_config(), snapshot, now, timers)
        parts = path.lstrip("/").split("/")
        self.assertEqual(parts[8], "-")
        self.assertEqual(parts[9], "0")
        self.assertEqual(parts[10], "n")

        self.assertEqual(parts[11], "")
        self.assertEqual(parts[12], str(int(now.timestamp())))

    def test_last_session_expires_after_eight_days(self) -> None:
        start = datetime(2026, 12, 1, 8, 0, tzinfo=UTC)
        end = datetime(2026, 12, 1, 9, 0, tzinfo=UTC)
        timers = PanelTimers()
        timers.update_meeting(True, start)
        timers.update_meeting(False, end)
        within = datetime(2026, 12, 9, 8, 0, tzinfo=UTC)
        outside = within + timedelta(seconds=1)
        session_in, _ = timers.meeting_fields(within)
        session_out, _ = timers.meeting_fields(outside)
        self.assertEqual(session_in, "011208000900")
        self.assertEqual(session_out, "-")


class MoodTests(unittest.TestCase):
    def test_door_delay_and_priority(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(cold_threshold=50.0)
        snapshot = {
            "binary_sensor.door": snap("on", last_changed=now - timedelta(minutes=9, seconds=59)),
            "binary_sensor.guard": snap("on"),
            "sensor.cold": snap("10"),
        }
        self.assertEqual(build_mood(cfg, snapshot, now), "g")
        snapshot["binary_sensor.door"] = snap("on", last_changed=now - timedelta(minutes=10))
        self.assertEqual(build_mood(cfg, snapshot, now), "d")
        snapshot["binary_sensor.door"] = snap("off", last_changed=now - timedelta(minutes=60))
        self.assertEqual(build_mood(cfg, snapshot, now), "g")
        snapshot["binary_sensor.guard"] = snap("off")
        self.assertEqual(build_mood(cfg, snapshot, now), "c")
        snapshot["sensor.cold"] = snap("50")
        self.assertEqual(build_mood(cfg, snapshot, now), "n")

    def test_day_helpers_and_truthy(self) -> None:
        state: str | None
        for state in ("above_horizon", "on", "DAY", "true"):
            self.assertEqual(format_day(state), "above_horizon")
        for state in ("below_horizon", "off", "unknown", None):
            self.assertEqual(format_day(state), "below_horizon")
        for state in ("on", "TRUE", "yes", "1", "home", "open", "occupied", "active", "detected"):
            self.assertTrue(truthy(state), state)
        for state in ("off", "0", "closed", "", None, "unavailable"):
            self.assertFalse(truthy(state), state)
        for state in ("rainy", "pouring", "lightning-rainy", "snowy-rainy", "hail"):
            self.assertTrue(is_rain(state), state)
        self.assertFalse(is_rain("cloudy"))

    def test_room_negotiation_and_weather(self) -> None:
        now = datetime(2026, 12, 23, 12, tzinfo=UTC)
        config = base_config(
            rain_entity="binary_sensor.rain",
            internet_entity="binary_sensor.net",
            holiday_entity="sensor.holiday",
        )
        snapshot = {"binary_sensor.rain": snap("on"), "binary_sensor.net": snap("off")}

        def signals(enabled: bool = True, effects: bool = False) -> str:
            return build_panel_url(
                config,
                snapshot,
                now,
                PanelTimers(),
                rooms=enabled,
                weather_effects=effects,
                seasonal_hats=True,
                internet_status=True,
            ).split("/")[12]

        legacy = signals()
        self.assertTrue(legacy.startswith("!Z"))
        config["room_theme"] = "berlin"
        self.assertEqual(signals(False), legacy)
        self.assertEqual(signals(), "@1R" + legacy)
        config["room_weather_entity"] = "weather.local"
        for state, code, outfit in (
            ("sunny", "S", ""),
            ("clear-night", "S", ""),
            ("cloudy", "C", "o"),
            ("partlycloudy", "P", "o"),
            ("rainy", "R", "r"),
            ("pouring", "R", "r"),
            ("hail", "R", "r"),
            ("snowy", "N", "s"),
            ("snowy-rainy", "N", "r"),
            ("fog", "F", "o"),
            ("lightning", "L", ""),
            ("lightning-rainy", "L", "r"),
            ("windy", "W", "o"),
            ("windy-variant", "W", "o"),
            ("exceptional", "T", ""),
            ("unknown", "T", ""),
            ("unavailable", "T", ""),
        ):
            snapshot["weather.local"] = snap(state)
            self.assertEqual(signals(), f"@1{code}!Z{outfit}", state)
            effect = {
                "hail": "H",
                "snowy-rainy": "M",
                "lightning": "B",
                "pouring": "D",
                "windy-variant": "V",
                "exceptional": "E",
            }.get(state, code)
            self.assertEqual(signals(effects=True), f"@1{effect}!Z{outfit}", state)
            config["room_theme"] = "mountains"
            self.assertEqual(signals(effects=True), f"@M1{effect}!Z{outfit}", state)
            config["room_theme"] = "berlin"
        config["weather_warning_entity"] = "sensor.warning"
        snapshot["weather.local"] = snap("snowy-rainy")
        for value, suffix in (
            ("0", ""),
            ("1", "~1"),
            ("2", "~2"),
            ("3", "~3"),
            ("4", "~3"),
            ("9", ""),
            ("unknown", ""),
        ):
            snapshot["sensor.warning"] = snap(value)
            self.assertEqual(signals(effects=True), f"@1M{suffix}" + legacy)
            self.assertEqual(signals(), "@1N" + legacy)
        config["room_theme"] = "mountains"
        self.assertEqual(signals(False), legacy)
        self.assertEqual(signals(), "@M1N" + legacy)
        config["room_theme"] = "unknown"
        self.assertEqual(signals(), legacy)
        config["room_weather_entity"] = "sensor.local"
        self.assertIn("room_weather_entity", validate_entities_settings(config))

    def test_room_phases_follow_local_sun(self) -> None:
        cfg = base_config(room_theme="berlin")
        for hour, elevation, phase in (
            (5, None, 4),
            (6, None, 0),
            (11, None, 1),
            (14, None, 2),
            (18, None, 3),
            (22, None, 4),
            (5, -5, 0),
            (6, -7, 4),
            (15, 8, 2),
            (15, 5, 3),
            (17, -8, 4),
            (22, -4, 3),
        ):
            now = datetime(2026, 6, 23, hour, tzinfo=timezone(timedelta(hours=2)))
            snapshot = {"sun.sun": snap("above_horizon", {"elevation": elevation})}
            path = build_panel_url(cfg, snapshot, now, PanelTimers(), rooms=True)
            self.assertTrue(path.split("/")[12].startswith(f"@{phase}T"), path)

    def test_internet_outage_requires_known_state_and_panel_support(self) -> None:
        now = datetime(2026, 12, 24, 12, tzinfo=UTC)
        cfg = base_config(internet_entity="binary_sensor.net", holiday_entity="sensor.holiday")
        for value in ("off", "on", "unavailable", "unknown", "offline", "disconnected"):
            snapshot = {"binary_sensor.net": snap(value)}
            for supported in (True, False):
                path = build_panel_url(
                    cfg, snapshot, now, PanelTimers(), seasonal_hats=True, internet_status=supported
                )
                down = supported and value in {"off", "offline", "disconnected"}
                self.assertEqual(path.split("/")[12], "!Z" if down else "Z")

    def test_seasonal_hats_require_enabled_holidays_and_panel_support(self) -> None:
        now = datetime(2026, 12, 24, 12, 0, tzinfo=UTC)
        for entity, supported, expected in (
            ("", True, "r"),
            ("sensor.days", False, "r"),
            ("sensor.days", True, "Zr"),
        ):
            cfg = base_config(holiday_entity=entity, rain_entity="weather.office")
            path = build_panel_url(
                cfg, {"weather.office": snap("rainy")}, now, PanelTimers(), seasonal_hats=supported
            )
            self.assertEqual(path.split("/")[12], expected)

    def test_holiday_sensor_and_active_calendar(self) -> None:
        now = datetime(2026, 12, 24, 12, tzinfo=UTC)
        for name, code in (
            ("Weihnachten", "A"),
            ("Naw-Rúz", "B"),
            ("Eid al-Fiṭr", "C"),
            ("Hanukkah", "D"),
            ("Vesak", "E"),
            ("Tết", "F"),
            ("Bandi Chhor Divas", "G"),
            ("Vaisakhi", "H"),
            ("Paryushana", "I"),
            ("Holi", "J"),
            ("Birth of Bahá’u’lláh", "K"),
            ("Yule", "D"),
            ("Evergreen", "L"),
            ("off", ""),
            ("unknown", ""),
            ("Christmas planning", ""),
        ):
            for entity, state, expected in (
                ("calendar.days", snap("on", {"message": name}), code),
                ("calendar.days", snap("off", {"message": name}), ""),
                ("sensor.days", snap(name), code),
            ):
                cfg = base_config(holiday_entity=entity, rain_entity="weather.office")
                self.assertEqual(
                    build_signals(
                        cfg, {entity: state, "weather.office": snap("snowy")}, now, PanelTimers()
                    ),
                    expected + "s",
                    name,
                )

    def test_weather_signals_are_optional_and_mutually_exclusive(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(rain_entity="weather.office")
        for state, expected in {
            "snowy": "s",
            "cloudy": "o",
            "sunny": "",
            "warm": "",
            "cold": "f",
            "rainy": "r",
            "snowy-rainy": "r",
            "on": "r",
            "off": "",
            "clear-night": "",
            "unknown": "",
            "unavailable": "",
        }.items():
            snapshot = {"weather.office": snap(state)}
            self.assertEqual(build_signals(cfg, snapshot, now, PanelTimers()), expected, state)

    def test_signals_rain_parcel_coffee_hot(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        timers = PanelTimers()
        snapshot = {
            "binary_sensor.rain": snap("pouring"),
            "binary_sensor.parcel": snap("on"),
            "sensor.temp": snap("26"),
        }
        cfg = normalize_config(base_config())
        for kind, expected in (
            ("coffee", "rpk"),
            ("espresso", "rpe"),
            ("latte_macchiato", "rpl"),
        ):
            timers.note_coffee(now.timestamp(), kind)
            self.assertEqual(build_signals(cfg, snapshot, now, timers), expected)
            self.assertEqual(
                [rule(cfg, snapshot, now, timers) for rule in SIGNAL_RULES], list(expected)
            )
        timers.note_coffee(now.timestamp() - 20 * 60)
        self.assertEqual(build_signals(base_config(), snapshot, now, timers), "rp")

    def test_stock_mood_weighted_and_stable(self) -> None:
        tz = timezone(timedelta(hours=1))
        now = datetime(2026, 12, 23, 12, 5, tzinfo=tz)
        cfg = base_config(
            stock_0_entity="sensor.stock0",
            stock_1_entity="sensor.stock1",
            stock_2_entity="sensor.stock2",
            stock_3_entity="",
        )
        attrs0 = {
            "change_pct": 2.4,
            "traded_today": True,
            "currency": "EUR",
        }
        attrs2 = {
            "change_pct": "5.0",
            "traded_today": "yes",
            "currency": "EUR",
        }
        snapshot = {
            "sensor.stock0": snap("123.45", attrs0, last_updated=now - timedelta(hours=1)),
            "sensor.stock1": snap(
                "50",
                {
                    "change_pct": 1.0,
                    "traded_today": True,
                    "currency": "USD",
                },
                last_updated=now,
            ),
            "sensor.stock2": snap("50.0", attrs2, last_updated=now - timedelta(hours=2)),
        }
        gains = stock_gains(cfg, snapshot, now)
        self.assertEqual(gains, [("q0-12345-24", 0), ("q2-5000-50", 2)])

        snapshot["sensor.stock2"]["attributes"]["change_pct"] = -5
        choices = [
            stock_mood(cfg, snapshot, now.replace(hour=i // 4, minute=i % 4 * 15))
            for i in range(96)
        ]
        self.assertEqual(set(choices), {"q0-12345-24", "l2-5000-50"})
        self.assertGreater(choices.count("l2-5000-50"), choices.count("q0-12345-24"))
        self.assertEqual(
            stock_mood(cfg, snapshot, now), stock_mood(cfg, snapshot, now.replace(minute=14))
        )
        self.assertEqual(build_mood(cfg, snapshot, now), stock_mood(cfg, snapshot, now))

    def test_long_quote_name_keeps_symbol_and_legacy_path(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        name = "International Semiconductor Manufacturing Company Limited"
        attrs = {
            "change_pct": 2.4,
            "traded_today": True,
            "currency": "EUR",
            "symbol": "ABC.DE",
            "friendly_name": name,
        }
        snapshot = {"sensor.stock0": snap("100", attrs, last_updated=now)}
        cfg = base_config(push_interval=5)
        legacy = build_panel_url(cfg, snapshot, now, PanelTimers())
        self.assertEqual(legacy.split("/")[11], "q0-10000-24")
        pages = []
        for tick in range(10):
            path = build_panel_url(
                cfg, snapshot, now + timedelta(seconds=tick * 5), PanelTimers(), quote_labels=True
            )
            quote, title, symbol = path.split("/")[11].split("~")
            self.assertEqual((quote, symbol), ("q0-10000-24", "ABC.DE"))
            self.assertLessEqual(len(title) + len(symbol), 18)
            self.assertIn("!", title)
            self.assertEqual(len(title), 12)
            pages.append(title.strip("_!"))
        cycle = pages[: pages.index(pages[0], 1)]
        first = next(i for i, part in enumerate(cycle) if part.startswith("INTERN"))
        self.assertEqual(
            "".join(cycle[first:] + cycle[:first]).replace("_", ""), name.upper().replace(" ", "")
        )

    def test_manual_quote_needs_two_fresh_values_and_uses_ha_identity(self) -> None:
        now = datetime(2026, 12, 23, 12, tzinfo=UTC)
        yesterday = now - timedelta(days=1)
        cfg = normalize_config(
            base_config(
                stock_slot_entity="sensor.slot",
                stock_price_entity="sensor.price",
                stock_change_entity="sensor.change",
                stock_1_entity="sensor.other",
            )
        )
        snapshot = {
            "sensor.slot": snap("1", last_updated=yesterday),
            "sensor.price": snap(
                "25", {"symbol": "XYZ", "friendly_name": "Other Co"}, last_updated=now
            ),
            "sensor.change": snap("1.51", last_updated=now),
            "sensor.other": snap("45", {"symbol": "BAD"}, last_updated=now),
        }

        def quote() -> str:
            return build_panel_url(
                cfg,
                snapshot,
                now,
                PanelTimers(),
                quote_labels=True,
                quote_precision=True,
                normalized=True,
            ).split("/")[11]

        self.assertEqual(quote(), "Q1-2500-151~OTHER_CO~XYZ")
        snapshot["sensor.change"] = snap("-1.51", last_updated=now)
        self.assertEqual(quote(), "L1-2500-151~OTHER_CO~XYZ")
        snapshot["sensor.price"] = snap("25", {"friendly_name": "Alpha AG"}, last_updated=now)
        self.assertEqual(quote(), "L1-2500-151~ALPHA_AG")
        for key in ("sensor.price", "sensor.change"):
            original = snapshot[key]
            for stale in (
                snap("25"),
                snap("25", last_updated=yesterday),
                snap("25", {"traded_today": False}, last_updated=now),
            ):
                snapshot[key] = stale
                self.assertEqual(quote(), "n")
            snapshot[key] = original

    def test_signed_stock_thresholds(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(
            stock_slot_entity="sensor.slot",
            stock_price_entity="sensor.price",
            stock_change_entity="sensor.change",
        )
        for change, expected in [
            (1.49, "n"),
            (1.5, "n"),
            (1.51, "q1-2500-15"),
            (-1.49, "n"),
            (-1.5, "l1-2500-15"),
            (-2, "l1-2500-20"),
            (0, "n"),
        ]:
            snapshot = {
                "sensor.slot": snap("1"),
                "sensor.price": snap("25", last_updated=now),
                "sensor.change": snap(str(change), last_updated=now),
            }
            self.assertEqual(stock_mood(cfg, snapshot, now), expected)
            self.assertEqual(
                stock_mood(
                    {**cfg, "stock_gain_threshold": 2, "stock_loss_threshold": 3}, snapshot, now
                ),
                "n",
            )

    def test_stock_filters(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(stock_0_entity="sensor.stock0")
        good_attrs = {"change_pct": 2.4, "traded_today": True, "currency": "EUR"}
        cases = [
            snap("0", good_attrs, last_updated=now),
            snap("10000", good_attrs, last_updated=now),
            snap("abc", good_attrs, last_updated=now),
            snap("10", {**good_attrs, "change_pct": 0}, last_updated=now),
            snap("10", {**good_attrs, "change_pct": -1}, last_updated=now),
            snap("10", {**good_attrs, "traded_today": False}, last_updated=now),
            snap("10", {**good_attrs, "currency": "USD"}, last_updated=now),
            snap("10", good_attrs, last_updated=now - timedelta(days=1)),
            snap("10", good_attrs, last_updated=None),
        ]
        for entry in cases:
            self.assertEqual(stock_mood(cfg, {"sensor.stock0": entry}, now), "n")
        snapshot = {"sensor.stock0": snap("10", good_attrs, last_updated=now)}
        self.assertEqual(stock_mood(cfg, snapshot, now), "q0-1000-24")

    def test_stock_priority_after_cold_and_before_normal(self) -> None:
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        cfg = base_config(cold_threshold=25.0)
        attrs = {"change_pct": 2.4, "traded_today": True, "currency": "EUR"}
        snapshot = {
            "sensor.stock0": snap("10", attrs, last_updated=now),
            "sensor.cold": snap("20"),
        }
        self.assertEqual(build_mood(cfg, snapshot, now), "c")
        snapshot["sensor.cold"] = snap("25")
        self.assertEqual(build_mood(cfg, snapshot, now), "q0-1000-24")


class FormattingTests(unittest.TestCase):
    def test_floats_and_unknown(self) -> None:
        self.assertEqual(parse_float("21.5"), 21.5)
        self.assertEqual(parse_float(42), 42.0)
        for bad in (
            None,
            "",
            "unknown",
            "unavailable",
            "nan",
            "inf",
            True,
            "1/2",
            "2 1",
            float("nan"),
        ):
            self.assertIsNone(parse_float(bad), bad)
        self.assertEqual(format_temp("21.77"), "21.77")
        self.assertEqual(format_temp(21), "21.0")
        self.assertEqual(format_temp("99.9"), "99.9")
        self.assertEqual(format_temp("100"), "unknown")
        self.assertEqual(format_temp("-0.1"), "unknown")
        self.assertEqual(format_temp("unknown"), "unknown")
        self.assertEqual(format_humidity("42.61"), "42.61")
        self.assertEqual(format_humidity("100"), "100.0")
        self.assertEqual(format_humidity("100.1"), "unknown")
        self.assertEqual(format_speed("34.34"), "34.34")
        self.assertEqual(format_speed("9999.9"), "9999.9")
        self.assertEqual(format_speed("10000"), "unknown")
        self.assertEqual(format_speed(None), "unknown")
        self.assertEqual(format_measure("1e3", 2000), "1000.0")
        text = format_measure("12.345", 100)
        self.assertNotIn(" ", text)
        self.assertNotIn("/", text)
        self.assertIn(".", text)

    def test_config_normalize_and_validation(self) -> None:
        cfg = normalize_config(
            {"host": " 10.0.0.5 ", "port": "8081"}, {"push_interval": 10, "cold_threshold": "18.5"}
        )
        self.assertEqual(cfg["host"], "10.0.0.5")
        self.assertEqual(cfg["port"], 8081)
        self.assertEqual(cfg["push_interval"], 10)
        self.assertEqual(cfg["cold_threshold"], 18.5)
        self.assertEqual(cfg["sun_entity"], "sun.sun")
        self.assertEqual(cfg["coffee_trigger_state"], "on")
        self.assertEqual(cfg["stock_3_entity"], "")
        self.assertEqual(validate_panel_settings("10.0.0.5", 8080, "k", 5), {})
        self.assertIn("host", validate_panel_settings("http://10.0.0.5", 8080, "k", 5))
        self.assertIn("host", validate_panel_settings("10.0.0.5/path", 8080, "k", 5))
        self.assertIn("host", validate_panel_settings("10.0.0 5", 8080, "k", 5))
        self.assertIn("host", validate_panel_settings("", 8080, "k", 5))
        self.assertIn("port", validate_panel_settings("10.0.0.5", 0, "k", 5))
        self.assertIn("push_interval", validate_panel_settings("10.0.0.5", 8080, "k", 1))
        self.assertIn("api_key", validate_panel_settings("10.0.0.5", 8080, " ", 5))
        self.assertIn("host", validate_panel_settings("", 8080, "k", 5))
        self.assertEqual(DEFAULTS["host"], "")

    def test_entity_validation_migration_and_triggers(self) -> None:
        cfg = base_config(coffee_trigger_state="on, finished")
        self.assertEqual(validate_entities_settings(cfg), {})
        self.assertEqual(trigger_states("on, finished"), ("on", "finished"))
        self.assertEqual(trigger_states(" , "), ("on",))
        self.assertTrue(validate_entity_id("sensor.room_temperature"))
        self.assertFalse(validate_entity_id("sensor.Bad"))
        self.assertFalse(validate_entity_id("not-an-entity"))
        bad = base_config(meeting_entity="bad entity")
        self.assertIn("meeting_entity", validate_entities_settings(bad))

        data = {"host": "10.0.0.5", "port": 8080, "api_key": "k", "push_interval": 9}
        new_data, new_options = migrate_entry(1, data, {})
        self.assertEqual(new_data, {"host": "10.0.0.5", "port": 8080, "api_key": "k"})
        self.assertEqual(new_options, {"push_interval": 9})
        again_data, again_options = migrate_entry(2, new_data, new_options)
        self.assertEqual((again_data, again_options), (new_data, new_options))
        _, preserved = migrate_entry(1, dict(data), {"push_interval": 12})
        self.assertEqual(preserved["push_interval"], 12)

    def test_cold_falls_back_to_room_temperature(self) -> None:
        now = datetime(2026, 5, 1, 12, 0, tzinfo=UTC)
        cfg = base_config(cold_temperature_entity="", temperature_entity="sensor.room")
        self.assertEqual(build_mood(cfg, {"sensor.room": snap("15")}, now), "c")
        self.assertEqual(build_mood(cfg, {"sensor.room": snap("22")}, now), "n")

    def test_extensible_role_and_rule_tables(self) -> None:
        self.assertEqual(len(ENTITY_FIELDS), len(ENTITY_ROLES))
        self.assertEqual(
            set(ROLES_BY_SECTION["stocks"]),
            {role for role in ENTITY_ROLES if role.section == "stocks"},
        )
        self.assertGreaterEqual(len(MOOD_RULES), 4)


class TimerTests(unittest.TestCase):
    def test_coffee_window_twenty_minute_boundary(self) -> None:
        timers = PanelTimers()
        self.assertFalse(timers.coffee_active(1000, 20))
        timers.note_coffee(1000)
        self.assertTrue(timers.coffee_active(1000, 20))
        self.assertTrue(timers.coffee_active(1000 + 1199, 20))
        self.assertFalse(timers.coffee_active(1000 + 1200, 20))
        self.assertFalse(timers.coffee_active(999, 20))
        self.assertFalse(timers.coffee_active(1000, 0))

    def test_meeting_accumulation_today_and_rollover(self) -> None:
        day1 = datetime(2026, 12, 23, tzinfo=UTC)
        timers = PanelTimers()
        timers.update_meeting(True, day1.replace(hour=9))
        timers.update_meeting(False, day1.replace(hour=9, minute=45))
        self.assertEqual(timers.meeting_fields(day1.replace(hour=10)), ("231209000945", 45))
        assert timers.last_session is not None
        self.assertEqual(timers.last_session["start"], day1.replace(hour=9).timestamp())
        self.assertEqual(timers.last_session["end"], day1.replace(hour=9, minute=45).timestamp())

        timers.update_meeting(True, day1.replace(hour=10))
        session, total = timers.meeting_fields(day1.replace(hour=10, minute=30))
        self.assertEqual(session, "s1800")
        self.assertEqual(total, 75)
        timers.update_meeting(False, day1.replace(hour=10, minute=45))
        self.assertEqual(timers.meeting_fields(day1.replace(hour=11)), ("231210001045", 90))

        next_day = datetime(2026, 12, 24, 8, 0, tzinfo=UTC)
        session, total = timers.meeting_fields(next_day)
        self.assertEqual(total, 0)
        self.assertEqual(session, "231210001045")
        self.assertEqual(timers.total_seconds, 0)

    def test_meeting_across_midnight(self) -> None:
        day1 = datetime(2026, 12, 23, 23, 50, tzinfo=UTC)
        day2 = datetime(2026, 12, 24, 0, 20, tzinfo=UTC)
        timers = PanelTimers()
        timers.update_meeting(True, day1)
        timers.update_meeting(False, day2)
        session, total = timers.meeting_fields(day2)
        self.assertEqual(session, "231223500020")
        self.assertEqual(total, 20)

    def test_meeting_rollover_while_active_counts_only_today(self) -> None:
        day1 = datetime(2026, 12, 23, 23, 50, tzinfo=UTC)
        day2 = datetime(2026, 12, 24, 0, 20, tzinfo=UTC)
        timers = PanelTimers()
        timers.update_meeting(True, day1)
        session, total = timers.meeting_fields(day2)
        self.assertEqual(session, "s1800")
        self.assertEqual(total, 20)

    def test_total_minutes_clamped(self) -> None:
        timers = PanelTimers(total_seconds=6000 * 60 + 30, day="2026-12-23")
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        self.assertEqual(timers.meeting_fields(now)[1], 5999)

    def test_persistence_roundtrip_and_bad_data(self) -> None:
        timers = PanelTimers()
        now = datetime(2026, 12, 23, 12, 0, tzinfo=UTC)
        timers.update_meeting(True, now - timedelta(minutes=5))
        timers.update_meeting(False, now)
        timers.note_coffee(now.timestamp())
        data = timers.to_dict()
        self.assertEqual(data["version"], 1)
        restored = PanelTimers.from_dict(json.loads(json.dumps(data)))
        self.assertEqual(restored.to_dict(), data)
        self.assertEqual(restored.last_session, timers.last_session)
        self.assertEqual(PanelTimers.from_dict(None).to_dict()["version"], 1)
        broken = PanelTimers.from_dict(
            {
                "version": 1,
                "meeting_start": "nope",
                "total_seconds": -5,
                "day": 3,
                "last_session": {"start": 2, "end": 1},
                "coffee_made_at": -1,
            }
        )
        self.assertIsNone(broken.meeting_start)
        self.assertEqual(broken.total_seconds, 0)
        self.assertIsNone(broken.day)
        self.assertIsNone(broken.last_session)
        self.assertEqual(broken.coffee_made_at, 0)
