from __future__ import annotations

import re
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .capabilities import (
        AnimationValidationError,
        encode_normalized_state,
        normalize_runtime_state,
        runtime_duration_ms,
    )
else:
    from capabilities import (
        AnimationValidationError,
        encode_normalized_state,
        normalize_runtime_state,
        runtime_duration_ms,
    )

MAX_STEPS = 5
MAX_STEP_MS = 10_000
MAX_STORY_MS = 30_000


def normalize_sequence(raw: object, caps: Mapping[str, object]) -> list[dict[str, Any]]:
    if not isinstance(raw, list) or not 2 <= len(raw) <= MAX_STEPS:
        raise AnimationValidationError({"sequence": "expected_two_to_five_steps"})
    steps = []
    total = 0
    for index, item in enumerate(raw):
        key = f"sequence.{index}"
        if not isinstance(item, Mapping) or not (item.get("action") or item.get("animation")):
            raise AnimationValidationError({key: "action_required"})
        try:
            state = normalize_runtime_state(item, caps)
            encode_normalized_state(state, caps)
        except AnimationValidationError as err:
            raise AnimationValidationError(
                {f"{key}.{k}": v for k, v in err.errors.items()}
            ) from err
        duration = runtime_duration_ms(state, caps)
        if not 100 <= duration <= MAX_STEP_MS:
            raise AnimationValidationError({key: "invalid_step_duration"})
        total += duration
        if total > MAX_STORY_MS:
            raise AnimationValidationError({"sequence": "story_too_long"})
        steps.append(state)
    return steps


_COUNTS = {
    "two": 2,
    "zwei": 2,
    "three": 3,
    "drei": 3,
    "four": 4,
    "vier": 4,
    "five": 5,
    "fünf": 5,
    "fuenf": 5,
    "six": 6,
    "sechs": 6,
}
_COUNT = re.compile(
    r"\b(\d+|" + "|".join(_COUNTS) + r")[\s-]+"
    r"(?:(?:kurz\w*|klein\w*|aufeinanderfolgend\w*|verschieden\w*|short|different|consecutive)\s+){0,3}"
    r"(?:schritt(?:e|en)?|szenen?|aktionen|animationen|steps?|scenes?|beats?|actions?|animations?)\b"
)


def requested_steps(value: object) -> int | None:
    if not isinstance(value, str):
        return None
    text = value.casefold()
    for match in _COUNT.finditer(text):
        if (
            text[: match.start()]
            .rstrip()
            .endswith(
                ("bis zu", "höchstens", "mindestens", "maximal", "at most", "at least", "up to")
            )
        ):
            continue
        token = match[1]
        number = int(token) if token.isdecimal() else _COUNTS[token]
        if not 2 <= number <= MAX_STEPS:
            raise ValueError("invalid_step_count")
        return number
    return None
