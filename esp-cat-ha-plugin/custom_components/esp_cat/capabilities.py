from __future__ import annotations

from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .animation_state import normalize_runtime_state as normalize_runtime_state
    from .animation_state import token_list
else:
    from animation_state import normalize_runtime_state as normalize_runtime_state
    from animation_state import token_list
if TYPE_CHECKING or __package__:
    from .capability_schema import BUBBLE_KEYS as BUBBLE_KEYS
    from .capability_schema import CAPS_SCHEMA_VERSION as CAPS_SCHEMA_VERSION
    from .capability_schema import DEFAULT_ANIMATION_DURATIONS as DEFAULT_ANIMATION_DURATIONS
    from .capability_schema import DEFAULT_ANIMATIONS as DEFAULT_ANIMATIONS
    from .capability_schema import DEFAULT_BUBBLE_TOKENS as DEFAULT_BUBBLE_TOKENS
    from .capability_schema import DEFAULT_DURATION_MS as DEFAULT_DURATION_MS
    from .capability_schema import DEFAULT_EFFECTS as DEFAULT_EFFECTS
    from .capability_schema import DEFAULT_FACE as DEFAULT_FACE
    from .capability_schema import DEFAULT_FACE_TOKENS as DEFAULT_FACE_TOKENS
    from .capability_schema import DEFAULT_TRACK_MOTIONS as DEFAULT_TRACK_MOTIONS
    from .capability_schema import DEFAULT_TRACK_TARGETS as DEFAULT_TRACK_TARGETS
    from .capability_schema import DEFAULT_TRANSITIONS as DEFAULT_TRANSITIONS
    from .capability_schema import EFFECT_KEYS as EFFECT_KEYS
    from .capability_schema import MAX_CAPS_BYTES as MAX_CAPS_BYTES
    from .capability_schema import MAX_DURATION_MS as MAX_DURATION_MS
    from .capability_schema import MAX_EFFECTS as MAX_EFFECTS
    from .capability_schema import MAX_PAYLOAD_BYTES as MAX_PAYLOAD_BYTES
    from .capability_schema import MAX_SECONDARY_LENGTH as MAX_SECONDARY_LENGTH
    from .capability_schema import MAX_SPEED_PCT as MAX_SPEED_PCT
    from .capability_schema import MAX_TEXT_LENGTH as MAX_TEXT_LENGTH
    from .capability_schema import MAX_TRACKS as MAX_TRACKS
    from .capability_schema import MAX_VALUE_LENGTH as MAX_VALUE_LENGTH
    from .capability_schema import MAX_WIDGET_BYTES as MAX_WIDGET_BYTES
    from .capability_schema import MIN_DURATION_MS as MIN_DURATION_MS
    from .capability_schema import MIN_SPEED_PCT as MIN_SPEED_PCT
    from .capability_schema import RUNTIME_KEYS as RUNTIME_KEYS
    from .capability_schema import SAFE_TEXT_RE as SAFE_TEXT_RE
    from .capability_schema import TOKEN_RE as TOKEN_RE
    from .capability_schema import TRACK_KEYS as TRACK_KEYS
    from .capability_schema import TRANSITION_KEYS as TRANSITION_KEYS
    from .capability_schema import WIDGET_SLOT_COUNT as WIDGET_SLOT_COUNT
    from .capability_schema import WIDGET_TYPES as WIDGET_TYPES
    from .capability_schema import WIRE_DELIMITERS as WIRE_DELIMITERS
    from .capability_schema import WIRE_VERSION as WIRE_VERSION
    from .capability_schema import AckParseError as AckParseError
    from .capability_schema import AnimationValidationError as AnimationValidationError
    from .capability_schema import CapabilityError as CapabilityError
    from .capability_schema import _bounded_int
    from .capability_schema import parse_v2_ack as parse_v2_ack
    from .capability_schema import validate_duration_ms as validate_duration_ms
else:
    from capability_schema import BUBBLE_KEYS as BUBBLE_KEYS
    from capability_schema import CAPS_SCHEMA_VERSION as CAPS_SCHEMA_VERSION
    from capability_schema import DEFAULT_ANIMATION_DURATIONS as DEFAULT_ANIMATION_DURATIONS
    from capability_schema import DEFAULT_ANIMATIONS as DEFAULT_ANIMATIONS
    from capability_schema import DEFAULT_BUBBLE_TOKENS as DEFAULT_BUBBLE_TOKENS
    from capability_schema import DEFAULT_DURATION_MS as DEFAULT_DURATION_MS
    from capability_schema import DEFAULT_EFFECTS as DEFAULT_EFFECTS
    from capability_schema import DEFAULT_FACE as DEFAULT_FACE
    from capability_schema import DEFAULT_FACE_TOKENS as DEFAULT_FACE_TOKENS
    from capability_schema import DEFAULT_TRACK_MOTIONS as DEFAULT_TRACK_MOTIONS
    from capability_schema import DEFAULT_TRACK_TARGETS as DEFAULT_TRACK_TARGETS
    from capability_schema import DEFAULT_TRANSITIONS as DEFAULT_TRANSITIONS
    from capability_schema import EFFECT_KEYS as EFFECT_KEYS
    from capability_schema import MAX_CAPS_BYTES as MAX_CAPS_BYTES
    from capability_schema import MAX_DURATION_MS as MAX_DURATION_MS
    from capability_schema import MAX_EFFECTS as MAX_EFFECTS
    from capability_schema import MAX_PAYLOAD_BYTES as MAX_PAYLOAD_BYTES
    from capability_schema import MAX_SECONDARY_LENGTH as MAX_SECONDARY_LENGTH
    from capability_schema import MAX_SPEED_PCT as MAX_SPEED_PCT
    from capability_schema import MAX_TEXT_LENGTH as MAX_TEXT_LENGTH
    from capability_schema import MAX_TRACKS as MAX_TRACKS
    from capability_schema import MAX_VALUE_LENGTH as MAX_VALUE_LENGTH
    from capability_schema import MAX_WIDGET_BYTES as MAX_WIDGET_BYTES
    from capability_schema import MIN_DURATION_MS as MIN_DURATION_MS
    from capability_schema import MIN_SPEED_PCT as MIN_SPEED_PCT
    from capability_schema import RUNTIME_KEYS as RUNTIME_KEYS
    from capability_schema import SAFE_TEXT_RE as SAFE_TEXT_RE
    from capability_schema import TOKEN_RE as TOKEN_RE
    from capability_schema import TRACK_KEYS as TRACK_KEYS
    from capability_schema import TRANSITION_KEYS as TRANSITION_KEYS
    from capability_schema import WIDGET_SLOT_COUNT as WIDGET_SLOT_COUNT
    from capability_schema import WIDGET_TYPES as WIDGET_TYPES
    from capability_schema import WIRE_DELIMITERS as WIRE_DELIMITERS
    from capability_schema import WIRE_VERSION as WIRE_VERSION
    from capability_schema import AckParseError as AckParseError
    from capability_schema import AnimationValidationError as AnimationValidationError
    from capability_schema import CapabilityError as CapabilityError
    from capability_schema import _bounded_int
    from capability_schema import parse_v2_ack as parse_v2_ack
    from capability_schema import validate_duration_ms as validate_duration_ms
if TYPE_CHECKING or __package__:
    from .negotiation import fallback_capabilities as fallback_capabilities
    from .negotiation import normalize_capabilities as normalize_capabilities
else:
    from negotiation import fallback_capabilities as fallback_capabilities
    from negotiation import normalize_capabilities as normalize_capabilities


def caps_supports_state_wire(caps: Mapping[str, object], negotiated: bool) -> bool:
    if not negotiated:
        return False
    if _bounded_int(caps.get("schema_version"), 0, 0, CAPS_SCHEMA_VERSION) < CAPS_SCHEMA_VERSION:
        return False
    return caps.get("state_wire_enabled", True) is True


def caps_supports_widgets(caps: Mapping[str, object], negotiated: bool) -> bool:
    if not negotiated:
        return False
    if _bounded_int(caps.get("schema_version"), 0, 0, CAPS_SCHEMA_VERSION) < CAPS_SCHEMA_VERSION:
        return False
    if caps.get("widgets_supported") is True:
        return True
    features = set(token_list(caps.get("features")))
    return bool(features & {"widgets_v2", "panel_widgets"})


def caps_has_animation(caps: Mapping[str, object], token: str) -> bool:
    return token in token_list(caps.get("animations"))


def animation_default_duration(caps: Mapping[str, object], animation: str) -> int:
    durations = caps.get("animation_durations")
    if isinstance(durations, Mapping):
        value = durations.get(animation)
        if isinstance(value, int) and MIN_DURATION_MS <= value <= MAX_DURATION_MS:
            return value
    default = caps.get("default_duration_ms", DEFAULT_DURATION_MS)
    if isinstance(default, int) and MIN_DURATION_MS <= default <= MAX_DURATION_MS:
        return default
    return DEFAULT_DURATION_MS


def select_animation(action: str, emotion: str, caps: Mapping[str, object]) -> str:
    animations = token_list(caps.get("animations"))
    if action and action != "auto" and action in animations:
        return action
    if emotion and emotion in animations:
        return emotion
    if "idle" in animations:
        return "idle"
    if "happy" in animations:
        return "happy"
    if animations:
        return str(animations[0])
    return "no_reaction" if caps.get("no_reaction", True) else "idle"


def runtime_duration_ms(state: Mapping[str, object], caps: Mapping[str, object]) -> int:
    duration = state.get("duration_ms")
    if isinstance(duration, int) and duration > 0:
        return duration
    animation = select_animation(str(state.get("action", "")), str(state.get("emotion", "")), caps)
    return animation_default_duration(caps, animation)


def compile_state_payload(state: Mapping[str, object], caps: Mapping[str, object]) -> str:
    return encode_normalized_state(normalize_runtime_state(state, caps), caps)


def encode_normalized_state(normalized: Mapping[str, Any], caps: Mapping[str, object]) -> str:
    if normalized.get("no_reaction"):
        raise AnimationValidationError({"state": "no_reaction_not_compilable"})
    intensity = int(normalized["intensity"])
    randomness = normalized.get("randomness")
    if randomness is not None:
        seed, variation = (
            (randomness, 10)
            if isinstance(randomness, int)
            else (randomness["seed"], randomness["variation"])
        )
        offset = ((seed * 1664525 + 1013904223) & 0xFFFFFFFF) % (2 * variation + 1)
        intensity = min(100, max(0, intensity + offset - variation))
    look = normalized["look"]
    face = normalized["face"]
    tracks = normalized["tracks"]
    bubble = normalized["bubble"]
    effects = normalized["effects"]
    transition = normalized["transition"]
    look_segment = ",".join(
        [look["hat"], look["glasses"], look["mouth_item"], look["fur"], look["build"], look["tail"]]
    )
    face_segment = ",".join(
        [face["eyes"], face["mouth"], face["ears"], face["gaze"], face["brows"]]
    )
    track_segments = [
        ":".join(
            [
                str(track["target"]),
                str(track["motion"]),
                str(track["repeat"]),
                str(track["speed"]),
                str(track["intensity"]),
                str(track["delay_ms"]),
                str(track["duration_ms"]),
            ]
        )
        for track in tracks
    ]
    tracks_segment = ";".join(track_segments) if track_segments else "-"
    tag = "bubble"
    if bubble is None:
        bubble_segment = "-"
    else:
        texts = [bubble[k] for k in ("text", "value", "secondary")]
        if any(not s.isascii() or s == "-" or any(c in "|,;:" for c in s) for s in texts):
            if "bubble_hex_v1" not in token_list(caps.get("features")):
                raise AnimationValidationError({"bubble": "requires_bubble_hex_v1"})
            texts = [s.encode().hex() for s in texts]
            tag = "bubblehex"
        bubble_segment = ",".join(
            [
                bubble["type"],
                bubble["style"],
                bubble["icon"] or "-",
                *(s or "-" for s in texts),
            ]
        )
    effect_segments = [
        ":".join([str(effect["type"]), str(effect["intensity"]), str(effect["duration_ms"])])
        for effect in effects
    ]
    effects_segment = ";".join(effect_segments) if effect_segments else "-"
    transition_segment = ",".join(
        [
            transition["enter"],
            transition["exit"],
            "1" if transition["restore_previous"] else "0",
        ]
    )
    payload = "|".join(
        [
            "v2",
            normalized["emotion"],
            normalized["action"],
            str(intensity),
            str(normalized["duration_ms"]),
            str(normalized["speed_pct"]),
            f"look:{look_segment}",
            f"face:{face_segment}",
            f"tracks:{tracks_segment}" if tracks_segment != "-" else "-",
            f"{tag}:{bubble_segment}" if bubble_segment != "-" else "-",
            f"effects:{effects_segment}" if effects_segment != "-" else "-",
            f"transition:{transition_segment}" if transition_segment != "-" else "-",
            str(normalized["priority"]),
            str(normalized["cooldown_ms"]),
        ]
    )
    max_bytes = _bounded_int(caps.get("max_payload_bytes"), MAX_PAYLOAD_BYTES, 0, MAX_PAYLOAD_BYTES)
    if len(payload.encode("utf-8")) > max_bytes:
        raise AnimationValidationError({"payload": "limit_exceeded"})
    if any(ord(ch) > 127 for ch in payload):
        raise AnimationValidationError({"payload": "invalid_payload"})
    return payload


def encode_react_text(text: object, caps: Mapping[str, object]) -> str:
    if not isinstance(text, str):
        return "-"
    cleaned = []
    for ch in text.strip():
        if ch.isascii() and (ch.isalnum() or ch in "._-"):
            cleaned.append(ch)
        elif ch == " " or ch in ("!", "?"):
            cleaned.append("_")
    encoded = "".join(cleaned)
    max_length = _bounded_int(caps.get("max_text_length"), MAX_TEXT_LENGTH, 0, MAX_TEXT_LENGTH)
    encoded = encoded[:max_length].strip("_")
    return encoded or "-"


def build_v2_react_path(state_or_reaction: Mapping[str, object], caps: Mapping[str, object]) -> str:
    runtime_keys = ("version", "face", "tracks", "bubble", "effects", "transition", "speed_pct")
    if any(key in state_or_reaction for key in runtime_keys):
        try:
            normalized = normalize_runtime_state(state_or_reaction, caps)
        except AnimationValidationError:
            normalized = None
    else:
        normalized = None
    if normalized is not None:
        if normalized.get("no_reaction"):
            return "/v2/react/no_reaction/0/0/100/-"
        animation = select_animation(str(normalized["action"]), str(normalized["emotion"]), caps)
        text = normalized.get("bubble", {}).get("text") if normalized.get("bubble") else None
        segments = [
            animation,
            str(normalized["intensity"]),
            str(normalized["duration_ms"]),
            str(normalized["speed_pct"]),
            encode_react_text(text, caps),
        ]
    else:
        action = str(state_or_reaction.get("action", "idle"))
        emotion = str(state_or_reaction.get("emotion", "neutral"))
        if action == "no_reaction" or state_or_reaction.get("no_reaction") is True:
            return "/v2/react/no_reaction/0/0/100/-"
        animation = select_animation(action, emotion, caps)
        intensity = _bounded_int(state_or_reaction.get("intensity"), 50, 0, 100)
        duration = _bounded_int(state_or_reaction.get("duration_ms"), 0, 0, MAX_DURATION_MS)
        segments = [
            animation,
            str(intensity),
            str(duration),
            "100",
            encode_react_text(state_or_reaction.get("text"), caps),
        ]
    return "/v2/react/" + "/".join(segments)
