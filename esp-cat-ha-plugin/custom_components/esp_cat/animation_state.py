from __future__ import annotations

from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .bulletin import display_text
    from .capability_schema import (
        BUBBLE_KEYS,
        CAPS_SCHEMA_VERSION,
        DEFAULT_BUBBLE_TOKENS,
        DEFAULT_EFFECTS,
        DEFAULT_FACE,
        DEFAULT_FACE_TOKENS,
        DEFAULT_TRACK_MOTIONS,
        DEFAULT_TRACK_TARGETS,
        DEFAULT_TRANSITIONS,
        EFFECT_KEYS,
        MAX_DURATION_MS,
        MAX_EFFECTS,
        MAX_SECONDARY_LENGTH,
        MAX_SPEED_PCT,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        MIN_DURATION_MS,
        MIN_SPEED_PCT,
        RUNTIME_KEYS,
        SAFE_TEXT_RE,
        TOKEN_RE,
        TRACK_KEYS,
        TRANSITION_KEYS,
        WIRE_DELIMITERS,
        AnimationValidationError,
        _bounded_int,
        _parse_int,
        validate_duration_ms,
    )
    from .reaction import LOOK_DEFAULTS, LOOK_KEYS, LOOK_TOKENS
else:
    from bulletin import display_text
    from capability_schema import (
        BUBBLE_KEYS,
        CAPS_SCHEMA_VERSION,
        DEFAULT_BUBBLE_TOKENS,
        DEFAULT_EFFECTS,
        DEFAULT_FACE,
        DEFAULT_FACE_TOKENS,
        DEFAULT_TRACK_MOTIONS,
        DEFAULT_TRACK_TARGETS,
        DEFAULT_TRANSITIONS,
        EFFECT_KEYS,
        MAX_DURATION_MS,
        MAX_EFFECTS,
        MAX_SECONDARY_LENGTH,
        MAX_SPEED_PCT,
        MAX_TEXT_LENGTH,
        MAX_TRACKS,
        MAX_VALUE_LENGTH,
        MIN_DURATION_MS,
        MIN_SPEED_PCT,
        RUNTIME_KEYS,
        SAFE_TEXT_RE,
        TOKEN_RE,
        TRACK_KEYS,
        TRANSITION_KEYS,
        WIRE_DELIMITERS,
        AnimationValidationError,
        _bounded_int,
        _parse_int,
        validate_duration_ms,
    )
    from reaction import LOOK_DEFAULTS, LOOK_KEYS, LOOK_TOKENS


def token_list(value: object) -> tuple[str, ...]:
    if not isinstance(value, (tuple, list)):
        return ()
    return tuple(
        token.strip().lower()
        for token in value
        if isinstance(token, str) and TOKEN_RE.fullmatch(token.strip().lower())
    )


def _mapping(value: object) -> Mapping[str, object]:
    return value if isinstance(value, Mapping) else {}


def _safe_token(
    value: object, tokens: tuple[str, ...], field: str, error: str, errors: dict[str, str]
) -> str | None:
    if not isinstance(value, str):
        errors[field] = error
        return None
    token = value.strip().lower()
    if not token or token not in tokens or not TOKEN_RE.fullmatch(token):
        errors[field] = error
        return None
    return token


def _safe_text(
    value: object,
    max_length: int,
    field: str,
    errors: dict[str, str],
    *,
    allow_delimiters: bool = False,
) -> str:
    if value is None:
        return ""
    if not isinstance(value, str):
        errors[field] = "invalid_text"
        return ""
    text = " ".join(value.strip().split())
    if allow_delimiters:
        try:
            clean = display_text(text)
        except ValueError as err:
            errors[field] = str(err)
            return ""
        if len(clean.encode()) > max_length:
            errors[field] = f"Use at most {max_length} UTF-8 bytes"
            return ""
        return clean
    if len(text) > max_length:
        errors[field] = "text_too_long"
        return ""
    if not text.isascii():
        errors[field] = "invalid_text"
        return ""
    if any(ord(ch) < 32 for ch in text):
        errors[field] = "invalid_text"
        return ""
    if not SAFE_TEXT_RE.fullmatch(text):
        errors[field] = "invalid_text"
        return ""
    if field.startswith("bubble.") and (":" in text or text == "-"):
        errors[field] = "requires_bubble_hex_v1"
        return ""
    if any(ch in WIRE_DELIMITERS for ch in text):
        errors[field] = "invalid_text"
        return ""
    return text


def _parse_bool(value: object, default: bool, field: str, errors: dict[str, str]) -> bool:
    if value is None:
        return default
    if isinstance(value, bool):
        return value
    errors[field] = "invalid_bool"
    return default


def _tracks(
    raw_tracks: object, caps: Mapping[str, object], errors: dict[str, str]
) -> list[dict[str, int | str]]:
    tracks: list[dict[str, int | str]] = []
    if raw_tracks is not None:
        if not isinstance(raw_tracks, list):
            errors["tracks"] = "invalid_tracks"
        elif len(raw_tracks) > _bounded_int(caps.get("max_tracks"), MAX_TRACKS, 0, MAX_TRACKS):
            errors["tracks"] = "limit_exceeded"
        else:
            targets = token_list(caps.get("track_targets", DEFAULT_TRACK_TARGETS))
            motions = token_list(caps.get("track_motions", DEFAULT_TRACK_MOTIONS))
            min_dur = _bounded_int(
                caps.get("min_duration_ms"), MIN_DURATION_MS, MIN_DURATION_MS, MAX_DURATION_MS
            )
            max_dur = _bounded_int(caps.get("max_duration_ms"), MAX_DURATION_MS, 0, MAX_DURATION_MS)
            for index, raw_track in enumerate(raw_tracks):
                prefix = f"tracks.{index}"
                if not isinstance(raw_track, Mapping):
                    errors[prefix] = "invalid_track"
                    continue
                for key in raw_track:
                    if key not in TRACK_KEYS:
                        errors[prefix] = "unknown_field"
                target = _safe_token(
                    raw_track.get("target"), targets, f"{prefix}.target", "unknown_target", errors
                )
                motion = _safe_token(
                    raw_track.get("motion"), motions, f"{prefix}.motion", "unknown_motion", errors
                )
                pairs = caps.get("motion_pairs")
                if (
                    target
                    and motion
                    and isinstance(pairs, tuple)
                    and pairs
                    and (target, motion) not in pairs
                ):
                    errors[prefix] = "unsupported_target_motion_pair"
                repeat = 1
                max_repeat = _bounded_int(caps.get("max_repeat"), 8, 1, 16)
                if raw_track.get("repeat") is not None:
                    number = _parse_int(raw_track.get("repeat"))
                    if number is None or not 1 <= number <= max_repeat:
                        errors[f"{prefix}.repeat"] = "invalid_repeat"
                    else:
                        repeat = number
                track_speed = 100
                if raw_track.get("speed") is not None:
                    number = _parse_int(raw_track.get("speed"))
                    low_speed = _bounded_int(
                        caps.get("min_speed_pct"), MIN_SPEED_PCT, MIN_SPEED_PCT, MAX_SPEED_PCT
                    )
                    high_speed = _bounded_int(
                        caps.get("max_speed_pct"), MAX_SPEED_PCT, 0, MAX_SPEED_PCT
                    )
                    if number is None or not low_speed <= number <= high_speed:
                        errors[f"{prefix}.speed"] = "invalid_speed_pct"
                    else:
                        track_speed = number
                track_intensity = 50
                if raw_track.get("intensity") is not None:
                    number = _parse_int(raw_track.get("intensity"))
                    if number is None or not 0 <= number <= 100:
                        errors[f"{prefix}.intensity"] = "invalid_intensity"
                    else:
                        track_intensity = number
                delay_ms = 0
                max_delay = _bounded_int(caps.get("max_track_delay_ms"), 10000, 0, MAX_DURATION_MS)
                if raw_track.get("delay_ms") is not None:
                    number = _parse_int(raw_track.get("delay_ms"))
                    if number is None or not 0 <= number <= max_delay:
                        errors[f"{prefix}.delay_ms"] = "invalid_delay_ms"
                    else:
                        delay_ms = number
                track_duration = 0
                if raw_track.get("duration_ms") is not None:
                    number = _parse_int(raw_track.get("duration_ms"))
                    if number is None or not (number == 0 or min_dur <= number <= max_dur):
                        errors[f"{prefix}.duration_ms"] = "invalid_duration_ms"
                    else:
                        track_duration = number
                tracks.append(
                    {
                        "target": target or "",
                        "motion": motion or "",
                        "repeat": repeat,
                        "speed": track_speed,
                        "intensity": track_intensity,
                        "delay_ms": delay_ms,
                        "duration_ms": track_duration,
                    }
                )
    return tracks


def _bubble(
    raw_bubble: object, caps: Mapping[str, object], errors: dict[str, str]
) -> dict[str, str] | None:
    bubble: dict[str, str] | None = None
    if raw_bubble is not None:
        if not isinstance(raw_bubble, Mapping):
            errors["bubble"] = "invalid_bubble"
        else:
            for key in raw_bubble:
                if key not in BUBBLE_KEYS:
                    errors["bubble"] = "unknown_bubble_field"
            bubble_tokens_map = _mapping(caps.get("bubble_tokens", DEFAULT_BUBBLE_TOKENS))
            max_text = _bounded_int(
                caps.get("max_text_length"), MAX_TEXT_LENGTH, 0, MAX_TEXT_LENGTH
            )
            max_value = _bounded_int(
                caps.get("max_value_length"), MAX_VALUE_LENGTH, 0, MAX_VALUE_LENGTH
            )
            max_secondary = _bounded_int(
                caps.get("max_secondary_length"), MAX_SECONDARY_LENGTH, 0, MAX_SECONDARY_LENGTH
            )
            bubble_type = "thought"
            if raw_bubble.get("type") not in (None, ""):
                resolved_type = _safe_token(
                    raw_bubble.get("type"),
                    token_list(bubble_tokens_map.get("type", DEFAULT_BUBBLE_TOKENS["type"])),
                    "bubble.type",
                    "unknown_bubble_type",
                    errors,
                )
                bubble_type = resolved_type or "thought"
            bubble_style = "pixel"
            if raw_bubble.get("style") not in (None, ""):
                resolved_style = _safe_token(
                    raw_bubble.get("style"),
                    token_list(bubble_tokens_map.get("style", DEFAULT_BUBBLE_TOKENS["style"])),
                    "bubble.style",
                    "unknown_bubble_style",
                    errors,
                )
                bubble_style = resolved_style or "pixel"
            bubble_icon = ""
            if raw_bubble.get("icon") not in (None, ""):
                resolved_icon = _safe_token(
                    raw_bubble.get("icon"),
                    token_list(bubble_tokens_map.get("icon", DEFAULT_BUBBLE_TOKENS["icon"])),
                    "bubble.icon",
                    "unknown_bubble_icon",
                    errors,
                )
                bubble_icon = resolved_icon or ""
            escaped = "bubble_hex_v1" in token_list(caps.get("features"))
            bubble_text = _safe_text(
                raw_bubble.get("text"), max_text, "bubble.text", errors, allow_delimiters=escaped
            )
            bubble_value = _safe_text(
                raw_bubble.get("value"),
                max_value,
                "bubble.value",
                errors,
                allow_delimiters=escaped,
            )
            bubble_secondary = _safe_text(
                raw_bubble.get("secondary"),
                max_secondary,
                "bubble.secondary",
                errors,
                allow_delimiters=escaped,
            )
            if not any((bubble_icon, bubble_text, bubble_value, bubble_secondary)):
                errors["bubble"] = "empty_bubble"
            else:
                bubble = {
                    "type": bubble_type,
                    "style": bubble_style,
                    "icon": bubble_icon,
                    "text": bubble_text,
                    "value": bubble_value,
                    "secondary": bubble_secondary,
                }
    return bubble


def _effects(
    raw_effects: object, caps: Mapping[str, object], errors: dict[str, str]
) -> list[dict[str, int | str]]:
    effects: list[dict[str, int | str]] = []
    if raw_effects is not None:
        if not isinstance(raw_effects, list):
            errors["effects"] = "invalid_effects"
        elif len(raw_effects) > _bounded_int(caps.get("max_effects"), MAX_EFFECTS, 0, MAX_EFFECTS):
            errors["effects"] = "limit_exceeded"
        else:
            effect_types = token_list(caps.get("effects", DEFAULT_EFFECTS))
            min_dur = _bounded_int(
                caps.get("min_duration_ms"), MIN_DURATION_MS, MIN_DURATION_MS, MAX_DURATION_MS
            )
            max_dur = _bounded_int(caps.get("max_duration_ms"), MAX_DURATION_MS, 0, MAX_DURATION_MS)
            for index, raw_effect in enumerate(raw_effects):
                prefix = f"effects.{index}"
                if not isinstance(raw_effect, Mapping):
                    errors[prefix] = "invalid_effect"
                    continue
                for key in raw_effect:
                    if key not in EFFECT_KEYS:
                        errors[prefix] = "unknown_field"
                effect_type = _safe_token(
                    raw_effect.get("type"),
                    effect_types,
                    f"{prefix}.type",
                    "unknown_effect",
                    errors,
                )
                if any(effect["type"] == effect_type for effect in effects):
                    errors[f"{prefix}.type"] = "duplicate_effect"
                effect_intensity = 50
                if raw_effect.get("intensity") is not None:
                    number = _parse_int(raw_effect.get("intensity"))
                    if number is None or not 0 <= number <= 100:
                        errors[f"{prefix}.intensity"] = "invalid_intensity"
                    else:
                        effect_intensity = number
                effect_duration = 1000
                if raw_effect.get("duration_ms") is not None:
                    number = _parse_int(raw_effect.get("duration_ms"))
                    if number is None or not min_dur <= number <= max_dur:
                        errors[f"{prefix}.duration_ms"] = "invalid_duration_ms"
                    else:
                        effect_duration = number
                effects.append(
                    {
                        "type": effect_type or "",
                        "intensity": effect_intensity,
                        "duration_ms": effect_duration,
                    }
                )
    return effects


def normalize_runtime_state(data: object, caps: Mapping[str, object]) -> dict[str, Any]:
    errors: dict[str, str] = {}
    if not isinstance(data, Mapping):
        raise AnimationValidationError({"state": "invalid_state"})
    for key in data:
        if not isinstance(key, str) or key not in RUNTIME_KEYS:
            errors[str(key)] = "unknown_field"
    if data.get("no_reaction") is True or data.get("action") == "no_reaction":
        reason = _safe_text(data.get("reason"), 32, "reason", errors) or "no_reaction"
        if errors:
            raise AnimationValidationError(errors)
        return {
            "version": CAPS_SCHEMA_VERSION,
            "no_reaction": True,
            "reason": reason,
        }
    version = data.get("version", CAPS_SCHEMA_VERSION)
    if _parse_int(version) != CAPS_SCHEMA_VERSION:
        errors["version"] = "unsupported_schema"
    caps_defaults = _mapping(caps.get("defaults"))
    raw_animation = data.get("action", data.get("animation"))
    animations = token_list(caps.get("animations", ()))
    action_tokens = token_list(caps.get("actions")) or animations
    emotion_tokens = token_list(caps.get("emotions", ()))
    default_action = str(
        caps_defaults.get("action")
        or ("idle" if "idle" in action_tokens else (action_tokens[0] if action_tokens else "idle"))
    )
    if raw_animation is None or raw_animation == "":
        action = (
            default_action
            if default_action in action_tokens
            else (action_tokens[0] if action_tokens else "idle")
        )
    else:
        resolved_action = _safe_token(
            raw_animation, action_tokens, "action", "unknown_action", errors
        )
        action = resolved_action or (action_tokens[0] if action_tokens else "idle")
    raw_emotion = data.get("emotion")
    emotion: str
    if raw_emotion is None or raw_emotion == "":
        default_emotion = str(
            caps_defaults.get("emotion")
            or (
                "happy"
                if "happy" in emotion_tokens
                else (emotion_tokens[0] if emotion_tokens else "neutral")
            )
        )
        emotion = (
            default_emotion
            if default_emotion in emotion_tokens
            else (emotion_tokens[0] if emotion_tokens else "neutral")
        )
    else:
        resolved_emotion = _safe_token(
            raw_emotion, emotion_tokens, "emotion", "unknown_emotion", errors
        )
        emotion = resolved_emotion or (emotion_tokens[0] if emotion_tokens else "neutral")
    intensity_raw = data.get("intensity")
    intensity = _bounded_int(caps_defaults.get("intensity"), 50, 0, 100)
    if intensity_raw is not None:
        number = _parse_int(intensity_raw)
        if number is None or not 0 <= number <= 100:
            errors["intensity"] = "invalid_intensity"
        else:
            intensity = number
    duration_ms = validate_duration_ms(data.get("duration_ms"), caps, "duration_ms", errors)
    speed_raw = data.get("speed_pct")
    speed_pct = _bounded_int(caps_defaults.get("speed_pct"), 100, MIN_SPEED_PCT, MAX_SPEED_PCT)
    if speed_raw is not None:
        number = _parse_int(speed_raw)
        low_speed = _bounded_int(
            caps.get("min_speed_pct"), MIN_SPEED_PCT, MIN_SPEED_PCT, MAX_SPEED_PCT
        )
        high_speed = _bounded_int(caps.get("max_speed_pct"), MAX_SPEED_PCT, 0, MAX_SPEED_PCT)
        if number is None or not low_speed <= number <= high_speed:
            errors["speed_pct"] = "invalid_speed_pct"
        else:
            speed_pct = number
    look_tokens = _mapping(caps.get("look_tokens", {}))
    look: dict[str, str] = {}
    raw_look = data.get("look")
    if raw_look is not None and not isinstance(raw_look, Mapping):
        errors["look"] = "invalid_look"
        raw_look = {}
    default_look = _mapping(caps_defaults.get("look"))
    for key in LOOK_KEYS:
        default_value = str(default_look.get(key) or LOOK_DEFAULTS[key])
        value = raw_look.get(key) if isinstance(raw_look, Mapping) else None
        if value is None or value == "":
            look[key] = default_value
        else:
            allowed = token_list(look_tokens.get(key, LOOK_TOKENS[key]))
            resolved = _safe_token(value, allowed, f"look.{key}", f"unknown_{key}", errors)
            look[key] = resolved or default_value
    if isinstance(raw_look, Mapping):
        for key in raw_look:
            if key not in LOOK_KEYS:
                errors["look"] = "unknown_look_field"
    face_tokens_map = _mapping(caps.get("face_tokens", DEFAULT_FACE_TOKENS))
    face: dict[str, str] = {}
    raw_face = data.get("face")
    if raw_face is not None and not isinstance(raw_face, Mapping):
        errors["face"] = "invalid_face"
        raw_face = {}
    default_face = _mapping(caps_defaults.get("face"))
    for key in DEFAULT_FACE:
        default_value = str(default_face.get(key) or DEFAULT_FACE[key])
        value = raw_face.get(key) if isinstance(raw_face, Mapping) else None
        if value is None or value == "":
            face[key] = default_value
        else:
            allowed = token_list(face_tokens_map.get(key, DEFAULT_FACE_TOKENS[key]))
            resolved = _safe_token(value, allowed, f"face.{key}", f"unknown_face_{key}", errors)
            face[key] = resolved or default_value
    if isinstance(raw_face, Mapping):
        for key in raw_face:
            if key not in DEFAULT_FACE:
                errors["face"] = "unknown_face_field"
    tracks = _tracks(data.get("tracks"), caps, errors)
    bubble = _bubble(data.get("bubble"), caps, errors)
    effects = _effects(data.get("effects"), caps, errors)
    raw_transition = data.get("transition")
    transitions = _mapping(caps.get("transitions", DEFAULT_TRANSITIONS))
    transition_defaults = _mapping(caps_defaults.get("transition"))
    transition = {
        "enter": str(transition_defaults.get("enter") or "none"),
        "exit": str(transition_defaults.get("exit") or "none"),
        "restore_previous": bool(transition_defaults.get("restore_previous", True)),
    }
    if raw_transition is not None:
        if not isinstance(raw_transition, Mapping):
            errors["transition"] = "invalid_transition"
        else:
            for key in raw_transition:
                if key not in TRANSITION_KEYS:
                    errors["transition"] = "unknown_transition_field"
            if raw_transition.get("enter") not in (None, ""):
                resolved = _safe_token(
                    raw_transition.get("enter"),
                    token_list(transitions.get("enter", DEFAULT_TRANSITIONS["enter"])),
                    "transition.enter",
                    "unknown_transition",
                    errors,
                )
                transition["enter"] = resolved or "cut"
            if raw_transition.get("exit") not in (None, ""):
                resolved = _safe_token(
                    raw_transition.get("exit"),
                    token_list(transitions.get("exit", DEFAULT_TRANSITIONS["exit"])),
                    "transition.exit",
                    "unknown_transition",
                    errors,
                )
                transition["exit"] = resolved or "cut"
            transition["restore_previous"] = _parse_bool(
                raw_transition.get("restore_previous"),
                True,
                "transition.restore_previous",
                errors,
            )
    priority = _bounded_int(caps_defaults.get("priority"), 100, 0, 1000)
    if data.get("priority") is not None:
        number = _parse_int(data.get("priority"))
        if number is None or not 0 <= number <= 1000:
            errors["priority"] = "invalid_priority"
        else:
            priority = number
    cooldown_ms = _bounded_int(caps_defaults.get("cooldown_ms"), 0, 0, MAX_DURATION_MS)
    if data.get("cooldown_ms") is not None:
        number = _parse_int(data.get("cooldown_ms"))
        if number is None or not 0 <= number <= MAX_DURATION_MS:
            errors["cooldown_ms"] = "invalid_cooldown_ms"
        else:
            cooldown_ms = number
    interrupt = _parse_bool(data.get("interrupt"), False, "interrupt", errors)
    randomness: int | dict[str, int] | None = None
    raw_random = data.get("randomness")
    if raw_random is not None:
        if isinstance(raw_random, Mapping):
            for key in raw_random:
                if key not in ("seed", "variation"):
                    errors["randomness"] = "unknown_randomness_field"
            seed = _parse_int(raw_random.get("seed", 0))
            variation = _parse_int(raw_random.get("variation", 10))
            if (
                seed is None
                or not 0 <= seed <= 2147483647
                or variation is None
                or not 0 <= variation <= 100
            ):
                errors["randomness"] = "invalid_randomness"
            else:
                randomness = {"seed": seed, "variation": variation}
        else:
            number = _parse_int(raw_random)
            if number is None or not 0 <= number <= 2147483647:
                errors["randomness"] = "invalid_randomness"
            else:
                randomness = number
    if errors:
        raise AnimationValidationError(errors)
    return {
        "version": CAPS_SCHEMA_VERSION,
        "no_reaction": False,
        "emotion": emotion,
        "action": action,
        "intensity": intensity,
        "duration_ms": duration_ms,
        "speed_pct": speed_pct,
        "look": look,
        "face": face,
        "tracks": tracks,
        "bubble": bubble,
        "effects": effects,
        "transition": transition,
        "priority": 1000 if interrupt else priority,
        "interrupt": interrupt,
        "cooldown_ms": cooldown_ms,
        "randomness": randomness,
    }
