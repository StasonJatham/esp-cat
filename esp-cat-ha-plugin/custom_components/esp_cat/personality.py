from __future__ import annotations

import math
from collections.abc import Mapping
from typing import Any

PERSONALITY_VERSION = 1
MAX_RECENT = 12
MAX_COOLDOWN_MS = 600000
METRIC_NAMES: tuple[str, ...] = (
    "energy",
    "hunger",
    "happiness",
    "curiosity",
    "fatigue",
    "boredom",
    "social_engagement",
)
DEFAULT_METRICS: dict[str, float] = {
    "energy": 70.0,
    "hunger": 30.0,
    "happiness": 65.0,
    "curiosity": 70.0,
    "fatigue": 25.0,
    "boredom": 30.0,
    "social_engagement": 55.0,
}
PERSONALITY_TRAITS: tuple[str, ...] = (
    "curious",
    "affectionate",
    "mischievous",
    "fluffy orange pixel cat",
)
ACTION_ENERGY_COST: dict[str, float] = {
    "dance": 6.0,
    "jump": 7.0,
    "celebrate": 7.0,
    "shiver": 5.0,
    "wave": 2.0,
    "eat": 2.0,
    "drink": 2.0,
    "look": 1.0,
    "purr": 1.0,
    "sleep": -8.0,
}
EMOTION_HAPPINESS: dict[str, float] = {
    "happy": 5.0,
    "excited": 6.0,
    "loved": 6.0,
    "curious": 3.0,
    "surprised": 2.0,
    "sad": -3.0,
    "angry": -2.0,
    "scared": -2.0,
    "cold": -1.0,
    "hungry": -1.0,
    "sleepy": 1.0,
    "neutral": 0.0,
}


def clamp_metric(value: object, default: float) -> float:
    if isinstance(value, bool):
        return default
    if isinstance(value, (int, float)):
        number = float(value)
    elif isinstance(value, str):
        try:
            number = float(value.strip())
        except ValueError:
            return default
    else:
        return default
    if not math.isfinite(number):
        return default
    return round(max(0.0, min(100.0, number)), 2)


def _safe_int(value: object, default: int = 0) -> int:
    if isinstance(value, bool):
        return default
    if isinstance(value, int):
        return value
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, str):
        try:
            number = float(value.strip())
        except ValueError:
            return default
        if number.is_integer():
            return int(number)
    return default


def _safe_float(value: object) -> float | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        number = float(value)
    elif isinstance(value, str):
        try:
            number = float(value.strip())
        except ValueError:
            return None
    else:
        return None
    if not math.isfinite(number):
        return None
    return number


class PersonalityState:
    def __init__(
        self,
        metrics: Mapping[str, object] | None = None,
        *,
        last_updated: float = 0.0,
        last_interaction: float = 0.0,
        recent_actions: list[str] | None = None,
        recent_interactions: list[object] | None = None,
        action_cooldowns: Mapping[str, float] | None = None,
        environment: Mapping[str, object] | None = None,
    ) -> None:
        self.metrics: dict[str, float] = dict(DEFAULT_METRICS)
        if isinstance(metrics, Mapping):
            for name in METRIC_NAMES:
                if name in metrics:
                    self.metrics[name] = clamp_metric(metrics[name], DEFAULT_METRICS[name])
        self.last_updated = last_updated if last_updated > 0 else 0.0
        self.last_interaction = last_interaction if last_interaction > 0 else 0.0
        self.recent_actions: list[str] = [
            str(item) for item in (recent_actions or []) if isinstance(item, str)
        ][-MAX_RECENT:]
        self.recent_interactions: list[dict[str, Any]] = []
        for item in (recent_interactions or [])[-MAX_RECENT:]:
            if not isinstance(item, Mapping):
                continue
            action = str(item.get("action", ""))[:32]
            emotion = str(item.get("emotion", ""))[:32]
            raw_timestamp = _safe_float(item.get("ts"))
            self.recent_interactions.append(
                {"action": action, "emotion": emotion, "ts": raw_timestamp or 0.0}
            )
        self.action_cooldowns: dict[str, float] = {}
        if isinstance(action_cooldowns, Mapping):
            for raw_key, raw_value in list(action_cooldowns.items())[:64]:
                cooldown_ts = _safe_float(raw_value)
                if cooldown_ts is not None and cooldown_ts >= 0:
                    self.action_cooldowns[str(raw_key)[:32]] = cooldown_ts
        self.environment: dict[str, Any] = {}
        if isinstance(environment, Mapping):
            for raw_key, reading in list(environment.items())[:32]:
                key = str(raw_key)[:32]
                if isinstance(reading, bool):
                    self.environment[key] = reading
                elif isinstance(reading, (int, float)) and math.isfinite(float(reading)):
                    self.environment[key] = round(float(reading), 2)
                elif isinstance(reading, str):
                    self.environment[key] = reading[:64]

    @classmethod
    def from_dict(cls, data: object) -> PersonalityState:
        if not isinstance(data, Mapping):
            return cls()
        if _safe_int(data.get("version"), PERSONALITY_VERSION) != PERSONALITY_VERSION:
            return cls()
        metrics = data.get("metrics")
        if not isinstance(metrics, Mapping):
            metrics = {name: data.get(name) for name in METRIC_NAMES if name in data}
        return cls(
            metrics if isinstance(metrics, Mapping) else None,
            last_updated=_safe_float(data.get("last_updated")) or 0.0,
            last_interaction=_safe_float(data.get("last_interaction")) or 0.0,
            recent_actions=data.get("recent_actions")
            if isinstance(data.get("recent_actions"), list)
            else [],
            recent_interactions=data.get("recent_interactions")
            if isinstance(data.get("recent_interactions"), list)
            else [],
            action_cooldowns=data.get("action_cooldowns")
            if isinstance(data.get("action_cooldowns"), Mapping)
            else None,
            environment=data.get("environment")
            if isinstance(data.get("environment"), Mapping)
            else None,
        )

    def to_dict(self) -> dict[str, Any]:
        return {
            "version": PERSONALITY_VERSION,
            "metrics": {name: round(self.metrics[name], 2) for name in METRIC_NAMES},
            "last_updated": round(self.last_updated, 3),
            "last_interaction": round(self.last_interaction, 3),
            "recent_actions": list(self.recent_actions[-MAX_RECENT:]),
            "recent_interactions": [dict(item) for item in self.recent_interactions[-MAX_RECENT:]],
            "action_cooldowns": {
                key: round(value, 3) for key, value in list(self.action_cooldowns.items())[-64:]
            },
            "environment": dict(self.environment),
        }

    def snapshot(self) -> dict[str, Any]:
        return {
            "metrics": {name: round(self.metrics[name], 2) for name in METRIC_NAMES},
            "recent_actions": list(self.recent_actions),
            "recent_interactions": [dict(item) for item in self.recent_interactions],
            "last_updated": self.last_updated,
            "last_interaction": self.last_interaction,
            "environment": dict(self.environment),
        }

    def reset(self, now_ts: float = 0.0) -> None:
        self.metrics = dict(DEFAULT_METRICS)
        self.last_updated = now_ts if now_ts > 0 else 0.0
        self.last_interaction = 0.0
        self.recent_actions.clear()
        self.recent_interactions.clear()
        self.action_cooldowns.clear()
        self.environment.clear()

    def override(self, values: Mapping[str, object], now_ts: float = 0.0) -> None:
        for name in METRIC_NAMES:
            if name in values and values[name] is not None:
                self.metrics[name] = clamp_metric(values[name], self.metrics[name])
        if now_ts > 0:
            self.last_updated = max(self.last_updated, now_ts)

    def _clamp_all(self) -> None:
        for name in METRIC_NAMES:
            self.metrics[name] = round(max(0.0, min(100.0, self.metrics[name])), 3)

    def evolve(self, now_ts: float, facts: Mapping[str, object] | None = None) -> bool:
        if now_ts <= 0:
            return False
        if self.last_updated <= 0:
            self.last_updated = now_ts
            return False
        delta = now_ts - self.last_updated
        if delta <= 0:
            return False
        minutes = min(delta, 86400.0) / 60.0
        self.last_updated = now_ts
        data = facts if isinstance(facts, Mapping) else {}
        night = bool(data.get("night"))
        meeting = bool(data.get("meeting"))
        coffee = bool(data.get("coffee_active"))
        cold = bool(data.get("cold"))
        hot = bool(data.get("hot"))
        door = bool(data.get("door_open"))
        parcel = bool(data.get("parcel"))
        rain = bool(data.get("rain"))
        guard = bool(data.get("guard"))
        stock_up = bool(data.get("stock_up"))
        active_events = any((meeting, door, parcel, rain, stock_up))
        self.metrics["energy"] += minutes * (-0.04 if not night else 0.03)
        self.metrics["hunger"] += minutes * 0.08
        self.metrics["happiness"] += (55.0 - self.metrics["happiness"]) * min(1.0, 0.01 * minutes)
        self.metrics["curiosity"] += (
            -0.02 if not active_events else 0.05 * min(1.0, minutes)
        ) * minutes
        self.metrics["fatigue"] += minutes * (0.05 if self.metrics["energy"] < 35 else 0.02)
        self.metrics["boredom"] += minutes * (0.05 if not active_events else -0.08)
        self.metrics["social_engagement"] -= minutes * 0.02
        if night:
            self.metrics["fatigue"] -= minutes * 0.06
            self.metrics["boredom"] += minutes * 0.02
        if meeting:
            self.metrics["energy"] -= minutes * 0.03
            self.metrics["social_engagement"] -= minutes * 0.04
            self.metrics["boredom"] += minutes * 0.03
        if coffee:
            self.metrics["hunger"] -= minutes * 0.2
            self.metrics["happiness"] += minutes * 0.08
            self.metrics["energy"] += minutes * 0.04
        if cold:
            self.metrics["happiness"] -= minutes * 0.03
            self.metrics["hunger"] += minutes * 0.04
        if hot:
            self.metrics["energy"] -= minutes * 0.04
            self.metrics["fatigue"] += minutes * 0.04
        if door or parcel or rain:
            self.metrics["curiosity"] += minutes * 0.1
            self.metrics["boredom"] -= minutes * 0.1
        if parcel or stock_up:
            self.metrics["happiness"] += minutes * 0.1
            self.metrics["social_engagement"] += minutes * 0.05
        if guard:
            self.metrics["social_engagement"] -= minutes * 0.06
            self.metrics["boredom"] += minutes * 0.05
        if data.get("user_interaction"):
            self.metrics["social_engagement"] += minutes * 0.2
        self._clamp_all()
        if self.environment != data or data:
            safe_env: dict[str, Any] = {}
            for key in (
                "meeting",
                "coffee_active",
                "coffee_kind",
                "cold",
                "hot",
                "temperature",
                "door_open",
                "parcel",
                "rain",
                "guard",
                "night",
                "stock_up",
            ):
                if key in data:
                    value = data[key]
                    if isinstance(value, (bool, int, float)):
                        safe_env[key] = value
                    elif isinstance(value, str):
                        safe_env[key] = value[:32]
            self.environment = safe_env
        return True

    def observe_interaction(self, action: str, emotion: str, now_ts: float) -> None:
        action_token = str(action)[:32]
        emotion_name = str(emotion)[:32]
        self.metrics["social_engagement"] += 8.0
        self.metrics["boredom"] -= 10.0
        self.metrics["happiness"] += EMOTION_HAPPINESS.get(emotion_name, 0.0)
        cost = ACTION_ENERGY_COST.get(action_token, 1.0)
        self.metrics["energy"] -= cost
        self.metrics["fatigue"] += max(0.0, cost)
        if action_token in ("eat",):
            self.metrics["hunger"] -= 12.0
        elif action_token in ("drink", "purr"):
            self.metrics["hunger"] -= 4.0
        elif action_token in ("sleep", "idle"):
            self.metrics["fatigue"] -= 4.0
        if action_token in ("look", "wave") or emotion_name == "curious":
            self.metrics["curiosity"] += 3.0
        self._clamp_all()
        self.last_interaction = now_ts if now_ts > 0 else self.last_interaction
        self.recent_actions.append(action_token)
        self.recent_actions = self.recent_actions[-MAX_RECENT:]
        self.recent_interactions.append(
            {"action": action_token, "emotion": emotion_name, "ts": round(now_ts, 3)}
        )
        self.recent_interactions = self.recent_interactions[-MAX_RECENT:]
        self.action_cooldowns[action_token] = now_ts
        if len(self.action_cooldowns) > 64:
            items = sorted(self.action_cooldowns.items(), key=lambda item: item[1])[-64:]
            self.action_cooldowns = dict(items)

    def mark_action_cooldown(self, action: str, now_ts: float) -> None:
        self.action_cooldowns[str(action)[:32]] = now_ts

    def is_action_cooling(self, action: str, now_ts: float, cooldown_ms: int) -> bool:
        if cooldown_ms <= 0:
            return False
        last = self.action_cooldowns.get(str(action)[:32])
        if last is None:
            return False
        return (now_ts - last) * 1000 < cooldown_ms

    def recent_penalty(self, action: str) -> float:
        if action not in self.recent_actions:
            return 0.0
        last_index = len(self.recent_actions) - 1 - self.recent_actions[::-1].index(action)
        distance = len(self.recent_actions) - last_index
        return min(1.0, 0.35 * distance)

    def prompt_summary(self) -> dict[str, Any]:
        return {
            "traits": list(PERSONALITY_TRAITS),
            "metrics": {name: round(self.metrics[name], 1) for name in METRIC_NAMES},
            "recent_actions": list(self.recent_actions[-6:]),
        }
