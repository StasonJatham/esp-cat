from __future__ import annotations

import json
import re
from collections.abc import Mapping
from typing import Any

CAPS_SCHEMA_VERSION = 2
WIRE_VERSION = 2
MAX_CAPS_BYTES = 16384
MAX_TRACKS = 8
MAX_EFFECTS = 4
MAX_TEXT_LENGTH = 24
MAX_VALUE_LENGTH = 16
MAX_SECONDARY_LENGTH = 16
MAX_PAYLOAD_BYTES = 1024
MAX_WIDGET_BYTES = 512
WIDGET_TYPES = ("clock", "calendar", "room_status", "pet", "meeting", "sensor")
WIDGET_SLOT_COUNT = 9
MIN_DURATION_MS = 100
MAX_DURATION_MS = 600000
MIN_SPEED_PCT = 25
MAX_SPEED_PCT = 200
DEFAULT_DURATION_MS = 3000
TOKEN_RE = re.compile(r"^[a-z0-9][a-z0-9_.-]*$")
SAFE_TEXT_RE = re.compile(r"^[A-Za-z0-9 ._+%:/!?'-]*$")
WIRE_DELIMITERS = frozenset("|,;")

DEFAULT_FACE_TOKENS: dict[str, tuple[str, ...]] = {
    "eyes": ("open", "happy", "wide", "closed", "sad", "half", "cold", "angry", "money"),
    "mouth": ("neutral", "smile", "open", "chew", "sip", "frown", "grin"),
    "ears": ("pointed", "folded", "tufted", "upright", "lowered", "twitch", "flat"),
    "gaze": (
        "center",
        "left",
        "right",
        "up",
        "down",
        "up_left",
        "up_right",
        "down_left",
        "down_right",
    ),
    "brows": ("neutral", "raised", "furrowed", "soft", "worried"),
}
DEFAULT_FACE: dict[str, str] = {
    "eyes": "open",
    "mouth": "neutral",
    "ears": "pointed",
    "gaze": "center",
    "brows": "neutral",
}
DEFAULT_TRACK_TARGETS: tuple[str, ...] = (
    "body",
    "head",
    "paw_left",
    "paw_right",
    "hind_left",
    "hind_right",
    "tail",
    "ears",
    "eyes",
    "mouth",
    "whiskers",
    "fur",
    "hat",
    "glasses",
    "neck",
    "item_mouth",
    "item_paw_left",
    "item_paw_right",
    "prop",
    "effect",
    "bubble",
)
DEFAULT_TRACK_MOTIONS: tuple[str, ...] = (
    "bounce",
    "wave",
    "wag",
    "nod",
    "shake",
    "tilt",
    "blink",
    "sway",
    "stretch",
    "hop",
    "wiggle",
    "wrap",
    "look",
    "purr",
)
DEFAULT_BUBBLE_TOKENS: dict[str, tuple[str, ...]] = {
    "type": ("thought", "speech", "quote"),
    "style": ("pixel",),
    "icon": (
        "stock_up",
        "stock_down",
        "heart",
        "rain",
        "cloud",
        "coffee",
        "cup",
        "question",
        "exclamation",
        "zzz",
        "sparkle",
        "mug",
        "fish",
        "note",
        "none",
    ),
}
DEFAULT_EFFECTS: tuple[str, ...] = (
    "coin_rain",
    "sparkle",
    "hearts",
    "rain_drops",
    "speed_lines",
    "zzz",
    "confetti",
    "steam",
    "shiver_lines",
    "blush",
    "sweat",
    "note",
)
DEFAULT_TRANSITIONS: dict[str, tuple[str, ...]] = {
    "enter": ("none", "cut", "fade", "pop_in", "slide_in"),
    "exit": ("none", "cut", "fade", "settle", "slide_out"),
}
DEFAULT_ANIMATIONS: tuple[str, ...] = (
    "pilot",
    "sweetheart",
    "magic",
    "artist",
    "patisserie",
    "relaxed",
    "bashful",
    "proud",
    "idle",
    "happy",
    "curious",
    "loved",
    "surprised",
    "sad",
    "sleepy",
    "eat",
    "drink",
    "wave",
    "dance",
    "jump",
    "look",
    "purr",
    "shiver",
    "celebrate",
    "crown_happy_dance",
    "sleepy_espresso",
    "laptop",
    "meeting",
    "sleeping",
    "stock",
    "espresso",
    "latte",
    "no_reaction",
)
DEFAULT_ANIMATION_DURATIONS: dict[str, int] = {
    "happy": 2500,
    "dance": 4000,
    "celebrate": 8500,
    "idle": 3000,
}
RUNTIME_KEYS: tuple[str, ...] = (
    "version",
    "no_reaction",
    "reason",
    "emotion",
    "action",
    "animation",
    "intensity",
    "duration_ms",
    "speed_pct",
    "look",
    "face",
    "tracks",
    "bubble",
    "effects",
    "transition",
    "priority",
    "interrupt",
    "cooldown_ms",
    "randomness",
    "text",
)
TRACK_KEYS: tuple[str, ...] = (
    "target",
    "motion",
    "repeat",
    "speed",
    "intensity",
    "delay_ms",
    "duration_ms",
)
BUBBLE_KEYS: tuple[str, ...] = ("type", "style", "icon", "text", "value", "secondary")
EFFECT_KEYS: tuple[str, ...] = ("type", "intensity", "duration_ms")
TRANSITION_KEYS: tuple[str, ...] = ("enter", "exit", "restore_previous")


class CapabilityError(ValueError):
    pass


class AnimationValidationError(ValueError):
    def __init__(self, errors: dict[str, str]) -> None:
        self.errors = errors
        super().__init__("; ".join(f"{key}: {value}" for key, value in errors.items()))


class AckParseError(ValueError):
    pass


def _tokens(value: object) -> list[str] | None:
    if value is None:
        return None
    if isinstance(value, str):
        token = value.strip().lower()
        return [token] if token else None
    if isinstance(value, Mapping):
        result: list[str] = []
        for raw_key, raw_item in value.items():
            if isinstance(raw_item, Mapping):
                name = raw_item.get("token", raw_item.get("name", raw_item.get("id", raw_key)))
                result.append(str(name).strip().lower())
            elif raw_item is not False:
                result.append(str(raw_key).strip().lower())
        return [token for token in result if token]
    if isinstance(value, (list, tuple)):
        result = []
        for item in value:
            if isinstance(item, str):
                token = item.strip().lower()
                if token:
                    result.append(token)
            elif isinstance(item, Mapping):
                name = item.get("token", item.get("name", item.get("id", item.get("action"))))
                if isinstance(name, str) and name.strip():
                    result.append(name.strip().lower())
        return result
    return None


def _unique(tokens: list[str] | tuple[str, ...]) -> tuple[str, ...]:
    return tuple(dict.fromkeys(token for token in tokens if isinstance(token, str) and token))


def _parse_int(value: object) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, str):
        text = value.strip()
        if text and text.isascii() and text.isdecimal():
            digits = text.lstrip("0") or "0"
            if len(digits) <= 10:
                return int(digits)
    return None


def _bounded_int(value: object, default: int, low: int, high: int) -> int:
    number = _parse_int(value)
    if number is None:
        return default
    return max(low, min(high, number))


def _unique_int(values: list[int]) -> tuple[int, ...]:
    return tuple(dict.fromkeys(values))


def validate_duration_ms(
    value: object, caps: Mapping[str, object], field: str, errors: dict[str, str]
) -> int:
    if value is None:
        return 0
    number = _parse_int(value)
    if number is None or number == 0:
        if number == 0:
            return 0
        errors[field] = "invalid_duration_ms"
        return 0
    low = _bounded_int(
        caps.get("min_duration_ms"), MIN_DURATION_MS, MIN_DURATION_MS, MAX_DURATION_MS
    )
    high = _bounded_int(caps.get("max_duration_ms"), MAX_DURATION_MS, 0, MAX_DURATION_MS)
    if number < low or number > high:
        errors[field] = "invalid_duration_ms"
        return 0
    return number


def parse_v2_ack(status: int, body: str) -> dict[str, Any]:
    result: dict[str, Any] = {
        "status": status,
        "received": True,
        "accepted": None,
        "played": None,
        "reason": "received",
        "outcome": "received",
        "animation": None,
        "version": None,
    }
    text = body.strip()
    if not text:
        if status in (200, 204):
            return result
        raise AckParseError("empty_ack")
    try:
        parsed = json.loads(text)
    except ValueError as err:
        raise AckParseError("invalid_ack_json") from err
    if not isinstance(parsed, Mapping):
        raise AckParseError("invalid_ack")
    for key in ("received", "accepted", "played"):
        value = parsed.get(key)
        if value is not None and not isinstance(value, bool):
            raise AckParseError(f"invalid_{key}")
        result[key] = value if isinstance(value, bool) else None
    reason = parsed.get("reason")
    if isinstance(reason, str) and reason.strip():
        token = reason.strip().lower()
        if not TOKEN_RE.fullmatch(token) or len(token) > 48:
            raise AckParseError("invalid_reason")
        result["reason"] = token
    animation = parsed.get("animation")
    if status == 409 and result["accepted"] is False and animation == "-":
        animation = None
    if isinstance(animation, str) and animation.strip():
        token = animation.strip().lower()
        if not TOKEN_RE.fullmatch(token) or len(token) > 64:
            raise AckParseError("invalid_animation")
        result["animation"] = token
    version = parsed.get("version")
    if version is not None:
        number = _parse_int(version)
        if number is None:
            raise AckParseError("invalid_version")
        result["version"] = number
    if result["received"] is None:
        result["received"] = True
    reason_code = str(result["reason"])
    accepted, played = result["accepted"], result["played"]
    if not result["received"] or (played and not accepted):
        raise AckParseError("inconsistent_ack")
    if status == 409:
        if accepted is not False or reason_code in (
            "started",
            "played",
            "accepted",
            "queued",
            "suppressed",
            "no_reaction",
        ):
            raise AckParseError("inconsistent_ack")
    elif status != 200:
        raise AckParseError("invalid_ack_status")
    elif reason_code != "received":
        expected = {
            "started": (True, True),
            "played": (True, True),
            "queued": (True, False),
            "accepted": (True, False),
            "suppressed": (True, False),
            "no_reaction": (False, False),
        }
        if expected.get(reason_code) != (accepted, played):
            raise AckParseError("inconsistent_ack")
    elif accepted is False:
        raise AckParseError("inconsistent_ack")
    if reason_code == "no_reaction":
        result["outcome"] = "no_reaction"
    elif result["accepted"] is False:
        result["outcome"] = "rejected"
    elif result["accepted"] is True and result["played"] is True:
        result["outcome"] = "played"
    elif result["accepted"] is True:
        result["outcome"] = "suppressed" if reason_code == "suppressed" else "accepted"
    elif status == 200 and result["received"] is True:
        result["outcome"] = "received"
    return result
