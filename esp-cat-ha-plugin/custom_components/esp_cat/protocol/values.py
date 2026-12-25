from __future__ import annotations

import math
from collections.abc import Mapping
from datetime import UTC, date, datetime
from typing import cast

from .schema import (
    DAY_STATES,
    MAX_HUMIDITY,
    MAX_SPEED,
    MAX_TEMP,
    RAIN_STATES,
    TRUTHY_STATES,
)


def parse_int(value: object) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, float):
        return int(value) if value.is_integer() else None
    if isinstance(value, str):
        text = value.strip()
        if not text:
            return None
        try:
            return int(text)
        except ValueError:
            return None
    return None


def parse_float(value: object) -> float | None:
    if value is None or isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        number = float(value)
    elif isinstance(value, str):
        text = value.strip()
        if not text or "/" in text or any(ch.isspace() for ch in text):
            return None
        try:
            number = float(text)
        except TypeError, ValueError:
            return None
    else:
        return None
    if not math.isfinite(number):
        return None
    return number


def truthy(value: object) -> bool:
    if isinstance(value, bool):
        return value
    if value is None:
        return False
    if isinstance(value, (int, float)):
        return value == 1
    return bool(str(value).strip().lower() in TRUTHY_STATES)


def is_rain(state: object) -> bool:
    return bool(state is not None and str(state).strip().lower() in RAIN_STATES)


def format_day(state: object) -> str:
    if state is not None and str(state).strip().lower() in DAY_STATES:
        return "above_horizon"
    return "below_horizon"


def _format_number(value: float) -> str:
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    if "." not in text:
        text += ".0"
    return text


def format_measure(value: object, max_value: float) -> str:
    number = parse_float(value)
    if number is None or number < 0 or number > max_value:
        return "unknown"
    text = _format_number(number)
    rounded = parse_float(text)

    if rounded is None or rounded > max_value:
        return "unknown"
    return text


def format_temp(value: object) -> str:
    return format_measure(value, MAX_TEMP)


def format_humidity(value: object) -> str:
    return format_measure(value, MAX_HUMIDITY)


def format_speed(value: object) -> str:
    return format_measure(value, MAX_SPEED)


def _snapshot_entry(snapshot: Mapping[str, object] | None, entity_id: str | None) -> object:
    if not entity_id or not isinstance(snapshot, Mapping):
        return None
    return snapshot.get(entity_id)


def snapshot_state(snapshot: Mapping[str, object] | None, entity_id: str | None) -> str:
    entry = _snapshot_entry(snapshot, entity_id)
    if entry is None:
        return "unknown"
    if isinstance(entry, Mapping):
        value = entry.get("state", entry.get("value", "unknown"))
    else:
        value = entry
    if value is None:
        return "unknown"
    return str(value)


def snapshot_attributes(
    snapshot: Mapping[str, object] | None, entity_id: str | None
) -> Mapping[str, object]:
    entry = _snapshot_entry(snapshot, entity_id)
    if isinstance(entry, Mapping):
        attrs = entry.get("attributes")
        if isinstance(attrs, Mapping):
            return cast("Mapping[str, object]", attrs)
    return {}


def as_datetime(value: object, now: datetime) -> datetime | None:
    if value is None:
        return None
    if isinstance(value, datetime):
        dt = value
        if dt.tzinfo is None and now.tzinfo is not None:
            dt = dt.replace(tzinfo=now.tzinfo)
        return dt
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        try:
            return datetime.fromtimestamp(float(value), tz=now.tzinfo or UTC)
        except OverflowError, OSError, ValueError:
            return None
    if isinstance(value, str):
        text = value.strip()
        if not text:
            return None
        if text.endswith("Z"):
            text = text[:-1] + "+00:00"
        try:
            dt = datetime.fromisoformat(text)
        except ValueError:
            return None
        if dt.tzinfo is None and now.tzinfo is not None:
            dt = dt.replace(tzinfo=now.tzinfo)
        return dt
    return None


def snapshot_datetime(
    snapshot: Mapping[str, object] | None, entity_id: str | None, key: str, now: datetime
) -> datetime | None:
    entry = _snapshot_entry(snapshot, entity_id)
    if not isinstance(entry, Mapping):
        return None
    return as_datetime(entry.get(key), now)


def local_date(dt: datetime, now: datetime) -> date:
    if now.tzinfo is not None:
        return dt.astimezone(now.tzinfo).date()
    return dt.date()
