from __future__ import annotations

import json
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .reaction import ACTIONS, EMOTIONS, LOOK_DEFAULTS, LOOK_KEYS, LOOK_TOKENS
else:
    from reaction import ACTIONS, EMOTIONS, LOOK_DEFAULTS, LOOK_KEYS, LOOK_TOKENS
if TYPE_CHECKING or __package__:
    from .capability_schema import (
        CAPS_SCHEMA_VERSION,
        DEFAULT_ANIMATION_DURATIONS,
        DEFAULT_ANIMATIONS,
        DEFAULT_BUBBLE_TOKENS,
        DEFAULT_DURATION_MS,
        DEFAULT_EFFECTS,
        DEFAULT_FACE,
        DEFAULT_FACE_TOKENS,
        DEFAULT_TRACK_MOTIONS,
        DEFAULT_TRACK_TARGETS,
        DEFAULT_TRANSITIONS,
        MAX_CAPS_BYTES,
        MAX_DURATION_MS,
        MAX_EFFECTS,
        MAX_PAYLOAD_BYTES,
        MAX_SECONDARY_LENGTH,
        MAX_SPEED_PCT,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        MAX_WIDGET_BYTES,
        MIN_DURATION_MS,
        MIN_SPEED_PCT,
        WIDGET_SLOT_COUNT,
        WIDGET_TYPES,
        WIRE_VERSION,
        CapabilityError,
        _bounded_int,
        _parse_int,
        _tokens,
        _unique,
        _unique_int,
        validate_duration_ms,
    )
else:
    from capability_schema import (
        CAPS_SCHEMA_VERSION,
        DEFAULT_ANIMATION_DURATIONS,
        DEFAULT_ANIMATIONS,
        DEFAULT_BUBBLE_TOKENS,
        DEFAULT_DURATION_MS,
        DEFAULT_EFFECTS,
        DEFAULT_FACE,
        DEFAULT_FACE_TOKENS,
        DEFAULT_TRACK_MOTIONS,
        DEFAULT_TRACK_TARGETS,
        DEFAULT_TRANSITIONS,
        MAX_CAPS_BYTES,
        MAX_DURATION_MS,
        MAX_EFFECTS,
        MAX_PAYLOAD_BYTES,
        MAX_SECONDARY_LENGTH,
        MAX_SPEED_PCT,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        MAX_WIDGET_BYTES,
        MIN_DURATION_MS,
        MIN_SPEED_PCT,
        WIDGET_SLOT_COUNT,
        WIDGET_TYPES,
        WIRE_VERSION,
        CapabilityError,
        _bounded_int,
        _parse_int,
        _tokens,
        _unique,
        _unique_int,
        validate_duration_ms,
    )


def _extract_animations(raw: Mapping[str, object]) -> tuple[list[str], dict[str, int]]:
    source = raw.get("animations")
    if source is None:
        registry = raw.get("animation_registry")
        if isinstance(registry, Mapping):
            source = registry.get("animations", registry)
    if source is None:
        source = raw.get("registry")
    animations: list[str] = []
    durations: dict[str, int] = {}
    if isinstance(source, Mapping):
        for raw_name, details in source.items():
            name = str(raw_name).strip().lower()
            if name in {"version", "schema_version"}:
                continue
            if not name:
                continue
            animations.append(name)
            if isinstance(details, Mapping):
                duration = _parse_int(
                    details.get("duration_ms", details.get("default_duration_ms"))
                )
                if duration is not None and MIN_DURATION_MS <= duration <= MAX_DURATION_MS:
                    durations[name] = duration
    elif isinstance(source, (list, tuple)):
        for item in source:
            if isinstance(item, str):
                animations.append(item.strip().lower())
            elif isinstance(item, Mapping):
                name = item.get("token", item.get("name", item.get("id", item.get("action"))))
                if isinstance(name, str):
                    animations.append(name.strip().lower())
                    duration = _parse_int(item.get("duration_ms", item.get("default_duration_ms")))
                    if (
                        isinstance(name, str)
                        and duration is not None
                        and MIN_DURATION_MS <= duration <= MAX_DURATION_MS
                    ):
                        durations[name.strip().lower()] = duration
    return [token for token in animations if token], durations


def _mapping_section(raw: Mapping[str, object], keys: tuple[str, ...]) -> Mapping[str, object]:
    for key in keys:
        value = raw.get(key)
        if isinstance(value, Mapping):
            return value
    return {}


def _extract_nested_tokens(
    raw: Mapping[str, object], section: str, default: Mapping[str, tuple[str, ...]]
) -> dict[str, tuple[str, ...]]:
    result: dict[str, tuple[str, ...]] = {}
    containers: list[Mapping[str, object]] = []
    for key in (section, f"{section}_tokens", "character", "tokens"):
        value = raw.get(key)
        if isinstance(value, Mapping):
            containers.append(value)
            nested = value.get(section)
            if isinstance(nested, Mapping):
                containers.append(nested)
    for name, default_tokens in default.items():
        found: list[str] | None = None
        for container in containers:
            candidate = _tokens(container.get(name))
            if candidate:
                found = candidate
                break
        result[name] = tuple(found) if found else default_tokens
    return result


def _extract_list(
    raw: Mapping[str, object], keys: tuple[str, ...], default: tuple[str, ...]
) -> tuple[str, ...]:
    for key in keys:
        candidate = _tokens(raw.get(key))
        if candidate:
            return _unique(candidate)
    for container_key in ("character", "tracks", "bubble", "features", "character_tokens"):
        container = raw.get(container_key)
        if isinstance(container, Mapping):
            for key in keys:
                candidate = _tokens(container.get(key))
                if candidate:
                    return _unique(candidate)
            nested = container.get("tracks")
            if isinstance(nested, Mapping):
                for key in keys:
                    candidate = _tokens(nested.get(key))
                    if candidate:
                        return _unique(candidate)
    return default


def fallback_capabilities() -> dict[str, Any]:
    animations = _unique(DEFAULT_ANIMATIONS)
    durations = {
        name: DEFAULT_ANIMATION_DURATIONS.get(name, DEFAULT_DURATION_MS) for name in animations
    }
    return {
        "schema_version": CAPS_SCHEMA_VERSION,
        "wire_version": WIRE_VERSION,
        "no_reaction": True,
        "animations": animations,
        "animation_durations": durations,
        "default_duration_ms": DEFAULT_DURATION_MS,
        "max_text_length": MAX_TEXT_LENGTH,
        "max_value_length": MAX_VALUE_LENGTH,
        "max_secondary_length": MAX_SECONDARY_LENGTH,
        "max_tracks": MAX_TRACKS,
        "max_effects": MAX_EFFECTS,
        "max_payload_bytes": MAX_PAYLOAD_BYTES,
        "min_duration_ms": MIN_DURATION_MS,
        "max_duration_ms": MAX_DURATION_MS,
        "min_speed_pct": MIN_SPEED_PCT,
        "max_speed_pct": MAX_SPEED_PCT,
        "max_repeat": 8,
        "max_track_delay_ms": 10000,
        "actions": _unique(
            (
                *ACTIONS,
                "proud",
                "bashful",
                "relaxed",
                "celebrate",
                "sing",
                "talk",
                "stock",
                "coffee",
                "espresso",
                "latte",
            )
        ),
        "defaults": {
            "emotion": "neutral",
            "action": "idle",
            "intensity": 50,
            "duration_ms": 0,
            "speed_pct": 100,
            "look": dict(LOOK_DEFAULTS),
            "face": dict(DEFAULT_FACE),
            "transition": {"enter": "none", "exit": "none", "restore_previous": True},
            "priority": 100,
            "cooldown_ms": 0,
        },
        "emotions": _unique((*EMOTIONS, "excited", "christmas", "coffee", "espresso", "latte")),
        "look_tokens": {key: LOOK_TOKENS[key] for key in LOOK_KEYS},
        "face_tokens": dict(DEFAULT_FACE_TOKENS),
        "track_targets": DEFAULT_TRACK_TARGETS,
        "track_motions": DEFAULT_TRACK_MOTIONS,
        "bubble_tokens": dict(DEFAULT_BUBBLE_TOKENS),
        "effects": DEFAULT_EFFECTS,
        "transitions": dict(DEFAULT_TRANSITIONS),
        "features": ("react_v1", "react_v2", "state_wire", "bubble", "tracks", "effects"),
        "widgets_supported": False,
        "widget_types": (),
        "widget_slots": (),
        "max_widget_bytes": MAX_WIDGET_BYTES,
        "character": {"fur": "orange", "build": "fluffy"},
    }


def normalize_capabilities(raw: object) -> dict[str, Any]:
    if not isinstance(raw, Mapping):
        raise CapabilityError("invalid_caps")
    try:
        encoded = json.dumps(raw, sort_keys=True, separators=(",", ":"), default=str)
    except (TypeError, ValueError) as err:
        raise CapabilityError("invalid_caps") from err
    if len(encoded.encode("utf-8")) > MAX_CAPS_BYTES:
        raise CapabilityError("caps_too_large")
    version = _parse_int(raw.get("schema_version", raw.get("version")))
    if version != CAPS_SCHEMA_VERSION:
        raise CapabilityError("unsupported_schema")
    defaults = fallback_capabilities()
    limits = _mapping_section(raw, ("limits", "constraints"))
    source_character = raw.get("character")
    character = source_character if isinstance(source_character, Mapping) else {}
    animations, durations = _extract_animations(raw)
    if not animations:
        animations = list(defaults["animations"])
    no_reaction_value = raw.get("no_reaction", True)
    no_reaction = (
        bool(no_reaction_value)
        if not isinstance(no_reaction_value, str)
        else bool(no_reaction_value.strip())
    )
    if no_reaction and "no_reaction" not in animations:
        animations.append("no_reaction")
    if not no_reaction:
        animations = [name for name in animations if name != "no_reaction"]
    animation_list = _unique(animations)
    default_duration = _bounded_int(
        raw.get(
            "default_duration_ms",
            limits.get("default_duration_ms", character.get("default_duration_ms")),
        ),
        DEFAULT_DURATION_MS,
        MIN_DURATION_MS,
        MAX_DURATION_MS,
    )
    merged_durations: dict[str, int] = {}
    for name in animation_list:
        merged_durations[name] = min(
            MAX_DURATION_MS,
            max(
                MIN_DURATION_MS,
                int(
                    durations.get(
                        name,
                        defaults["animation_durations"].get(name, default_duration),
                    )
                ),
            ),
        )
    max_text = _bounded_int(
        raw.get(
            "max_text_length",
            raw.get(
                "max_text_len",
                limits.get("max_text_length", limits.get("max_text_len", limits.get("max_text"))),
            ),
        ),
        MAX_TEXT_LENGTH,
        1,
        MAX_TEXT_LENGTH,
    )
    max_value = _bounded_int(
        raw.get(
            "max_value_length",
            raw.get("max_value_len", limits.get("max_value_length", limits.get("max_value_len"))),
        ),
        MAX_VALUE_LENGTH,
        1,
        MAX_VALUE_LENGTH,
    )
    max_secondary = _bounded_int(
        raw.get(
            "max_secondary_length",
            raw.get(
                "max_secondary_len",
                limits.get("max_secondary_length", limits.get("max_secondary_len")),
            ),
        ),
        MAX_SECONDARY_LENGTH,
        1,
        MAX_SECONDARY_LENGTH,
    )
    max_tracks = _bounded_int(
        raw.get("max_tracks", limits.get("max_tracks")), MAX_TRACKS, 1, MAX_TRACKS
    )
    max_effects = _bounded_int(
        raw.get("max_effects", limits.get("max_effects")), MAX_EFFECTS, 1, MAX_EFFECTS
    )
    max_payload = _bounded_int(
        raw.get(
            "max_payload_bytes",
            raw.get("max_wire_len", limits.get("max_payload_bytes", limits.get("max_wire_len"))),
        ),
        MAX_PAYLOAD_BYTES,
        128,
        MAX_PAYLOAD_BYTES,
    )
    max_repeat = _bounded_int(raw.get("max_repeat", limits.get("max_repeat")), 8, 1, 16)
    max_track_delay = _bounded_int(
        raw.get("max_track_delay_ms", limits.get("max_track_delay_ms")),
        10000,
        0,
        MAX_DURATION_MS,
    )
    char_tokens = character.get("tokens") if isinstance(character.get("tokens"), Mapping) else {}
    emotions = _extract_list(raw, ("emotions",), defaults["emotions"])
    if source_character and isinstance(source_character, Mapping):
        char_emotions = _tokens(source_character.get("emotions"))
        if char_emotions:
            emotions = _unique(char_emotions)
    action_tokens = _extract_list(raw, ("actions",), ())
    if not action_tokens:
        action_tokens = (
            tuple(name for name in animation_list if name != "no_reaction") or defaults["actions"]
        )
    look_tokens: dict[str, tuple[str, ...]] = {}
    look_container = _mapping_section(raw, ("look", "look_tokens"))
    look_keys_map = {
        "hat": ("hat",),
        "glasses": ("glasses",),
        "mouth_item": ("mouth_item", "item"),
        "fur": ("fur", "fur_colors"),
        "build": ("build",),
        "tail": ("tail", "tail_styles"),
    }
    for key in LOOK_KEYS:
        candidate = _tokens(look_container.get(key)) if look_container else None
        if not candidate and isinstance(char_tokens, Mapping):
            for alias_key in look_keys_map[key]:
                candidate = _tokens(char_tokens.get(alias_key))
                if candidate:
                    break
        look_tokens[key] = tuple(candidate) if candidate else defaults["look_tokens"][key]
    face_tokens: dict[str, tuple[str, ...]] = {}
    face_container = _mapping_section(raw, ("face", "face_tokens"))
    for key, default_tokens in DEFAULT_FACE_TOKENS.items():
        candidate = _tokens(face_container.get(key)) if face_container else None
        if not candidate and isinstance(char_tokens, Mapping):
            candidate = _tokens(char_tokens.get(key))
        face_tokens[key] = tuple(candidate) if candidate else default_tokens
    track_targets = _extract_list(raw, ("track_targets", "targets"), defaults["track_targets"])
    if isinstance(char_tokens, Mapping):
        candidate = _tokens(char_tokens.get("targets"))
        if candidate:
            track_targets = tuple(candidate)
    track_motions = _extract_list(raw, ("track_motions", "motions"), defaults["track_motions"])
    if isinstance(char_tokens, Mapping):
        candidate = _tokens(char_tokens.get("motions"))
        if candidate:
            track_motions = tuple(candidate)
    raw_motions = raw.get("motions")
    motion_pairs = (
        tuple(
            (motion.get("target"), motion.get("motion"))
            for motion in raw_motions
            if isinstance(motion, Mapping)
            and motion.get("target") in track_targets
            and motion.get("motion") in track_motions
        )
        if isinstance(raw_motions, list)
        else ()
    )
    bubble_tokens: dict[str, tuple[str, ...]] = {}
    bubble_container = _mapping_section(raw, ("bubble", "bubble_tokens"))
    bubble_keys_map = {
        "type": ("type", "bubble_types"),
        "style": ("style", "bubble_styles"),
        "icon": ("icon", "bubble_icons"),
    }
    for key, default_tokens in DEFAULT_BUBBLE_TOKENS.items():
        candidate = _tokens(bubble_container.get(key)) if bubble_container else None
        if not candidate and isinstance(char_tokens, Mapping):
            for alias_key in bubble_keys_map[key]:
                candidate = _tokens(char_tokens.get(alias_key))
                if candidate:
                    break
        bubble_tokens[key] = tuple(candidate) if candidate else default_tokens
    effects = _extract_list(raw, ("effects", "effect_types"), defaults["effects"])
    if isinstance(char_tokens, Mapping):
        candidate = _tokens(char_tokens.get("effects"))
        if candidate:
            effects = tuple(candidate)
    transitions = _extract_nested_tokens(raw, "transition", DEFAULT_TRANSITIONS)
    if isinstance(char_tokens, Mapping):
        candidate = _tokens(char_tokens.get("transitions"))
        if candidate:
            transitions = {"enter": tuple(candidate), "exit": tuple(candidate)}
    raw_defaults_source = raw.get("defaults")
    defaults_source: Mapping[str, object] = (
        raw_defaults_source if isinstance(raw_defaults_source, Mapping) else {}
    )
    look_defaults = dict(LOOK_DEFAULTS)
    raw_default_look = defaults_source.get("look")
    if isinstance(raw_default_look, Mapping):
        for key in LOOK_KEYS:
            value = raw_default_look.get(key)
            if isinstance(value, str) and value in look_tokens[key]:
                look_defaults[key] = value
    face_defaults = dict(DEFAULT_FACE)
    raw_default_face = defaults_source.get("face")
    if isinstance(raw_default_face, Mapping):
        for key in DEFAULT_FACE:
            value = raw_default_face.get(key)
            if isinstance(value, str) and value in face_tokens.get(key, ()):
                face_defaults[key] = value
    transition_defaults = {"enter": "none", "exit": "none", "restore_previous": True}
    raw_default_transition = defaults_source.get("transition")
    if isinstance(raw_default_transition, Mapping):
        enter_value = raw_default_transition.get("enter")
        exit_value = raw_default_transition.get("exit")
        if isinstance(enter_value, str) and enter_value in transitions.get("enter", ()):
            transition_defaults["enter"] = enter_value
        if isinstance(exit_value, str) and exit_value in transitions.get("exit", ()):
            transition_defaults["exit"] = exit_value
        if isinstance(raw_default_transition.get("restore_previous"), bool):
            transition_defaults["restore_previous"] = raw_default_transition["restore_previous"]
    default_emotion = str(defaults_source.get("emotion", "neutral"))
    if default_emotion not in emotions:
        default_emotion = emotions[0] if emotions else "neutral"
    default_action = str(defaults_source.get("action", "idle"))
    if default_action not in action_tokens:
        default_action = action_tokens[0] if action_tokens else "idle"
    caps_defaults = {
        "emotion": default_emotion,
        "action": default_action,
        "intensity": _bounded_int(defaults_source.get("intensity"), 50, 0, 100),
        "duration_ms": validate_duration_ms(
            defaults_source.get("duration_ms"),
            {"min_duration_ms": MIN_DURATION_MS, "max_duration_ms": MAX_DURATION_MS},
            "duration_ms",
            {},
        ),
        "speed_pct": _bounded_int(
            defaults_source.get("speed_pct"), 100, MIN_SPEED_PCT, MAX_SPEED_PCT
        ),
        "look": look_defaults,
        "face": face_defaults,
        "transition": transition_defaults,
        "priority": _bounded_int(defaults_source.get("priority"), 100, 0, 1000),
        "cooldown_ms": _bounded_int(defaults_source.get("cooldown_ms"), 0, 0, MAX_DURATION_MS),
    }
    features_raw = raw.get("features", limits.get("features", defaults["features"]))
    if isinstance(features_raw, Mapping):
        features = _unique(
            [str(key).strip().lower() for key, value in features_raw.items() if value]
        )
    elif isinstance(features_raw, (list, tuple)):
        features = _unique([str(item).strip().lower() for item in features_raw])
    else:
        features = defaults["features"]
    widgets_supported = any(token in {"widgets_v2", "panel_widgets"} for token in features)
    widget_source = _mapping_section(raw, ("widgets", "panel_widgets", "widgets_v2"))
    widget_types: tuple[str, ...] = ()
    widget_slots: tuple[int, ...] = ()
    max_widget_bytes = MAX_WIDGET_BYTES
    for key in ("widgets_v2", "panel_widgets"):
        value = raw.get(key)
        if value is True:
            widgets_supported = True
        elif isinstance(value, Mapping):
            enabled = value.get("enabled", value.get("supported", True))
            if enabled:
                widgets_supported = True
    widgets_value = raw.get("widgets")
    if widgets_value is True:
        widgets_supported = True
    elif isinstance(widgets_value, Mapping):
        widget_version = _parse_int(
            widgets_value.get("version", widgets_value.get("schema_version"))
        )
        widget_flag = widgets_value.get("enabled", widgets_value.get("supported"))
        if (widget_version is not None and widget_version >= 2) or widget_flag is True:
            widgets_supported = True
    if widget_source:
        raw_types = widget_source.get(
            "types", widget_source.get("widget_types", widget_source.get("supported_types"))
        )
        parsed_types = _tokens(raw_types) if raw_types is not None else None
        if parsed_types:
            widget_types = _unique([token for token in parsed_types if token in WIDGET_TYPES])
        raw_slots = widget_source.get(
            "slots", widget_source.get("widget_slots", widget_source.get("supported_slots"))
        )
        if isinstance(raw_slots, Mapping):
            slot_candidates: list[Any] = list(raw_slots.keys())
        elif isinstance(raw_slots, (list, tuple)):
            slot_candidates = list(raw_slots)
        else:
            slot_candidates = []
        parsed_slots: list[int] = []
        for candidate in slot_candidates:
            slot_value = _parse_int(candidate)
            if slot_value is not None and 0 <= slot_value < WIDGET_SLOT_COUNT:
                parsed_slots.append(slot_value)
        if parsed_slots:
            widget_slots = _unique_int(parsed_slots)
        raw_max = widget_source.get(
            "max_bytes",
            widget_source.get(
                "max_segment_bytes",
                widget_source.get(
                    "max_widget_bytes",
                    limits.get(
                        "max_widget_bytes",
                        limits.get("max_widget_segment_bytes", limits.get("max_segment_bytes")),
                    ),
                ),
            ),
        )
        max_widget_bytes = _bounded_int(raw_max, MAX_WIDGET_BYTES, 1, MAX_WIDGET_BYTES)
    wire_source = raw.get("wire")
    wire_dict_version = wire_source.get("version") if isinstance(wire_source, Mapping) else None
    wire_version = _parse_int(
        raw.get("wire_version", wire_dict_version if wire_dict_version is not None else wire_source)
    )
    if wire_version is None:
        wire_version = WIRE_VERSION
    state_wire_disabled = False
    if isinstance(raw.get("features"), Mapping):
        feature_map = raw["features"]
        for key in ("state_wire", "v2_state", "react_v2"):
            if key in feature_map and not feature_map[key]:
                state_wire_disabled = True
    if any(token in {"v1_only", "v1-only"} for token in features):
        state_wire_disabled = True
    if raw.get("v1_only") is True or raw.get("wire") == "v1":
        state_wire_disabled = True
    if wire_version < WIRE_VERSION:
        state_wire_disabled = True
    min_duration = _bounded_int(
        raw.get("min_duration_ms", limits.get("min_duration_ms")),
        MIN_DURATION_MS,
        MIN_DURATION_MS,
        MAX_DURATION_MS,
    )
    max_duration = _bounded_int(
        raw.get("max_duration_ms", limits.get("max_duration_ms")),
        MAX_DURATION_MS,
        MIN_DURATION_MS,
        MAX_DURATION_MS,
    )
    min_speed = _bounded_int(
        raw.get("min_speed_pct", limits.get("min_speed_pct")),
        MIN_SPEED_PCT,
        MIN_SPEED_PCT,
        MAX_SPEED_PCT,
    )
    max_speed = _bounded_int(
        raw.get("max_speed_pct", limits.get("max_speed_pct")),
        MAX_SPEED_PCT,
        MIN_SPEED_PCT,
        MAX_SPEED_PCT,
    )
    return {
        "schema_version": CAPS_SCHEMA_VERSION,
        "wire_version": wire_version,
        "no_reaction": no_reaction,
        "animations": animation_list,
        "animation_durations": merged_durations,
        "default_duration_ms": default_duration,
        "max_text_length": max_text,
        "max_value_length": max_value,
        "max_secondary_length": max_secondary,
        "max_tracks": max_tracks,
        "max_effects": max_effects,
        "max_payload_bytes": max_payload,
        "min_duration_ms": min_duration,
        "max_duration_ms": max_duration,
        "min_speed_pct": min_speed,
        "max_speed_pct": max_speed,
        "max_repeat": max_repeat,
        "max_track_delay_ms": max_track_delay,
        "actions": action_tokens,
        "defaults": caps_defaults,
        "emotions": emotions,
        "look_tokens": look_tokens,
        "face_tokens": face_tokens,
        "track_targets": track_targets,
        "track_motions": track_motions,
        "motion_pairs": motion_pairs,
        "bubble_tokens": bubble_tokens,
        "effects": effects,
        "transitions": transitions,
        "features": features,
        "widgets_supported": widgets_supported,
        "widget_types": widget_types,
        "widget_slots": widget_slots,
        "max_widget_bytes": max_widget_bytes,
        "state_wire_enabled": not state_wire_disabled,
        "character": {
            "fur": str(character.get("fur", "orange")),
            "build": str(character.get("build", "fluffy")),
        },
    }
