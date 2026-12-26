from __future__ import annotations

from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .reaction import (
        ACTIONS,
        EMOTIONS,
        LOOK_DEFAULTS,
        LOOK_KEYS,
        LOOK_TOKENS,
        ReactionValidationError,
        normalize_reaction,
    )
else:
    from reaction import (
        ACTIONS,
        EMOTIONS,
        LOOK_DEFAULTS,
        LOOK_KEYS,
        LOOK_TOKENS,
        ReactionValidationError,
        normalize_reaction,
    )
if TYPE_CHECKING or __package__:
    from .personality import PersonalityState
    from .story import normalize_sequence
else:
    from personality import PersonalityState
    from story import normalize_sequence
if TYPE_CHECKING or __package__:
    from .capabilities import (
        DEFAULT_FACE,
        MAX_EFFECTS,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        RUNTIME_KEYS,
        AnimationValidationError,
        normalize_runtime_state,
    )
else:
    from capabilities import (
        DEFAULT_FACE,
        MAX_EFFECTS,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        RUNTIME_KEYS,
        AnimationValidationError,
        normalize_runtime_state,
    )
if TYPE_CHECKING or __package__:
    from .director_context import MAX_CONTEXT_CHARS as MAX_CONTEXT_CHARS
    from .director_context import MAX_CONTEXT_ENTITIES as MAX_CONTEXT_ENTITIES
    from .director_context import _canonical_json, _value_is_bound
    from .director_context import bound_context as bound_context
    from .director_context import build_response_schema as build_response_schema
    from .director_context import build_system_prompt as build_system_prompt
    from .director_context import collect_binding_values as collect_binding_values
    from .director_context import context_fingerprint as context_fingerprint
else:
    from director_context import MAX_CONTEXT_CHARS as MAX_CONTEXT_CHARS
    from director_context import MAX_CONTEXT_ENTITIES as MAX_CONTEXT_ENTITIES
    from director_context import _canonical_json, _value_is_bound
    from director_context import bound_context as bound_context
    from director_context import build_response_schema as build_response_schema
    from director_context import build_system_prompt as build_system_prompt
    from director_context import collect_binding_values as collect_binding_values
    from director_context import context_fingerprint as context_fingerprint
CACHE_TTL_SECONDS = 30.0
COOLDOWN_SECONDS = 2.0
CACHE_MAX_ENTRIES = 16
RUNTIME_ONLY_KEYS = frozenset(
    {
        "version",
        "face",
        "tracks",
        "sequence",
        "bubble",
        "effects",
        "transition",
        "speed_pct",
        "interrupt",
        "randomness",
    }
)
ACTION_TO_EMOTION: dict[str, str] = {
    "celebrate": "excited",
    "wave": "happy",
    "dance": "happy",
    "jump": "excited",
    "look": "curious",
    "purr": "loved",
    "sleep": "sleepy",
    "eat": "hungry",
    "drink": "loved",
    "shiver": "cold",
    "idle": "neutral",
    "auto": "neutral",
}
EMOTION_TO_ACTION: dict[str, str] = {
    "proud": "proud",
    "bashful": "bashful",
    "relaxed": "relaxed",
    "happy": "wave",
    "excited": "jump",
    "curious": "look",
    "loved": "purr",
    "surprised": "jump",
    "sad": "idle",
    "sleepy": "sleep",
    "hungry": "eat",
    "cold": "shiver",
    "angry": "shiver",
    "scared": "shiver",
    "neutral": "idle",
}
BUBBLE_WORDS = ("hi", "nice", "brr", "snack", "zzz", "hmm", "yay", "purr", "ok")


class DirectorError(ValueError):
    def __init__(self, code: str, detail: str = "") -> None:
        self.code = code
        self.detail = detail
        super().__init__(detail or code)


class DirectorCache:
    def __init__(
        self,
        *,
        ttl_seconds: float = CACHE_TTL_SECONDS,
        cooldown_seconds: float = COOLDOWN_SECONDS,
        max_entries: int = CACHE_MAX_ENTRIES,
    ) -> None:
        self._ttl = ttl_seconds
        self._cooldown = cooldown_seconds
        self._max_entries = max(1, max_entries)
        self._entries: dict[str, tuple[float, dict[str, Any], float | None]] = {}

    def check(self, key: str, now: float) -> tuple[str, dict[str, Any] | None]:
        entry = self._entries.get(key)
        if entry is None:
            return "miss", None
        created, decision, last = entry
        if last is not None and now - last < self._cooldown:
            return "cooldown", decision
        if now - created <= self._ttl:
            return "hit", decision
        return "miss", None

    def store(self, key: str, decision: Mapping[str, Any], now: float) -> None:
        self._entries.pop(key, None)
        if len(self._entries) >= self._max_entries:
            del self._entries[next(iter(self._entries))]
        self._entries[key] = (now, dict(decision), None)

    def mark_dispatched(self, key: str, now: float) -> None:
        entry = self._entries.get(key)
        if entry is not None:
            self._entries[key] = (entry[0], entry[1], now)

    def clear(self) -> None:
        self._entries.clear()


def select_action(action: str, emotion: str, caps: Mapping[str, Any]) -> str:
    actions = tuple(caps.get("actions") or caps.get("animations", ()))
    for candidate in (action, EMOTION_TO_ACTION.get(emotion, "idle"), emotion, "idle"):
        if candidate != "auto" and candidate in actions:
            return candidate
    return str(actions[0]) if actions else "idle"


def _legacy_to_state(
    raw: Mapping[str, Any], caps: Mapping[str, Any]
) -> tuple[dict[str, Any], dict[str, Any]]:
    try:
        reaction = normalize_reaction(
            {
                key: value
                for key, value in raw.items()
                if key
                in {
                    "emotion",
                    "action",
                    "animation",
                    "intensity",
                    "look",
                    "priority",
                    "duration_ms",
                    "cooldown_ms",
                    "text",
                }
            }
        )
    except ReactionValidationError as err:
        raise DirectorError("invalid_reaction", str(err)) from err
    action = select_action(reaction["action"], reaction["emotion"], caps)
    state_input: dict[str, Any] = {
        "version": 2,
        "emotion": reaction["emotion"],
        "action": action,
        "intensity": reaction["intensity"],
        "duration_ms": reaction["duration_ms"],
        "look": reaction["look"],
        "priority": reaction["priority"],
        "cooldown_ms": reaction["cooldown_ms"],
    }
    if reaction.get("text"):
        state_input["bubble"] = {"type": "thought", "text": reaction["text"]}
    try:
        state = normalize_runtime_state(state_input, caps)
    except AnimationValidationError as err:
        raise DirectorError("unsupported_capability", str(err)) from err
    return state, reaction


def _validate_types(value: object, schema: Mapping[str, Any], path: str = "state") -> None:
    kind = schema.get("type")
    if kind == "object" and isinstance(value, Mapping):
        properties = schema["properties"]
        for key, child in value.items():
            if key not in properties:
                raise DirectorError("invalid_reaction", f"{path}: unknown_field")
            _validate_types(child, properties[key], f"{path}.{key}")
    elif kind == "array" and isinstance(value, list):
        if len(value) > schema["maxItems"]:
            raise DirectorError("invalid_reaction", f"{path}: too_many_items")
        for index, item in enumerate(value):
            _validate_types(item, schema["items"], f"{path}.{index}")
    elif (
        (kind == "boolean" and isinstance(value, bool))
        or (kind == "integer" and isinstance(value, int) and not isinstance(value, bool))
        or (kind == "string" and isinstance(value, str))
        or ("const" in schema and isinstance(value, int) and value == schema["const"])
    ):
        return
    else:
        raise DirectorError("invalid_reaction", f"{path}: expected_{kind}")


def _validate_bindings(state: Mapping[str, Any], binding_values: set[str] | None) -> None:
    bubble = state.get("bubble")
    if isinstance(bubble, Mapping):
        for key in ("value", "secondary"):
            text = bubble.get(key)
            if isinstance(text, str) and text and not _value_is_bound(text, binding_values):
                raise DirectorError("unverified_value", f"bubble.{key}")


def parse_ai_decision(
    raw: object,
    caps: Mapping[str, Any],
    binding_values: set[str] | None = None,
    *,
    state_wire: bool = True,
) -> dict[str, Any]:
    if not isinstance(raw, Mapping):
        raise DirectorError("invalid_reaction", "expected_json_object")
    if "sequence" in raw:
        if not state_wire or len(raw) != 1:
            raise DirectorError("invalid_reaction", "unsupported_or_mixed_sequence")
        try:
            steps = normalize_sequence(raw["sequence"], caps)
        except AnimationValidationError as err:
            raise DirectorError("invalid_reaction", str(err)) from err
        schema = build_response_schema(caps, state_wire=False)
        for index, step in enumerate(steps):
            item = raw["sequence"][index]
            if not item.get("action") or "reason" in item or "no_reaction" in item:
                raise DirectorError("invalid_reaction", f"sequence.{index}: expected_action")
            _validate_types(item, schema, f"sequence.{index}")
            _validate_bindings(step, binding_values)
        return {
            "source": "ai",
            "state": {"sequence": steps},
            "no_reaction": False,
            "reason": "",
            "legacy_reaction": None,
        }
    if set(raw).difference(RUNTIME_KEYS):
        raise DirectorError("invalid_reaction", "unknown_field")
    if "no_reaction" in raw and not isinstance(raw["no_reaction"], bool):
        raise DirectorError("invalid_reaction", "invalid_no_reaction")
    if "action" in raw and "animation" in raw:
        raise DirectorError("invalid_reaction", "choose_only_action")
    if "animation" in raw:
        raw = {**raw, "action": raw["animation"]}
        del raw["animation"]
    if "reason" in raw and (not isinstance(raw["reason"], str) or len(raw["reason"]) > 32):
        raise DirectorError("invalid_reaction", "invalid_reason")
    if "version" in raw and (not isinstance(raw["version"], int) or raw["version"] != 2):
        raise DirectorError("unsupported_schema", "version: unsupported_schema")
    if raw.get("no_reaction") is True or raw.get("action") == "no_reaction":
        if (
            not caps.get("no_reaction", True)
            or set(raw).difference({"no_reaction", "action", "reason", "version"})
            or raw.get("action", "no_reaction") != "no_reaction"
            or raw.get("no_reaction") is False
        ):
            raise DirectorError("invalid_reaction", "conflicting_no_reaction")
        reason_raw = raw.get("reason")
        reason = (
            " ".join(reason_raw.strip().split())[:32]
            if isinstance(reason_raw, str) and reason_raw.strip()
            else "no_reaction"
        )
        return {
            "no_reaction": True,
            "reason": reason,
            "state": None,
            "legacy_reaction": None,
            "source": "ai",
        }
    if not any(raw.get(key) for key in ("emotion", "action", "animation")):
        raise DirectorError("invalid_reaction", "missing_reaction_fields")
    runtime_mode = any(key in RUNTIME_ONLY_KEYS for key in raw)
    if not runtime_mode:
        state, legacy = _legacy_to_state(raw, caps)
    else:
        try:
            state = normalize_runtime_state(raw, caps)
        except AnimationValidationError as err:
            code = "unsupported_schema" if "version" in err.errors else "invalid_reaction"
            raise DirectorError(code, str(err)) from err
        _validate_types(raw, build_response_schema(caps, state_wire=False))
        legacy = None
    if state.get("no_reaction"):
        return {
            "no_reaction": True,
            "reason": str(raw.get("reason") or "no_reaction")[:32],
            "state": None,
            "legacy_reaction": None,
            "source": "ai",
        }
    _validate_bindings(state, binding_values)
    return {
        "no_reaction": False,
        "reason": "",
        "state": state,
        "legacy_reaction": legacy,
        "source": "ai",
    }


def state_to_reaction(state: Mapping[str, Any], caps: Mapping[str, Any]) -> dict[str, Any]:
    emotion = str(state.get("emotion", "neutral"))
    if emotion not in EMOTIONS:
        emotion = "neutral"
    action = str(state.get("action", "idle"))
    if action not in ACTIONS or action == "auto":
        mapped = EMOTION_TO_ACTION.get(emotion, "idle")
        action = mapped if mapped in ACTIONS else "idle"
    look = dict(LOOK_DEFAULTS)
    raw_look = state.get("look")
    if isinstance(raw_look, Mapping):
        for key in LOOK_KEYS:
            value = raw_look.get(key)
            if isinstance(value, str) and value in LOOK_TOKENS[key]:
                look[key] = value
    reaction_input: dict[str, Any] = {
        "emotion": emotion,
        "action": action,
        "intensity": int(state.get("intensity", 50)),
        "look": look,
        "priority": int(state.get("priority", 100)),
        "duration_ms": int(state.get("duration_ms", 0)),
        "cooldown_ms": int(state.get("cooldown_ms", 0)),
    }
    bubble = state.get("bubble")
    if isinstance(bubble, Mapping):
        text = bubble.get("text")
        if isinstance(text, str) and text.strip():
            reaction_input["text"] = text.strip()[:24]
    try:
        return normalize_reaction(reaction_input)
    except ReactionValidationError:
        return normalize_reaction(
            {
                "emotion": "neutral",
                "action": "idle",
                "intensity": 50,
                "look": dict(LOOK_DEFAULTS),
                "priority": 100,
                "duration_ms": 0,
                "cooldown_ms": 0,
            }
        )


def _allowed(caps: Mapping[str, Any], key: str, token: str) -> bool:
    return token in tuple(caps.get(key, ()))


def _look_value(caps: Mapping[str, Any], key: str, value: str) -> str | None:
    look_tokens = caps.get("look_tokens", {})
    if value in tuple(look_tokens.get(key, LOOK_TOKENS[key])):
        return value
    return None


def _face_value(caps: Mapping[str, Any], key: str, value: str) -> str | None:
    face_tokens = caps.get("face_tokens", {})
    if value in tuple(face_tokens.get(key, ())):
        return value
    return None


def _bubble_icon(caps: Mapping[str, Any], icon: str) -> str:
    tokens = tuple(caps.get("bubble_tokens", {}).get("icon", ()))
    return icon if icon in tokens else ""


def deterministic_fallback(
    facts: Mapping[str, Any],
    personality: PersonalityState,
    caps: Mapping[str, Any],
    entities: Mapping[str, Mapping[str, Any]] | None = None,
) -> dict[str, Any]:
    emotions = tuple(caps.get("emotions", ()))
    metrics = personality.metrics
    hunger, tired, happy, curious, bored = personality.idle_needs()
    stock_up = bool(facts.get("stock_up"))
    raw_stock_name = facts.get("stock_name")
    stock_name = raw_stock_name if isinstance(raw_stock_name, str) else ""
    raw_stock_value = facts.get("stock_value")
    stock_value = raw_stock_value if isinstance(raw_stock_value, str) else ""
    raw_stock_change = facts.get("stock_change")
    stock_change = raw_stock_change if isinstance(raw_stock_change, str) else ""
    coffee_active = bool(facts.get("coffee_active"))
    coffee_kind = str(facts.get("coffee_kind") or "coffee")
    door_open = bool(facts.get("door_open"))
    parcel = bool(facts.get("parcel"))
    rain = bool(facts.get("rain"))
    guard = bool(facts.get("guard"))
    cold = bool(facts.get("cold"))
    hot = bool(facts.get("hot"))
    night = bool(facts.get("night"))
    user_interaction = bool(facts.get("user_interaction"))
    candidates: list[dict[str, Any]] = []
    if stock_up:
        candidates.append(
            {
                "emotion": "surprised",
                "action": "celebrate",
                "face": {"eyes": "happy", "mouth": "smile", "ears": "upright", "gaze": "up_right"},
                "look": {"glasses": "shades", "hat": "party"},
                "bubble": {
                    "type": "thought",
                    "icon": "stock_up",
                    "text": (stock_name or "up")[:24],
                    "value": stock_value,
                    "secondary": stock_change,
                },
                "effects": [{"type": "coin_rain", "intensity": 60, "duration_ms": 4000}],
                "tracks": [
                    {"target": "body", "motion": "bounce", "repeat": 3, "speed": 120},
                    {"target": "tail", "motion": "wag", "intensity": 90},
                ],
                "transition": {"enter": "pop_in", "exit": "settle", "restore_previous": True},
                "weight": 12,
            }
        )
    if coffee_active:
        item = (
            "espresso"
            if coffee_kind == "espresso"
            else "latte"
            if coffee_kind == "latte_macchiato"
            else "mug"
        )
        candidates.append(
            {
                "emotion": "loved",
                "action": "drink",
                "face": {"eyes": "happy", "mouth": "sip", "ears": "upright", "gaze": "center"},
                "look": {"mouth_item": item},
                "bubble": {"type": "thought", "icon": "coffee", "text": "coffee"},
                "effects": [{"type": "steam", "intensity": 35, "duration_ms": 2500}],
                "tracks": [
                    {"target": "head", "motion": "nod", "repeat": 1, "delay_ms": 300},
                    {"target": "tail", "motion": "wag", "repeat": 2},
                ],
                "weight": 11,
            }
        )
    parcel_value = bool(parcel)
    if parcel_value:
        candidates.append(
            {
                "emotion": "surprised",
                "action": "jump",
                "face": {"eyes": "wide", "mouth": "open", "ears": "upright", "gaze": "left"},
                "bubble": {"type": "thought", "icon": "exclamation", "text": "parcel"},
                "effects": [{"type": "confetti", "intensity": 50, "duration_ms": 2500}],
                "tracks": [{"target": "body", "motion": "hop", "repeat": 2, "speed": 110}],
                "weight": 10,
            }
        )
    if door_open:
        candidates.append(
            {
                "emotion": "curious",
                "action": "look",
                "face": {"eyes": "wide", "mouth": "neutral", "ears": "twitch", "gaze": "right"},
                "bubble": {"type": "thought", "icon": "question", "text": "door"},
                "tracks": [
                    {"target": "head", "motion": "tilt", "repeat": 2, "speed": 90},
                    {"target": "ears", "motion": "wiggle", "repeat": 1},
                ],
                "weight": 8,
            }
        )
    if rain and cold:
        candidates.append(
            {
                "emotion": "cold",
                "action": "shiver",
                "face": {"eyes": "cold", "mouth": "frown", "ears": "lowered", "gaze": "down_left"},
                "look": {"build": "fluffy"},
                "bubble": {"type": "thought", "icon": "rain", "text": "brr"},
                "effects": [
                    {"type": "rain_drops", "intensity": 45, "duration_ms": 4000},
                    {"type": "shiver_lines", "intensity": 40, "duration_ms": 3000},
                ],
                "tracks": [
                    {"target": "body", "motion": "shake", "repeat": 3, "speed": 130},
                    {"target": "head", "motion": "tilt", "repeat": 1},
                ],
                "transition": {"enter": "fade", "exit": "fade", "restore_previous": True},
                "weight": 11,
            }
        )
    elif cold:
        candidates.append(
            {
                "emotion": "cold",
                "action": "shiver",
                "face": {"eyes": "cold", "mouth": "neutral", "ears": "folded", "gaze": "center"},
                "look": {"build": "fluffy"},
                "bubble": {"type": "thought", "icon": "cloud", "text": "brr"},
                "effects": [{"type": "shiver_lines", "intensity": 40, "duration_ms": 3000}],
                "tracks": [{"target": "body", "motion": "shake", "repeat": 3, "speed": 130}],
                "weight": 8,
            }
        )
    if hot:
        candidates.append(
            {
                "emotion": "sleepy",
                "action": "idle",
                "face": {"eyes": "half", "mouth": "open", "ears": "lowered", "gaze": "center"},
                "bubble": {"type": "thought", "icon": "sparkle", "text": "warm"},
                "tracks": [{"target": "tail", "motion": "sway", "repeat": 2, "speed": 70}],
                "weight": 6,
            }
        )
    if night or tired >= 60:
        candidates.append(
            {
                "emotion": "sleepy",
                "action": "sleep",
                "face": {"eyes": "closed", "mouth": "neutral", "ears": "folded", "gaze": "center"},
                "bubble": {"type": "thought", "icon": "zzz", "text": "zzz"},
                "effects": [{"type": "zzz", "intensity": 30, "duration_ms": 4000}],
                "tracks": [{"target": "body", "motion": "sway", "repeat": 1, "speed": 60}],
                "weight": max(8 if night else 0, tired * 0.12),
            }
        )
    if bored >= 55 and tired < 65:
        candidates.append(
            {
                "emotion": "excited",
                "action": "dance",
                "weight": bored * 0.12 - tired * 0.03,
            }
        )
    if hunger >= 60:
        candidates.append(
            {
                "emotion": "hungry",
                "action": "eat",
                "face": {"eyes": "open", "mouth": "chew", "ears": "upright", "gaze": "center"},
                "look": {"mouth_item": "cookie"},
                "bubble": {"type": "thought", "icon": "fish", "text": "snack"},
                "tracks": [{"target": "paw_right", "motion": "wave", "repeat": 2}],
                "weight": hunger * 0.12,
            }
        )
    if parcel or user_interaction or metrics["social_engagement"] >= 65:
        candidates.append(
            {
                "emotion": "happy",
                "action": "wave",
                "face": {"eyes": "happy", "mouth": "smile", "ears": "upright", "gaze": "center"},
                "bubble": {"type": "thought", "icon": "heart", "text": "hi"},
                "tracks": [
                    {"target": "paw_right", "motion": "wave", "repeat": 3, "speed": 110},
                    {"target": "tail", "motion": "wag", "repeat": 2},
                ],
                "weight": 6,
            }
        )
    if curious >= 55 or bored >= 55 or guard:
        candidates.append(
            {
                "emotion": "curious",
                "action": "look",
                "face": {"eyes": "wide", "mouth": "smile", "ears": "upright", "gaze": "up_left"},
                "bubble": {"type": "thought", "icon": "question", "text": "hmm"},
                "tracks": [
                    {"target": "head", "motion": "tilt", "repeat": 2, "speed": 95},
                    {"target": "tail", "motion": "sway", "repeat": 2},
                ],
                "weight": 5 + curious * 0.03 + bored * 0.02,
            }
        )
    candidates.append(
        {
            "emotion": "happy" if happy >= 55 else "neutral",
            "action": "idle",
            "face": {"eyes": "open", "mouth": "smile", "ears": "upright", "gaze": "center"},
            "tracks": [{"target": "tail", "motion": "sway", "repeat": 1, "speed": 80}],
            "weight": 3,
        }
    )
    now_ts = float(facts.get("now_ts", 0))

    def utility(candidate: dict[str, Any]) -> float:
        candidate_action = str(candidate["action"])
        weight = float(candidate.get("weight", 0))
        weight -= personality.recent_penalty(candidate_action) * 14.0
        if now_ts > 0 and personality.is_action_cooling(candidate_action, now_ts, 4000):
            weight -= 20.0
        return weight

    chosen = max(candidates, key=utility)
    action = select_action(str(chosen["action"]), str(chosen["emotion"]), caps)
    emotion = str(chosen["emotion"])
    if emotion not in emotions:
        emotion = "happy" if "happy" in emotions else (emotions[0] if emotions else "neutral")
    intensity_base = (
        45 + (happy - 50) * 0.25 - (metrics["fatigue"] - 30) * 0.15 + (metrics["energy"] - 50) * 0.1
    )
    intensity = max(20, min(90, round(intensity_base)))
    bubble_spec = chosen.get("bubble")
    bubble: dict[str, Any] | None = None
    if isinstance(bubble_spec, Mapping):
        text = str(bubble_spec.get("text", ""))[: int(caps.get("max_text_length", MAX_TEXT_LENGTH))]
        icon = _bubble_icon(caps, str(bubble_spec.get("icon", "")))
        value = str(bubble_spec.get("value", ""))[:MAX_VALUE_LENGTH]
        secondary = str(bubble_spec.get("secondary", ""))[:16]
        if icon or text or value or secondary:
            bubble = {
                "type": "thought",
                "style": "pixel",
                "icon": icon,
                "text": text,
                "value": value,
                "secondary": secondary,
            }
    look = dict(LOOK_DEFAULTS)
    look["fur"] = str(caps.get("character", {}).get("fur", "orange"))
    look["build"] = str(caps.get("character", {}).get("build", "fluffy"))
    chosen_look = chosen.get("look")
    if isinstance(chosen_look, Mapping):
        for key, value in chosen_look.items():
            if key in LOOK_KEYS:
                resolved = _look_value(caps, key, str(value))
                if resolved:
                    look[key] = resolved
    face = dict(DEFAULT_FACE)
    chosen_face = chosen.get("face")
    if isinstance(chosen_face, Mapping):
        for key in face:
            raw_face_value = chosen_face.get(key)
            if raw_face_value is not None:
                resolved_face = _face_value(caps, key, str(raw_face_value))
                if resolved_face:
                    face[key] = resolved_face
    tracks: list[dict[str, Any]] = []
    chosen_tracks = chosen.get("tracks")
    if isinstance(chosen_tracks, list):
        targets = tuple(caps.get("track_targets", ()))
        motions = tuple(caps.get("track_motions", ()))
        max_tracks = int(caps.get("max_tracks", MAX_TRACKS))
        for raw_track in chosen_tracks[:max_tracks]:
            if not isinstance(raw_track, Mapping):
                continue
            target = str(raw_track.get("target", ""))
            motion = str(raw_track.get("motion", ""))
            if target not in targets or motion not in motions:
                continue
            track: dict[str, Any] = {"target": target, "motion": motion}
            for key in ("repeat", "speed", "intensity", "delay_ms", "duration_ms"):
                if key in raw_track:
                    track[key] = raw_track[key]
            tracks.append(track)
    effects: list[dict[str, Any]] = []
    chosen_effects = chosen.get("effects")
    if isinstance(chosen_effects, list):
        allowed_effects = tuple(caps.get("effects", ()))
        max_effects = int(caps.get("max_effects", MAX_EFFECTS))
        for raw_effect in chosen_effects[:max_effects]:
            if not isinstance(raw_effect, Mapping):
                continue
            effect_type = str(raw_effect.get("type", ""))
            if effect_type not in allowed_effects:
                continue
            effect: dict[str, Any] = {"type": effect_type}
            for key in ("intensity", "duration_ms"):
                if key in raw_effect:
                    effect[key] = raw_effect[key]
            effects.append(effect)
    enter_tokens = tuple(caps.get("transitions", {}).get("enter", ()))
    exit_tokens = tuple(caps.get("transitions", {}).get("exit", ()))
    transition_spec = chosen.get("transition")
    enter = "cut"
    exit_value = "cut"
    restore = True
    if isinstance(transition_spec, Mapping):
        candidate_enter = str(transition_spec.get("enter", "cut"))
        candidate_exit = str(transition_spec.get("exit", "cut"))
        if candidate_enter in enter_tokens:
            enter = candidate_enter
        if candidate_exit in exit_tokens:
            exit_value = candidate_exit
        restore = bool(transition_spec.get("restore_previous", True))
    state_input: dict[str, Any] = {
        "version": 2,
        "emotion": emotion,
        "action": action,
        "intensity": intensity,
        "duration_ms": 0,
        "look": look,
        "face": face,
        "tracks": tracks,
        "effects": effects,
        "transition": {
            "enter": enter,
            "exit": exit_value,
            "restore_previous": restore,
        },
        "priority": 100,
        "cooldown_ms": 0,
    }
    if bubble is not None:
        state_input["bubble"] = bubble
    try:
        state = normalize_runtime_state(state_input, caps)
    except AnimationValidationError:
        fallback_emotion = (
            "neutral" if "neutral" in emotions else (emotions[0] if emotions else "neutral")
        )
        fallback_action = select_action("idle", fallback_emotion, caps)
        state = normalize_runtime_state(
            {"version": 2, "emotion": fallback_emotion, "action": fallback_action},
            caps,
        )
    return {
        "no_reaction": False,
        "reason": "",
        "state": state,
        "legacy_reaction": state_to_reaction(state, caps),
        "source": "fallback",
        "fallback_strategy": "deterministic",
    }


def summarize_input(context: Mapping[str, Any]) -> dict[str, Any]:
    entities = context.get("entities")
    summary: dict[str, Any] = {
        "entity_count": len(entities) if isinstance(entities, Mapping) else 0,
        "entity_ids": sorted(entities)[:24] if isinstance(entities, Mapping) else [],
    }
    extra = context.get("context")
    if extra is not None:
        summary["context"] = extra
    raw_input = context.get("input")
    if raw_input is not None:
        summary["input"] = raw_input
    environment = context.get("environment")
    if environment is not None:
        summary["environment"] = environment
    encoded = _canonical_json(summary)
    if len(encoded) > 1000:
        summary = {
            "entity_count": summary["entity_count"],
            "entity_ids": summary["entity_ids"][:12],
            "truncated": True,
        }
    return summary
