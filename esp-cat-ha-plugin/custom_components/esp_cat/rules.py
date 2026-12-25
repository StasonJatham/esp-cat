from __future__ import annotations

import json
import math
import re
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any, Final

if TYPE_CHECKING or __package__:
    from .reaction import (
        DEFAULT_REACTION,
        LOOK_DEFAULTS,
        LOOK_KEYS,
        ReactionValidationError,
        normalize_reaction,
        resolve_action,
    )
else:
    import importlib.util
    import sys
    from pathlib import Path

    _spec = importlib.util.spec_from_file_location(
        "_esp_cat_pure_reaction", Path(__file__).with_name("reaction.py")
    )
    if _spec is None or _spec.loader is None:
        raise ImportError("reaction module unavailable")
    _reaction_module = importlib.util.module_from_spec(_spec)
    sys.modules[_spec.name] = _reaction_module
    _spec.loader.exec_module(_reaction_module)
    globals().update(
        {
            name: getattr(_reaction_module, name)
            for name in (
                "DEFAULT_REACTION",
                "LOOK_DEFAULTS",
                "LOOK_KEYS",
                "ReactionValidationError",
                "normalize_reaction",
                "resolve_action",
            )
        }
    )

RULE_ID_RE: Final = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$")
ENTITY_ID_RE: Final = re.compile(r"^[a-z_]+\.[a-z0-9_]+$")
TRIGGER_TYPES: tuple[str, ...] = ("state", "event")
THRESHOLD_OPS: tuple[str, ...] = ("none", "above", "at_least", "below", "at_most", "equal")
CONDITION_OPS: tuple[str, ...] = (
    "none",
    "equal",
    "not_equal",
    "above",
    "at_least",
    "below",
    "at_most",
)
NUMERIC_OPS: tuple[str, ...] = ("above", "at_least", "below", "at_most", "equal")
CONDITION_NUMERIC_OPS: tuple[str, ...] = ("above", "at_least", "below", "at_most")
RULE_REACTION_FIELDS: tuple[str, ...] = (
    "emotion",
    "action",
    "animation",
    "intensity",
    "priority",
    "duration_ms",
    "cooldown_ms",
)
RULE_FIELDS: tuple[str, ...] = (
    "id",
    "name",
    "enabled",
    "trigger_type",
    "entity_id",
    "from_state",
    "to_state",
    "threshold_op",
    "threshold_value",
    "event_type",
    "event_data",
    "condition_entity",
    "condition_op",
    "condition_value",
    "emotion",
    "action",
    "animation",
    "intensity",
    "hat",
    "glasses",
    "mouth_item",
    "fur",
    "build",
    "tail",
    "priority",
    "duration_ms",
    "cooldown_ms",
)
RULE_DEFAULTS: dict[str, Any] = {
    "id": "",
    "name": "",
    "enabled": True,
    "trigger_type": "state",
    "entity_id": "",
    "from_state": "",
    "to_state": "",
    "threshold_op": "none",
    "threshold_value": "",
    "event_type": "",
    "event_data": {},
    "condition_entity": "",
    "condition_op": "none",
    "condition_value": "",
    "emotion": DEFAULT_REACTION["emotion"],
    "action": DEFAULT_REACTION["action"],
    "animation": "",
    "intensity": DEFAULT_REACTION["intensity"],
    "hat": LOOK_DEFAULTS["hat"],
    "glasses": LOOK_DEFAULTS["glasses"],
    "mouth_item": LOOK_DEFAULTS["mouth_item"],
    "fur": LOOK_DEFAULTS["fur"],
    "build": LOOK_DEFAULTS["build"],
    "tail": LOOK_DEFAULTS["tail"],
    "priority": DEFAULT_REACTION["priority"],
    "duration_ms": DEFAULT_REACTION["duration_ms"],
    "cooldown_ms": DEFAULT_REACTION["cooldown_ms"],
}


def parse_number(value: object) -> float | None:
    if value is None or isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        number = float(value)
    elif isinstance(value, str):
        text = value.strip()
        if not text or any(ch.isspace() for ch in text) or "/" in text:
            return None
        try:
            number = float(text)
        except ValueError:
            return None
    else:
        return None
    if not math.isfinite(number):
        return None
    return number


def _stringify_event_value(value: object) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return "null"
    if isinstance(value, str):
        return value.strip()
    if isinstance(value, (int, float)):
        return str(value)
    return json.dumps(value, sort_keys=True, separators=(",", ":"), default=str)


def parse_event_data(value: object) -> dict[str, str] | None:
    if value is None or value == "":
        return {}
    if isinstance(value, Mapping):
        parsed: dict[str, str] = {}
        for raw_key, raw_value in value.items():
            key = str(raw_key).strip()
            if not key:
                return None
            parsed[key] = _stringify_event_value(raw_value)
        return parsed
    if not isinstance(value, str):
        return None
    text = value.strip()
    if not text:
        return {}
    if text.startswith("{"):
        try:
            loaded = json.loads(text)
        except ValueError:
            return None
        if not isinstance(loaded, Mapping):
            return None
        return parse_event_data(loaded)
    parsed = {}
    for part in text.split(","):
        chunk = part.strip()
        if not chunk:
            continue
        if "=" not in chunk:
            return None
        key, raw_value = chunk.split("=", 1)
        key = key.strip()
        if not key:
            return None
        parsed[key] = raw_value.strip()
    return parsed


def format_event_data(value: object) -> str:
    parsed = parse_event_data(value)
    if not parsed:
        return ""
    return ", ".join(f"{key}={parsed[key]}" for key in sorted(parsed))


def _normalize_op(value: object, allowed: tuple[str, ...], default: str) -> str:
    if value is None or value == "":
        return default
    return str(value).strip().lower().replace("-", "_").replace(" ", "_")


def compare_numeric(value: object, op: str, threshold: object) -> bool:
    if op == "none":
        return True
    left = parse_number(value)
    right = parse_number(threshold)
    if left is None or right is None:
        return False
    if op == "above":
        return left > right
    if op == "at_least":
        return left >= right
    if op == "below":
        return left < right
    if op == "at_most":
        return left <= right
    if op == "equal":
        return math.isclose(left, right, rel_tol=1e-9, abs_tol=1e-9)
    return False


def state_trigger_matches(
    rule: Mapping[str, object], old_state: str | None, new_state: str | None
) -> bool:
    if new_state is None:
        return False
    from_state = str(rule.get("from_state") or "").strip().lower()
    to_state = str(rule.get("to_state") or "").strip().lower()
    previous = old_state.strip().lower() if old_state is not None else ""
    current = new_state.strip().lower()
    if from_state and previous != from_state:
        return False
    if to_state and current != to_state:
        return False
    op = str(rule.get("threshold_op") or "none")
    return op == "none" or compare_numeric(new_state, op, rule.get("threshold_value"))


def event_trigger_matches(
    rule: Mapping[str, object], event_type: str, event_data: Mapping[str, object]
) -> bool:
    if str(rule.get("event_type") or "").strip() != event_type:
        return False
    expected = rule.get("event_data")
    if not isinstance(expected, Mapping):
        return False
    for key, value in expected.items():
        if key not in event_data:
            return False
        if _stringify_event_value(event_data[key]) != str(value):
            return False
    return True


def condition_matches(rule: Mapping[str, object], state_value: str | None) -> bool:
    op = str(rule.get("condition_op") or "none")
    if op == "none":
        return True
    if state_value is None:
        return False
    if op == "equal":
        expected = str(rule.get("condition_value") or "").strip().lower()
        return state_value.strip().lower() == expected
    if op == "not_equal":
        expected = str(rule.get("condition_value") or "").strip().lower()
        return state_value.strip().lower() != expected
    if op in CONDITION_NUMERIC_OPS:
        return compare_numeric(state_value, op, rule.get("condition_value"))
    return False


def rule_trigger_matches(
    rule: Mapping[str, object],
    *,
    old_state: str | None = None,
    new_state: str | None = None,
    event_type: str | None = None,
    event_data: Mapping[str, object] | None = None,
) -> bool:
    trigger_type = str(rule.get("trigger_type") or "state")
    if trigger_type == "state":
        return state_trigger_matches(rule, old_state, new_state)
    if trigger_type == "event":
        return event_type is not None and event_trigger_matches(rule, event_type, event_data or {})
    return False


def rule_to_reaction(rule: Mapping[str, object]) -> dict[str, Any]:
    look = {key: rule.get(key, LOOK_DEFAULTS[key]) for key in LOOK_KEYS}
    return {
        "emotion": rule.get("emotion", DEFAULT_REACTION["emotion"]),
        "action": rule.get("action", DEFAULT_REACTION["action"]),
        "intensity": rule.get("intensity", DEFAULT_REACTION["intensity"]),
        "look": look,
        "priority": rule.get("priority", DEFAULT_REACTION["priority"]),
        "duration_ms": rule.get("duration_ms", DEFAULT_REACTION["duration_ms"]),
        "cooldown_ms": rule.get("cooldown_ms", DEFAULT_REACTION["cooldown_ms"]),
    }


def normalize_rule(raw: object, fallback_id: str = "") -> tuple[dict[str, Any], dict[str, str]]:
    errors: dict[str, str] = {}
    if not isinstance(raw, Mapping):
        return dict(RULE_DEFAULTS), {"rule": "invalid_rule"}
    for key in raw:
        if not isinstance(key, str) or key not in RULE_DEFAULTS:
            errors[str(key)] = "unknown_field"

    raw_id = raw.get("id", fallback_id)
    rule_id = str(raw_id).strip() if raw_id is not None else ""
    if not rule_id and fallback_id:
        rule_id = fallback_id.strip()
    if not RULE_ID_RE.fullmatch(rule_id):
        errors["id"] = "invalid_rule_id"
    raw_name = raw.get("name")
    name = str(raw_name).strip() if raw_name is not None else ""
    if not name:
        name = rule_id

    raw_enabled = raw.get("enabled", True)
    if isinstance(raw_enabled, bool):
        enabled = raw_enabled
    else:
        enabled = True
        errors["enabled"] = "invalid_enabled"

    trigger_type = _normalize_op(raw.get("trigger_type"), TRIGGER_TYPES, "state")
    if trigger_type not in TRIGGER_TYPES:
        errors["trigger_type"] = "invalid_trigger_type"
        trigger_type = "state"

    entity_id = str(raw.get("entity_id") or "").strip()
    from_state = str(raw.get("from_state") or "").strip()
    to_state = str(raw.get("to_state") or "").strip()
    threshold_op = _normalize_op(raw.get("threshold_op"), THRESHOLD_OPS, "none")
    if threshold_op not in THRESHOLD_OPS:
        errors["threshold_op"] = "invalid_threshold_op"
        threshold_op = "none"
    threshold_value = str(raw.get("threshold_value") or "").strip()
    event_type = str(raw.get("event_type") or "").strip()
    parsed_event_data = parse_event_data(raw.get("event_data"))
    if parsed_event_data is None:
        errors["event_data"] = "invalid_event_data"
        parsed_event_data = {}
    if trigger_type == "state":
        if not entity_id or not ENTITY_ID_RE.fullmatch(entity_id):
            errors["entity_id"] = "invalid_entity"
        if threshold_op != "none" and parse_number(threshold_value) is None:
            errors["threshold_value"] = "invalid_threshold_value"
    else:
        if not event_type:
            errors["event_type"] = "invalid_event_type"
        if entity_id and not ENTITY_ID_RE.fullmatch(entity_id):
            errors["entity_id"] = "invalid_entity"

    condition_entity = str(raw.get("condition_entity") or "").strip()
    condition_op = _normalize_op(raw.get("condition_op"), CONDITION_OPS, "none")
    if condition_op not in CONDITION_OPS:
        errors["condition_op"] = "invalid_condition_op"
        condition_op = "none"
    condition_value = str(raw.get("condition_value") or "").strip()
    if condition_entity and not ENTITY_ID_RE.fullmatch(condition_entity):
        errors["condition_entity"] = "invalid_entity"
    if condition_op != "none":
        if not condition_entity:
            errors["condition_entity"] = "invalid_entity"
        if not condition_value or (
            condition_op in CONDITION_NUMERIC_OPS and parse_number(condition_value) is None
        ):
            errors["condition_value"] = "invalid_condition_value"

    reaction_input: dict[str, Any] = {}
    for field in ("emotion", "action", "intensity", "priority", "duration_ms", "cooldown_ms"):
        value = raw.get(field)
        if value is not None and value != "":
            reaction_input[field] = value
    animation = raw.get("animation")
    if animation is not None and animation != "":
        reaction_input["animation"] = animation
    look_input: dict[str, Any] = {}
    for key in LOOK_KEYS:
        value = raw.get(key)
        if value is not None and value != "":
            look_input[key] = value
    if look_input:
        reaction_input["look"] = look_input
    normalized_reaction: dict[str, Any] | None = None
    try:
        normalized_reaction = normalize_reaction(reaction_input)
    except ReactionValidationError as err:
        errors.update(err.errors)

    rule: dict[str, Any] = {
        "id": rule_id,
        "name": name,
        "enabled": enabled,
        "trigger_type": trigger_type,
        "entity_id": entity_id,
        "from_state": from_state,
        "to_state": to_state,
        "threshold_op": threshold_op,
        "threshold_value": threshold_value,
        "event_type": event_type,
        "event_data": parsed_event_data,
        "condition_entity": condition_entity,
        "condition_op": condition_op,
        "condition_value": condition_value,
    }
    if normalized_reaction is not None:
        reaction = normalized_reaction
        rule["emotion"] = reaction["emotion"]
        rule["action"] = reaction["action"]
        rule["intensity"] = reaction["intensity"]
        for key in LOOK_KEYS:
            rule[key] = reaction["look"][key]
        rule["priority"] = reaction["priority"]
        rule["duration_ms"] = reaction["duration_ms"]
        rule["cooldown_ms"] = reaction["cooldown_ms"]
        resolved_animation = (
            resolve_action(animation) if animation is not None and animation != "" else None
        )
        rule["animation"] = resolved_animation or ""
    else:
        for field in RULE_REACTION_FIELDS:
            if field == "animation":
                continue
            rule[field] = RULE_DEFAULTS[field]
        for key in LOOK_KEYS:
            rule[key] = RULE_DEFAULTS[key]
        rule["animation"] = str(animation).strip() if animation else ""
    return rule, errors


class RuleCooldowns:
    def __init__(self) -> None:
        self._last_fired: dict[str, float] = {}

    def is_cooling(self, rule_id: str, now: float, cooldown_ms: int) -> bool:
        if cooldown_ms <= 0:
            return False
        last = self._last_fired.get(rule_id)
        if last is None:
            return False
        return (now - last) * 1000 < cooldown_ms

    def mark_fired(self, rule_id: str, now: float) -> None:
        self._last_fired[rule_id] = now

    def reset(self) -> None:
        self._last_fired.clear()


MAX_PENDING_RULES: Final = 8


class RuleQueue:
    def __init__(self) -> None:
        self._pending: dict[str, Mapping[str, object]] = {}
        self._active: str | None = None
        self._cooldowns = RuleCooldowns()

    @staticmethod
    def _priority(rule: Mapping[str, object]) -> int:
        value = rule.get("priority")
        return value if isinstance(value, int) else int(DEFAULT_REACTION["priority"])

    def offer(self, rule: Mapping[str, object], now: float) -> bool:
        key = str(rule["id"])
        cooldown = rule.get("cooldown_ms")
        if key == self._active or key in self._pending:
            return False
        if isinstance(cooldown, int) and self._cooldowns.is_cooling(key, now, cooldown):
            return False
        if len(self._pending) >= MAX_PENDING_RULES:
            last = min(reversed(self._pending), key=lambda k: self._priority(self._pending[k]))
            if self._priority(rule) <= self._priority(self._pending[last]):
                return False
            del self._pending[last]
        self._pending[key] = rule
        return True

    def take(self, now: float) -> Mapping[str, object] | None:
        if not self._pending:
            self._active = None
            return None
        self._active = max(self._pending, key=lambda k: self._priority(self._pending[k]))
        rule = self._pending.pop(self._active)
        if rule.get("cooldown_ms"):
            self._cooldowns.mark_fired(self._active, now)
        return rule

    def clear(self) -> None:
        self._pending.clear()
        self._active = None
