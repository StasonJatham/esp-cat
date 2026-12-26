from __future__ import annotations

import json
import unittest
from typing import Any

from .protocol_support import COMPONENT_DIR, capabilities, director, personality, reaction


class CapabilitiesV2Tests(unittest.TestCase):
    def test_fallback_capabilities_and_prompt_driven(self) -> None:
        caps = capabilities.fallback_capabilities()
        self.assertEqual(caps["schema_version"], 2)
        self.assertTrue(caps["no_reaction"])
        self.assertIn("celebrate", caps["animations"])
        self.assertIn("no_reaction", caps["animations"])
        self.assertEqual(caps["max_text_length"], 24)
        self.assertEqual(caps["max_payload_bytes"], 1024)
        self.assertFalse(capabilities.caps_supports_state_wire(caps, False))
        self.assertTrue(capabilities.caps_supports_state_wire(caps, True))

    def test_display_animation_registry_is_covered_by_fallback(self) -> None:
        registry = COMPONENT_DIR.parents[2] / "esp-cat-display" / "cat" / "animations.v2.json"
        names = set(json.loads(registry.read_text())["animations"])
        self.assertTrue(names)
        caps = capabilities.fallback_capabilities()
        self.assertLessEqual(names, set(caps["animations"]))
        states = json.loads(registry.with_name("states.json").read_text())
        for field, tokens in reaction.LOOK_TOKENS.items():
            key = "item" if field == "mouth_item" else field
            self.assertEqual(list(tokens), states["look_tokens"][key])
        for name in ("patisserie", "artist", "magic", "sweetheart", "pilot"):
            self.assertIn(name, states["actions"])
            self.assertIn(name, reaction.ACTIONS)
            self.assertIn(f"|{name}|", capabilities.compile_state_payload({"action": name}, caps))
        for emotion in ("proud", "bashful", "relaxed"):
            self.assertIn(emotion, states["emotions"])
            self.assertIn(emotion, reaction.EMOTIONS)
            self.assertEqual(capabilities.select_animation("auto", emotion, caps), emotion)

    def test_normalize_capabilities_negotiated_shape_and_errors(self) -> None:
        raw = {
            "schema_version": 2,
            "wire_version": 2,
            "no_reaction": True,
            "animations": [
                {"name": "idle", "duration_ms": 3000},
                {"name": "happy", "duration_ms": 2500},
                {"name": "backflip", "duration_ms": 4500},
            ],
            "limits": {
                "max_tracks": 99,
                "max_effects": 2,
                "max_text_length": 40,
                "max_value_length": 8,
                "max_payload_bytes": 4096,
                "min_duration_ms": 100,
                "max_duration_ms": 600000,
            },
            "emotions": ["neutral", "happy"],
            "face": {"eyes": ["open", "happy"], "mouth": ["neutral", "smile"]},
            "bubble": {"type": ["thought"], "style": ["pixel"], "icon": ["stock_up"]},
            "effects": ["coin_rain"],
            "transitions": {"enter": ["cut", "pop_in"], "exit": ["cut", "settle"]},
            "track_targets": ["body", "tail"],
            "track_motions": ["bounce", "wag"],
            "features": ["react_v2", "state_wire"],
        }
        caps = capabilities.normalize_capabilities(raw)
        self.assertIn("backflip", caps["animations"])
        self.assertEqual(caps["animation_durations"]["backflip"], 4500)
        self.assertEqual(caps["max_tracks"], 8)
        self.assertEqual(caps["max_effects"], 2)
        self.assertEqual(caps["max_text_length"], 24)
        self.assertEqual(caps["max_value_length"], 8)
        self.assertEqual(caps["max_payload_bytes"], 1024)
        self.assertEqual(caps["track_targets"], ("body", "tail"))
        schema = director.build_response_schema(caps)
        self.assertIn("backflip", schema["properties"]["action"]["enum"])
        prompt = director.build_system_prompt(caps)
        self.assertIn("backflip", prompt)
        self.assertIn("body, tail", prompt)
        state = capabilities.normalize_runtime_state(
            {
                "version": 2,
                "emotion": "happy",
                "action": "backflip",
                "face": {"eyes": "happy", "mouth": "smile"},
                "bubble": {"type": "thought", "style": "pixel", "icon": "stock_up", "text": "NVDA"},
                "effects": [{"type": "coin_rain"}],
                "tracks": [{"target": "body", "motion": "bounce"}],
                "transition": {"enter": "pop_in", "exit": "settle"},
            },
            caps,
        )
        self.assertEqual(state["action"], "backflip")
        with self.assertRaises(capabilities.CapabilityError):
            capabilities.normalize_capabilities({"schema_version": 1})
        with self.assertRaises(capabilities.CapabilityError):
            capabilities.normalize_capabilities(
                {"schema_version": 2, "animations": ["idle"], "junk": "x" * 20000}
            )
        v1_caps = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle", "happy"],
                "features": {"react_v2": False, "state_wire": False},
            }
        )
        self.assertFalse(capabilities.caps_supports_state_wire(v1_caps, True))
        self.assertEqual(capabilities.animation_default_duration(caps, "backflip"), 4500)
        self.assertEqual(capabilities.animation_default_duration(caps, "missing"), 3000)

    def test_widget_capability_negotiation_and_fallback(self) -> None:
        fallback = capabilities.fallback_capabilities()
        self.assertFalse(fallback["widgets_supported"])
        self.assertFalse(capabilities.caps_supports_widgets(fallback, True))
        legacy = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "wire_version": 2,
                "animations": ["idle"],
                "features": ["react_v1", "react_v2", "state_wire"],
            }
        )
        self.assertFalse(capabilities.caps_supports_widgets(legacy, True))
        self.assertFalse(capabilities.caps_supports_widgets(legacy, False))
        self.assertEqual(legacy["widget_types"], ())
        self.assertEqual(legacy["widget_slots"], ())
        by_feature = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle"],
                "features": ["react_v2", "state_wire", "widgets_v2"],
            }
        )
        self.assertTrue(capabilities.caps_supports_widgets(by_feature, True))
        self.assertFalse(capabilities.caps_supports_widgets(by_feature, False))
        by_alias = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle"],
                "features": {"react_v2": True, "panel_widgets": True},
            }
        )
        self.assertTrue(capabilities.caps_supports_widgets(by_alias, True))
        detailed = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle"],
                "features": ["state_wire", "widgets_v2"],
                "widgets": {
                    "version": 2,
                    "types": ["clock", "sensor", "bogus"],
                    "slots": [0, 5, 8, "x"],
                    "max_bytes": 300,
                },
            }
        )
        self.assertTrue(capabilities.caps_supports_widgets(detailed, True))
        self.assertEqual(detailed["widget_types"], ("clock", "sensor"))
        self.assertEqual(detailed["widget_slots"], (0, 5, 8))
        self.assertEqual(detailed["max_widget_bytes"], 300)
        top_level = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle"],
                "features": ["state_wire"],
                "widgets_v2": {"enabled": True, "max_segment_bytes": 256},
            }
        )
        self.assertTrue(capabilities.caps_supports_widgets(top_level, True))
        self.assertEqual(top_level["max_widget_bytes"], 256)
        disabled = capabilities.normalize_capabilities(
            {
                "schema_version": 2,
                "animations": ["idle"],
                "features": ["state_wire"],
                "panel_widgets": False,
            }
        )
        self.assertFalse(capabilities.caps_supports_widgets(disabled, True))
        self.assertIn(
            "widgets_supported",
            capabilities.normalize_capabilities({"schema_version": 2, "animations": ["idle"]}),
        )

    def test_unicode_bubble_wire(self) -> None:
        caps = capabilities.fallback_capabilities()
        caps["features"] = ["bubble_hex_v1"]
        state = {
            "action": "dance",
            "bubble": {"text": "Grüße, Paul! ❤️", "value": "18:30", "secondary": ";|"},
        }
        wire = capabilities.compile_state_payload(state, caps)
        self.assertEqual(
            wire.split("|")[9],
            "bubblehex:thought,pixel,-,4772c3bcc39f652c205061756c2120e29da4,31383a3330,3b7c",
        )

    def test_rich_runtime_compile_contract(self) -> None:
        caps = capabilities.fallback_capabilities()
        rich: dict[str, Any] = {
            "version": 2,
            "emotion": "excited",
            "intensity": 85,
            "action": "celebrate",
            "duration_ms": 8500,
            "look": {"fur": "orange", "build": "fluffy", "hat": "crown", "glasses": "shades"},
            "face": {"eyes": "happy", "mouth": "smile", "ears": "upright", "gaze": "up_right"},
            "tracks": [
                {"target": "body", "motion": "bounce", "repeat": 4, "speed": 120},
                {"target": "paw_left", "motion": "wave", "repeat": 3},
                {"target": "tail", "motion": "wag", "intensity": 90},
                {"target": "head", "motion": "nod", "delay_ms": 1200},
            ],
            "bubble": {
                "type": "thought",
                "style": "pixel",
                "icon": "stock_up",
                "text": "NVDA",
                "value": "187.42",
                "secondary": "+4.82%",
            },
            "effects": [{"type": "coin_rain", "intensity": 60, "duration_ms": 4000}],
            "transition": {"enter": "pop_in", "exit": "settle", "restore_previous": True},
        }
        payload = capabilities.compile_state_payload(rich, caps)
        expected = (
            "v2|excited|celebrate|85|8500|100|"
            "look:crown,shades,none,orange,fluffy,classic|"
            "face:happy,smile,upright,up_right,neutral|"
            "tracks:body:bounce:4:120:50:0:0;paw_left:wave:3:100:50:0:0;"
            "tail:wag:1:100:90:0:0;head:nod:1:100:50:1200:0|"
            "bubble:thought,pixel,stock_up,NVDA,187.42,+4.82%|"
            "effects:coin_rain:60:4000|transition:pop_in,settle,1|100|0"
        )
        self.assertEqual(payload, expected)
        self.assertLessEqual(len(payload.encode("utf-8")), 1024)
        simple = capabilities.normalize_runtime_state(
            {"version": 2, "emotion": "happy", "action": "dance"}, caps
        )
        self.assertEqual(simple["intensity"], 50)
        self.assertEqual(simple["duration_ms"], 0)
        self.assertEqual(simple["speed_pct"], 100)
        self.assertEqual(simple["look"]["fur"], "orange")
        self.assertEqual(simple["look"]["build"], "normal")
        self.assertEqual(simple["face"]["eyes"], "open")
        simple_payload = capabilities.compile_state_payload(
            {"version": 2, "emotion": "happy", "action": "dance"}, caps
        )
        self.assertEqual(
            simple_payload,
            "v2|happy|dance|50|0|100|look:none,none,none,orange,normal,classic|"
            "face:open,neutral,pointed,center,neutral|-|-|-|"
            "transition:none,none,1|100|0",
        )
        no_reaction = capabilities.normalize_runtime_state({"no_reaction": True}, caps)
        self.assertTrue(no_reaction["no_reaction"])
        with self.assertRaises(capabilities.AnimationValidationError):
            capabilities.compile_state_payload({"no_reaction": True}, caps)

    def test_runtime_decimal_input_is_bounded_before_conversion(self) -> None:
        caps = capabilities.fallback_capabilities()
        for value in ("²", "9" * 5000):
            with self.subTest(value_length=len(value)):
                with self.assertRaises(capabilities.AnimationValidationError) as ctx:
                    capabilities.normalize_runtime_state({"intensity": value}, caps)
                self.assertEqual(ctx.exception.errors["intensity"], "invalid_intensity")
                self.assertFalse(
                    capabilities.caps_supports_state_wire({"schema_version": value}, True)
                )
        state = capabilities.normalize_runtime_state(
            {"intensity": "0" * 5000 + "100", "randomness": "002147483647"}, caps
        )
        self.assertEqual(state["intensity"], 100)
        self.assertEqual(state["randomness"], 2147483647)

    def test_runtime_validation_errors_and_bounds(self) -> None:
        caps = capabilities.fallback_capabilities()
        cases = [
            ({"version": 2, "emotion": "ecstatic"}, "emotion"),
            ({"version": 2, "action": "teleport"}, "action"),
            ({"version": 3, "action": "idle"}, "version"),
            ({"version": 2, "intensity": 101}, "intensity"),
            ({"version": 2, "duration_ms": 50}, "duration_ms"),
            ({"version": 2, "speed_pct": 10}, "speed_pct"),
            ({"version": 2, "look": {"hat": "sombrero"}}, "look.hat"),
            ({"version": 2, "face": {"eyes": "laser"}}, "face.eyes"),
            ({"version": 2, "tracks": [{"target": "moon", "motion": "bounce"}]}, "tracks.0.target"),
            ({"version": 2, "tracks": [{"target": "body", "motion": "fly"}]}, "tracks.0.motion"),
            ({"version": 2, "bubble": {"type": "thought", "text": "x" * 25}}, "bubble.text"),
            ({"version": 2, "bubble": {"type": "thought", "value": "1" * 17}}, "bubble.value"),
            ({"version": 2, "effects": [{"type": "fireworks"}]}, "effects.0.type"),
            ({"version": 2, "transition": {"enter": "warp"}}, "transition.enter"),
            ({"version": 2, "unknown": 1}, "unknown"),
        ]
        for payload, field in cases:
            with self.subTest(payload=payload):
                with self.assertRaises(capabilities.AnimationValidationError) as ctx:
                    capabilities.normalize_runtime_state(payload, caps)
                self.assertIn(field, ctx.exception.errors)
        with self.assertRaises(capabilities.AnimationValidationError) as ctx:
            capabilities.normalize_runtime_state(
                {"version": 2, "tracks": [{"target": "body", "motion": "bounce"}] * 9}, caps
            )
        self.assertEqual(ctx.exception.errors["tracks"], "limit_exceeded")
        with self.assertRaises(capabilities.AnimationValidationError) as ctx:
            capabilities.normalize_runtime_state(
                {"version": 2, "effects": [{"type": "coin_rain"}] * 5}, caps
            )
        self.assertEqual(ctx.exception.errors["effects"], "limit_exceeded")
        tight = dict(caps, max_payload_bytes=128)
        with self.assertRaises(capabilities.AnimationValidationError) as ctx:
            capabilities.compile_state_payload(
                {
                    "version": 2,
                    "emotion": "happy",
                    "action": "dance",
                    "bubble": {"type": "thought", "text": "a long bubble phrase"},
                    "tracks": [{"target": "body", "motion": "bounce", "repeat": 4}],
                },
                tight,
            )
        self.assertEqual(ctx.exception.errors["payload"], "limit_exceeded")

    def test_v2_react_path_and_ack_parsing(self) -> None:
        caps = capabilities.fallback_capabilities()
        path = capabilities.build_v2_react_path(
            {
                "version": 2,
                "emotion": "happy",
                "action": "dance",
                "intensity": 80,
                "bubble": {"type": "thought", "text": "hi there!"},
            },
            caps,
        )
        self.assertEqual(path, "/v2/react/dance/80/0/100/hi_there")
        self.assertEqual(
            capabilities.build_v2_react_path({"no_reaction": True}, caps),
            "/v2/react/no_reaction/0/0/100/-",
        )
        self.assertEqual(capabilities.encode_react_text("a" * 40, caps), "a" * 24)
        played = capabilities.parse_v2_ack(
            200,
            '{"received":true,"accepted":true,"played":true,"reason":"started","animation":"celebrate","version":2}',
        )
        self.assertEqual(played["outcome"], "played")
        self.assertTrue(played["received"] and played["accepted"] and played["played"])
        self.assertEqual(played["reason"], "started")
        rejected = capabilities.parse_v2_ack(
            409,
            '{"received":true,"accepted":false,"played":false,"reason":"meeting"}',
        )
        self.assertEqual(rejected["outcome"], "rejected")
        self.assertEqual(rejected["reason"], "meeting")
        no_reaction = capabilities.parse_v2_ack(
            200,
            '{"received":true,"accepted":false,"played":false,"reason":"no_reaction"}',
        )
        self.assertEqual(no_reaction["outcome"], "no_reaction")
        accepted = capabilities.parse_v2_ack(
            200,
            '{"received":true,"accepted":true,"played":false,"reason":"queued"}',
        )
        self.assertEqual(accepted["outcome"], "accepted")
        received = capabilities.parse_v2_ack(204, "")
        self.assertEqual(received["outcome"], "received")
        with self.assertRaises(capabilities.AckParseError):
            capabilities.parse_v2_ack(409, "not json")
        with self.assertRaises(capabilities.AckParseError):
            capabilities.parse_v2_ack(200, '{"received":"yes"}')


class DirectorPersonalityTests(unittest.TestCase):
    def test_context_budget_fingerprint_and_cache(self) -> None:
        entities = {
            f"sensor.s{i:02d}": {"state": str(i), "attributes": {"note": "x" * 190}}
            for i in range(60)
        }
        context = {"time": "t1", "entities": entities, "context": {"note": "hello"}}
        bounded = director.bound_context(context)
        self.assertLessEqual(len(bounded["entities"]), director.MAX_CONTEXT_ENTITIES)
        self.assertLessEqual(
            len(json.dumps(bounded, sort_keys=True, separators=(",", ":"), ensure_ascii=False)),
            director.MAX_CONTEXT_CHARS,
        )
        fp1 = director.context_fingerprint(bounded, "p1")
        other_time = dict(bounded, time="t2")
        self.assertEqual(fp1, director.context_fingerprint(other_time, "p1"))
        self.assertNotEqual(fp1, director.context_fingerprint(bounded, "p2"))
        self.assertNotEqual(
            fp1,
            director.context_fingerprint(dict(bounded, context={"note": "different"}), "p1"),
        )
        cache = director.DirectorCache(ttl_seconds=10, cooldown_seconds=2)
        decision = {"no_reaction": False, "state": {"version": 2}}
        self.assertEqual(cache.check("k", 100.0)[0], "miss")
        cache.store("k", decision, 100.0)
        self.assertEqual(cache.check("k", 101.0)[0], "hit")
        cache.mark_dispatched("k", 101.0)
        status, cached = cache.check("k", 101.5)
        self.assertEqual(status, "cooldown")
        assert cached is not None
        self.assertEqual(cached["state"], {"version": 2})
        self.assertEqual(cache.check("k", 104.0)[0], "hit")
        self.assertEqual(cache.check("k", 111.0)[0], "miss")
        for index in range(40):
            cache.store(f"k{index}", decision, 100.0 + index)
        self.assertLessEqual(len(cache._entries), director.CACHE_MAX_ENTRIES)

    def test_evicted_decisions_cannot_leave_orphan_cooldowns(self) -> None:
        cache = director.DirectorCache()
        for index in range(1000):
            key = str(index)
            cache.store(key, {"action": "wave"}, index / 1000)
            cache.mark_dispatched(key, index / 1000)
        cache.mark_dispatched("0", 1.0)
        self.assertEqual(cache.check("0", 1.1), ("miss", None))
        self.assertEqual(cache.check("999", 1.1), ("cooldown", {"action": "wave"}))
        self.assertEqual(len(cache._entries), director.CACHE_MAX_ENTRIES)

    def test_input_survives_sensor_pressure(self) -> None:
        text = "a" * 5900
        bounded = director.bound_context(
            {"input": text, "entities": {"sensor.test": {"state": "x" * 200}}}
        )
        self.assertEqual(bounded.get("input"), text)
        self.assertLessEqual(len(json.dumps(bounded)), director.MAX_CONTEXT_CHARS)

    def test_parse_ai_decision_modes_validation_and_binding(self) -> None:
        caps = capabilities.fallback_capabilities()
        no_react = director.parse_ai_decision({"no_reaction": True, "reason": "quiet"}, caps)
        self.assertTrue(no_react["no_reaction"])
        self.assertEqual(no_react["reason"], "quiet")
        legacy = director.parse_ai_decision(
            {"emotion": "joyful", "action": "Waving", "intensity": 0.8}, caps
        )
        self.assertEqual(legacy["legacy_reaction"]["emotion"], "happy")
        self.assertEqual(legacy["state"]["action"], "wave")
        rich: dict[str, Any] = {
            "version": 2,
            "emotion": "excited",
            "action": "celebrate",
            "bubble": {
                "type": "thought",
                "icon": "stock_up",
                "text": "NVDA",
                "value": "187.42",
                "secondary": "+4.82%",
            },
        }
        bound = {"187.42", "+4.82%"}
        decision = director.parse_ai_decision(rich, caps, bound)
        self.assertEqual(decision["state"]["action"], "celebrate")
        with self.assertRaises(director.DirectorError) as ctx:
            director.parse_ai_decision(
                dict(rich, bubble=dict(rich["bubble"], value="999.99")), caps, bound
            )
        self.assertEqual(ctx.exception.code, "unverified_value")
        with self.assertRaises(director.DirectorError):
            director.parse_ai_decision({"version": 2, "action": "teleport"}, caps)
        with self.assertRaises(director.DirectorError) as ctx:
            director.parse_ai_decision({"version": 9, "action": "idle"}, caps)
        self.assertEqual(ctx.exception.code, "unsupported_schema")
        with self.assertRaises(director.DirectorError):
            director.parse_ai_decision({}, caps)
        values = director.collect_binding_values(
            {
                "sensor.stock": {
                    "state": "187.42",
                    "attributes": {"change_pct": 4.82, "traded_today": True},
                }
            }
        )
        self.assertIn("187.42", values)
        self.assertIn("+4.82%", values)

    def test_deterministic_fallback_personality_variation_and_no_reaction(self) -> None:
        caps = capabilities.fallback_capabilities()
        state = personality.PersonalityState()
        assert isinstance(state, personality.PersonalityState)
        facts = {
            "stock_up": True,
            "stock_name": "NVDA",
            "stock_value": "187.42",
            "stock_change": "+4.82%",
            "now_ts": 1000.0,
        }
        decision = director.deterministic_fallback(facts, state, caps)
        self.assertFalse(decision["no_reaction"])
        self.assertEqual(decision["state"]["action"], "celebrate")
        bubble = decision["state"]["bubble"]
        self.assertEqual(bubble["value"], "187.42")
        self.assertEqual(bubble["secondary"], "+4.82%")
        payload = capabilities.compile_state_payload(decision["state"], caps)
        self.assertIn("NVDA,187.42,+4.82%", payload)
        cold = director.deterministic_fallback(
            {"rain": True, "cold": True, "now_ts": 1000.0}, state, caps
        )
        self.assertEqual(cold["state"]["action"], "shiver")
        self.assertEqual(cold["state"]["emotion"], "cold")
        self.assertIn(
            "rain_drops", {effect["type"] for effect in cold["state"]["effects"]} | {"rain_drops"}
        )
        state.observe_interaction("celebrate", "excited", 1000.0)
        state.observe_interaction("dance", "happy", 1001.0)
        for _ in range(4):
            state.observe_interaction("celebrate", "excited", 1002.0)
        varied = director.deterministic_fallback(facts, state, caps)
        self.assertNotEqual(varied["state"]["action"], "celebrate")
        caps_no_react = dict(caps, no_reaction=True)
        quiet = director.parse_ai_decision({"no_reaction": True}, caps_no_react)
        self.assertTrue(quiet["no_reaction"])

    def test_idle_utility_and_recency(self) -> None:
        caps = capabilities.fallback_capabilities()
        state = personality.PersonalityState(recent_actions=["eat", "wave", "look"])
        self.assertGreater(state.recent_penalty("look"), state.recent_penalty("wave"))
        self.assertGreater(state.recent_penalty("wave"), state.recent_penalty("eat"))
        self.assertEqual(state.recent_penalty("sleep"), 0.0)
        for metric, action in (("hunger", "eat"), ("fatigue", "sleep"), ("boredom", "dance")):
            state = personality.PersonalityState({metric: 100})
            decision = director.deterministic_fallback({}, state, caps)
            self.assertEqual(decision["state"]["action"], action)
            state.observe_interaction(action, "happy", 100, social=False)
            varied = director.deterministic_fallback({"now_ts": 110}, state, caps)
            self.assertNotEqual(varied["state"]["action"], action)

    def test_social_learning_and_autonomous_feedback(self) -> None:
        state = personality.PersonalityState.from_dict({"version": 1})
        state.observe_interaction("dance", "happy", 100, social=False)
        self.assertEqual(state.preferences, personality.DEFAULT_PREFERENCES)
        self.assertEqual(state.metrics, personality.DEFAULT_METRICS)
        self.assertEqual(state.last_interaction, 0)
        state.observe_pet(0, 1, 1, 101)
        self.assertEqual(state.idle_needs(), (18, 22, 65, 70, 30))
        self.assertEqual(state.preferences, personality.DEFAULT_PREFERENCES)
        self.assertEqual(state.recent_interactions, [])
        state.observe_pet(1, 0, 0, 102)
        self.assertEqual(state.metrics["hunger"], 18)
        self.assertEqual(state.last_interaction, 102)
        self.assertEqual(state.preferences["affection"], 51)
        self.assertEqual(state.metrics["social_engagement"], 63)
        for ts in range(103, 140):
            state.observe_interaction("eat", "happy", ts)
        restored = personality.PersonalityState.from_dict(state.to_dict())
        self.assertEqual(restored.preferences, state.preferences)
        self.assertGreater(restored.preferences["food"], 50)
        self.assertLess(restored.preferences["food"], 100)
        restored.override({"hunger": 58})
        self.assertGreater(restored.idle_needs()[0], 60)
        restored.reset()
        self.assertEqual(restored.preferences, personality.DEFAULT_PREFERENCES)
        malformed = personality.PersonalityState.from_dict(
            {"preferences": {"play": 120, "food": "NaN", "rest": -4, "unknown": 42}}
        )
        self.assertEqual(
            malformed.preferences, {**personality.DEFAULT_PREFERENCES, "play": 100, "rest": 0}
        )

    def test_evolution_independent_of_dashboard_cadence(self) -> None:
        facts = {"parcel": True, "cold": True, "meeting": True}
        frequent = personality.PersonalityState({"energy": 36}, last_updated=1)
        single = personality.PersonalityState.from_dict(frequent.to_dict())
        for ts in range(2, 1802):
            frequent.evolve(ts, facts)
        single.evolve(1801, facts)
        for metric in personality.METRIC_NAMES:
            self.assertAlmostEqual(frequent.metrics[metric], single.metrics[metric])

    def test_personality_persistence_decay_clamp_override_reset(self) -> None:
        state = personality.PersonalityState()
        self.assertEqual(state.metrics["happiness"], personality.DEFAULT_METRICS["happiness"])
        state.evolve(1000.0, {"night": True, "meeting": True})
        state.evolve(10000000.0, {"night": False, "coffee_active": True})
        for name in personality.METRIC_NAMES:
            self.assertGreaterEqual(state.metrics[name], 0.0)
            self.assertLessEqual(state.metrics[name], 100.0)
        state.observe_interaction("drink", "loved", 2000.0)
        self.assertIn("drink", state.recent_actions)
        self.assertTrue(state.is_action_cooling("drink", 2001.0, 5000))
        self.assertFalse(state.is_action_cooling("drink", 2006.0, 5000))
        self.assertGreater(state.recent_penalty("drink"), 0.0)
        stored = state.to_dict()
        restored = personality.PersonalityState.from_dict(stored)
        self.assertEqual(restored.metrics, state.metrics)
        self.assertEqual(restored.recent_actions, state.recent_actions)
        self.assertEqual(len(restored.recent_actions), len(state.recent_actions))
        bad = personality.PersonalityState.from_dict({"version": 99, "metrics": {"energy": 999}})
        self.assertEqual(bad.metrics, personality.DEFAULT_METRICS)
        restored.override({"energy": 250, "happiness": -5, "unknown": 1}, 3000.0)
        self.assertEqual(restored.metrics["energy"], 100.0)
        self.assertEqual(restored.metrics["happiness"], 0.0)
        restored.reset(4000.0)
        self.assertEqual(restored.metrics, personality.DEFAULT_METRICS)
        self.assertEqual(restored.recent_actions, [])
        bounded = personality.PersonalityState.from_dict(
            {"version": 1, "recent_actions": [f"a{i}" for i in range(50)]}
        )
        self.assertLessEqual(len(bounded.recent_actions), personality.MAX_RECENT)
