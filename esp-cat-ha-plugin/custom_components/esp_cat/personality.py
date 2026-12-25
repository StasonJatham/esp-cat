from __future__ import annotations

import math
from collections.abc import Mapping
from datetime import datetime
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
ACTION_PREFERENCE = {
    "dance": "play",
    "jump": "play",
    "celebrate": "play",
    "sleep": "rest",
    "eat": "food",
    "drink": "food",
    "purr": "affection",
    "wave": "affection",
    "look": "curiosity",
}
DEFAULT_PREFERENCES = dict.fromkeys(ACTION_PREFERENCE.values(), 50.0)
DAYPARTS = ("night", "morning", "afternoon", "evening")
HABIT_CAP = 6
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
    return max(0.0, min(100.0, number))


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
        preferences: Mapping[str, object] | None = None,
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
        self.preferences = dict(DEFAULT_PREFERENCES)
        if isinstance(preferences, Mapping):
            for key, default in DEFAULT_PREFERENCES.items():
                self.preferences[key] = clamp_metric(preferences.get(key), default)
        self.learning = False
        self.habits: dict[str, int] = {}
        self._daypart = ""
        self.habit_week = 0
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
        state = cls(
            metrics if isinstance(metrics, Mapping) else None,
            preferences=data.get("preferences")
            if isinstance(data.get("preferences"), Mapping)
            else None,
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

        habits = data.get("habits")
        if isinstance(habits, Mapping):
            for part in DAYPARTS:
                for category in DEFAULT_PREFERENCES:
                    key = f"{part}_{category}"
                    score = habits.get(key)
                    if type(score) is int and 0 < score <= HABIT_CAP:
                        state.habits[key] = score
        state.habit_week = _safe_int(data.get("habit_week"))
        return state

    def advance_habits(self, now: datetime) -> None:
        if not self.learning:
            self.clear_habits()
            return
        self._daypart = DAYPARTS[now.hour // 6]
        week = (now.date().toordinal() - 1) // 7
        if not 0 < self.habit_week <= week:
            self.clear_habits()
        elif self.habit_week < week:
            elapsed = week - self.habit_week
            self.habits = {k: v - elapsed for k, v in self.habits.items() if v > elapsed}
        self.habit_week = week

    def learn(self, action: str, now: datetime, count: int = 1) -> None:
        category = ACTION_PREFERENCE.get(action)
        if self.learning and category and count > 0:
            self.advance_habits(now)
            key = f"{self._daypart}_{category}"
            self.habits[key] = min(HABIT_CAP, self.habits.get(key, 0) + count)

    def clear_habits(self) -> None:
        self.habits.clear()
        self.habit_week = 0

    def to_dict(self) -> dict[str, Any]:
        return {
            "version": PERSONALITY_VERSION,
            **({"habits": dict(self.habits), "habit_week": self.habit_week} if self.habits else {}),
            "preferences": dict(self.preferences),
            "metrics": dict(self.metrics),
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
            "learning": self.learning,
            "habits": dict(self.habits),
            "preferences": dict(self.preferences),
            "metrics": {name: round(self.metrics[name], 2) for name in METRIC_NAMES},
            "recent_actions": list(self.recent_actions),
            "recent_interactions": [dict(item) for item in self.recent_interactions],
            "last_updated": self.last_updated,
            "last_interaction": self.last_interaction,
            "environment": dict(self.environment),
        }

    def reset(self, now_ts: float = 0.0) -> None:
        self.preferences = dict(DEFAULT_PREFERENCES)
        self.metrics = dict(DEFAULT_METRICS)
        self.last_updated = now_ts if now_ts > 0 else 0.0
        self.last_interaction = 0.0
        self.clear_habits()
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
            self.metrics[name] = max(0.0, min(100.0, self.metrics[name]))

    def evolve(self, now_ts: float, facts: Mapping[str, object] | None = None) -> bool:
        if now_ts <= 0:
            return False
        if self.last_updated <= 0:
            self.last_updated = now_ts
            return False
        delta = now_ts - self.last_updated
        if delta < 1:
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
        old_energy = self.metrics["energy"]
        rate = (0.03 if night else -0.04) - 0.03 * meeting + 0.04 * (coffee - hot)
        self.metrics["energy"] += minutes * rate
        tired_minutes = minutes if old_energy < 35 else 0.0
        if rate:
            crossing = max(0.0, min(minutes, (35 - old_energy) / rate))
            tired_minutes = crossing if rate > 0 else minutes - crossing
        self.metrics["fatigue"] += minutes * 0.02 + tired_minutes * 0.03
        self.metrics["hunger"] += minutes * 0.08
        target = 55.0 + 8 * coffee - 3 * cold + 10 * (parcel or stock_up)
        self.metrics["happiness"] += (target - self.metrics["happiness"]) * -math.expm1(
            -0.01 * minutes
        )
        self.metrics["curiosity"] += minutes * (0.05 if active_events else -0.02)
        self.metrics["boredom"] += minutes * (0.05 if not active_events else -0.08)
        self.metrics["social_engagement"] -= minutes * 0.02
        if night:
            self.metrics["fatigue"] -= minutes * 0.06
            self.metrics["boredom"] += minutes * 0.02
        if meeting:
            self.metrics["social_engagement"] -= minutes * 0.04
            self.metrics["boredom"] += minutes * 0.03
        if coffee:
            self.metrics["hunger"] -= minutes * 0.2
        if cold:
            self.metrics["hunger"] += minutes * 0.04
        if hot:
            self.metrics["fatigue"] += minutes * 0.04
        if door or parcel or rain:
            self.metrics["curiosity"] += minutes * 0.1
            self.metrics["boredom"] -= minutes * 0.1
        if parcel or stock_up:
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

    def observe_pet(self, touches: int, meals: int, naps: int, now_ts: float) -> None:
        for _ in range(min(touches, MAX_RECENT)):
            self.observe_interaction("purr", "loved", now_ts)
        self.metrics["hunger"] -= 12 * max(0, min(100, meals))
        self.metrics["energy"] += 8 * max(0, min(100, naps))
        self.metrics["fatigue"] -= 4 * max(0, min(100, naps))
        self._clamp_all()

    def observe_interaction(
        self, action: str, emotion: str, now_ts: float, *, social: bool = True
    ) -> None:
        action_name = str(action)[:32]
        self.recent_actions.append(action_name)
        self.recent_actions = self.recent_actions[-MAX_RECENT:]
        self.mark_action_cooldown(action_name, now_ts)
        if not social:
            return
        preference = ACTION_PREFERENCE.get(action_name)
        if preference and not self.learning:
            for name, value in self.preferences.items():
                target = 100.0 if preference == name else 50.0
                self.preferences[name] = round(value + (target - value) * 0.02, 2)
        emotion_name = str(emotion)[:32]
        self.metrics["social_engagement"] += 8.0
        self.metrics["boredom"] -= 10.0
        self.metrics["happiness"] += EMOTION_HAPPINESS.get(emotion_name, 0.0)
        cost = ACTION_ENERGY_COST.get(action_name, 1.0)
        self.metrics["energy"] -= cost
        self.metrics["fatigue"] += max(0.0, cost)
        if action_name == "eat":
            self.metrics["hunger"] -= 12.0
        elif action_name == "drink":
            self.metrics["hunger"] -= 4.0
        elif action_name in ("sleep", "idle"):
            self.metrics["fatigue"] -= 4.0
        if action_name in ("look", "wave") or emotion_name == "curious":
            self.metrics["curiosity"] += 3.0
        self._clamp_all()
        self.last_interaction = now_ts if now_ts > 0 else self.last_interaction
        self.recent_interactions.append(
            {"action": action_name, "emotion": emotion_name, "ts": round(now_ts, 3)}
        )
        self.recent_interactions = self.recent_interactions[-MAX_RECENT:]

    def mark_action_cooldown(self, action: str, now_ts: float) -> None:
        self.action_cooldowns[str(action)[:32]] = now_ts
        if len(self.action_cooldowns) > 64:
            oldest = min(self.action_cooldowns, key=self.action_cooldowns.__getitem__)
            del self.action_cooldowns[oldest]

    def is_action_cooling(self, action: str, now_ts: float, cooldown_ms: int) -> bool:
        if cooldown_ms <= 0:
            return False
        last = self.action_cooldowns.get(str(action)[:32])
        if last is None:
            return False
        return (now_ts - last) * 1000 < cooldown_ms

    def recent_penalty(self, action: str) -> float:
        for distance, previous in enumerate(reversed(self.recent_actions)):
            if previous == action:
                return 1.0 / (1 << distance)
        return 0.0

    def idle_needs(self) -> tuple[int, int, int, int, int]:
        def adjusted(value: float, preference: str) -> int:
            bias = (self.preferences[preference] - 50) * 0.2
            if self.learning:
                bias += self.habits.get(f"{self._daypart}_{preference}", 0)
            return round(max(0.0, min(100.0, value + bias)))

        metrics = self.metrics
        return (
            adjusted(metrics["hunger"], "food"),
            adjusted(max(metrics["fatigue"], 100 - metrics["energy"]), "rest"),
            adjusted(metrics["happiness"], "affection"),
            adjusted(metrics["curiosity"], "curiosity"),
            adjusted(metrics["boredom"], "play"),
        )

    def prompt_summary(self) -> dict[str, Any]:
        return {
            "traits": list(PERSONALITY_TRAITS),
            "preferences": dict(self.preferences),
            "metrics": {name: round(self.metrics[name], 1) for name in METRIC_NAMES},
            "recent_actions": list(self.recent_actions[-6:]),
        }
