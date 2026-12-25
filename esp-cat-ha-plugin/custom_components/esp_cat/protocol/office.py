from __future__ import annotations

from collections import deque
from collections.abc import Mapping
from datetime import datetime
from typing import Any

from .schema import EXTRA_IDLE, MAX_TEMP
from .values import as_datetime, parse_float, snapshot_attributes, snapshot_state, truthy


def present(state: str) -> bool:
    return state == "present" or truthy(state)


class OfficeHistory:
    def __init__(self) -> None:
        self.samples: deque[tuple[float, float | None]] = deque(maxlen=1442)
        self.start = 0.0
        self.first: float | None = None
        self.seconds = 0.0
        self.since: float | None = None
        self.stable: dict[str, tuple[float, str]] = {}

    def rollover(self, now: datetime) -> None:
        midnight = now.replace(hour=0, minute=0, second=0, microsecond=0).timestamp()
        if midnight != self.start:
            self.start = midnight
            self.seconds = 0
            self.since = midnight if self.since is not None else None
            self.first = self.since

    def record(self, mode: str, now: datetime, value: str) -> None:
        stamp = now.timestamp()
        if mode == "climate_trend":
            if self.samples and int(self.samples[-1][0] // 30) == int(stamp // 30):
                self.samples.pop()
            temperature = parse_float(value)
            if temperature is not None and abs(temperature) > MAX_TEMP:
                temperature = None
            self.samples.append((stamp, temperature))
        elif mode == "office_time":
            self.rollover(now)
            if self.since is not None:
                self.seconds += max(0, stamp - self.since)
            self.since = stamp if present(value) else None
            if self.first is None:
                self.first = self.since

    def trend(self, stamp: float) -> str:
        cursor = stamp - 12 * 3600
        changes = iter(self.samples)
        entry = next(changes, None)
        current = None
        while entry and entry[0] <= cursor:
            current = entry[1]
            entry = next(changes, None)
        if current is None:
            return ""
        initial = current
        points: list[float] = []
        for hour in range(11, -1, -1):
            end = stamp - hour * 3600
            area = duration = 0.0
            while cursor < end:
                until = min(end, entry[0]) if entry else end
                if current is not None:
                    area += current * (until - cursor)
                    duration += until - cursor
                cursor = until
                if entry and entry[0] == cursor:
                    current = entry[1]
                    entry = next(changes, None)
            if not duration:
                return ""
            points.append(area / duration)
        if current is None:
            return ""
        low = min(points)
        span = max(max(points) - low, 0.01)
        bars = "".join(str(round(9 * (v - low) / span)) for v in points)
        return f",T0,{current - initial:.2f},{bars},"

    def status(self, now: float, key: str, value: str) -> str:
        if value in ("unclear", "unknown", "unavailable"):
            t, prev = self.stable.get(key, (0, ""))
            return prev if 0 <= now - t <= 30 else ""
        self.stable[key] = (now, value)
        return value


def office_segment(
    mode: str,
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    history: OfficeHistory,
) -> str:
    sources = [cfg[k] for k in EXTRA_IDLE[mode]]
    states = [snapshot_state(snapshot, s) for s in sources]
    stamp = now.timestamp()
    if mode == "office_time":
        history.rollover(now)
        seconds = history.seconds + (stamp - history.since if history.since is not None else 0)
        first = (
            datetime.fromtimestamp(history.first, now.tzinfo).strftime("%H:%M")
            if history.first is not None
            else "--:--"
        )
        h, m = divmod(round(seconds / 60), 60)
        return f",H0,{h}h_{m:02}_Min.,{first},"
    if mode == "climate_trend":
        return history.trend(stamp)
    if mode == "office_status":
        room, ears = (history.status(stamp, k, v) for k, v in zip(sources, states, strict=True))
        if room in ("off", "empty", "away", "not_home"):
            return ",A0,Frei,B~ro_verlassen,"
        if not present(room):
            return ""
        if ears in ("without", "off", "false", "0"):
            return ",A1,Anwesend,Ohne_KopfhQrer,"
        if ears in ("with", "on", "true", "1", "wearing"):
            return ",A2,Anwesend,Mit_KopfhQrer,"
        return ",A3,Anwesend,Erkennung_pausiert,"
    numbers = []
    for source, value in zip(sources, states, strict=True):
        if mode == "forecast" and source == sources[-1]:
            break
        unit = str(snapshot_attributes(snapshot, source).get("unit_of_measurement", "")).lower()
        x = parse_float(value)
        if x is None or x < 0:
            return ""
        if unit in ("kw", "kwh"):
            x *= 1000
        elif unit == "min":
            x *= 60
        if x > 999999:
            return ""
        numbers.append(x)
    if mode == "forecast":
        peak = as_datetime(states[-1], now)
        if not peak or len(numbers) != 2:
            return ""
        return f",F0,{round(numbers[0])},{round(numbers[1])}_{peak.astimezone(now.tzinfo):%H:%M},"
    if mode == "workstation":
        pc, rack = map(round, numbers)
        scale = max(1, pc, rack)
        return f",R{round(9 * pc / scale)},{pc},{rack}_{round(9 * rack / scale)},"
    a, b, c = numbers
    if mode == "ups":
        if max(b, c) > 100:
            return ""
        return f",U{round(b * 0.09)},{round(a) // 60}:{round(a) % 60:02},{round(b)}_{round(c)},"
    if a > 100:
        return ""
    return f",E{round(a * 0.09)},{a:.1f},{round(b)}_{round(c)},"
