from __future__ import annotations

from collections.abc import Mapping
from datetime import datetime

from .office import OfficeHistory
from .schema import (
    COFFEE_KIND_COFFEE,
    COFFEE_KINDS,
    COFFEE_SIGNAL_LETTERS,
    LAST_SESSION_MAX_AGE,
    MAX_TOTAL_MINUTES,
)
from .values import parse_float


def normalize_coffee_kind(value: object) -> str:
    if isinstance(value, str):
        kind = value.strip().lower()
        if kind in COFFEE_KINDS:
            return kind
    return COFFEE_KIND_COFFEE


class PanelTimers:
    VERSION = 1

    @property
    def next_slide(self) -> float:
        return self.bulletin_until or self.slide_until

    def __init__(
        self,
        meeting_start: float | None = None,
        total_seconds: float = 0.0,
        day: str | None = None,
        last_session: Mapping[str, float] | None = None,
        coffee_made_at: float = 0.0,
        coffee_kind: str = COFFEE_KIND_COFFEE,
    ) -> None:
        self.speech = ""
        self.vacuum = False
        self.bulletin = ""
        self.bulletin_until = 0.0
        self.slide_index = 0
        self.slide_until = 0.0
        self.slide_name = ""
        self.office = OfficeHistory()
        self.idle_events: dict[str, tuple[str, float, float]] = {}
        self.meeting_start = meeting_start
        self.total_seconds = total_seconds
        self.day = day
        self.last_session: dict[str, float] | None = (
            dict(last_session) if last_session is not None else None
        )
        self.coffee_made_at = coffee_made_at
        self.coffee_kind = normalize_coffee_kind(coffee_kind)

    def _rollover(self, now: datetime) -> None:
        today = now.date().isoformat()
        if self.day != today:
            self.day = today
            self.total_seconds = 0

    def update_meeting(self, active: bool, now_datetime: datetime) -> None:
        now = now_datetime
        self._rollover(now)
        now_ts = now.timestamp()
        if active:
            if self.meeting_start is None:
                self.meeting_start = now_ts
            return
        if self.meeting_start is None:
            return
        start = self.meeting_start
        end = max(start, now_ts)
        midnight = now.replace(hour=0, minute=0, second=0, microsecond=0).timestamp()
        self.total_seconds += max(0.0, end - max(start, midnight))
        self.last_session = {"start": start, "end": end}
        self.meeting_start = None

    def meeting_fields(self, now: datetime) -> tuple[str, int]:
        self._rollover(now)
        now_ts = now.timestamp()
        midnight = now.replace(hour=0, minute=0, second=0, microsecond=0).timestamp()
        if self.meeting_start is not None:
            start = self.meeting_start
            elapsed = max(0, int(now_ts - start))
            session = f"s{elapsed}"
            total_seconds = self.total_seconds + max(0.0, now_ts - max(start, midnight))
        else:
            session = "-"
            total_seconds = self.total_seconds
            last = self.last_session
            if isinstance(last, Mapping):
                last_start = parse_float(last.get("start"))
                last_end = parse_float(last.get("end"))
                if (
                    last_start is not None
                    and last_end is not None
                    and last_start <= last_end <= now_ts
                    and 0 <= now_ts - last_start <= LAST_SESSION_MAX_AGE
                ):
                    start_dt = datetime.fromtimestamp(last_start, tz=now.tzinfo)
                    end_dt = datetime.fromtimestamp(last_end, tz=now.tzinfo)
                    session = start_dt.strftime("%d%m%H%M") + end_dt.strftime("%H%M")
        total_minutes = int(max(0.0, total_seconds) // 60)
        total_minutes = min(MAX_TOTAL_MINUTES, total_minutes)
        return session, total_minutes

    def note_coffee(self, now_ts: object, kind: object = COFFEE_KIND_COFFEE) -> None:
        number = parse_float(now_ts)
        if number is not None and number > 0:
            self.coffee_made_at = number
            self.coffee_kind = normalize_coffee_kind(kind)

    def coffee_active(self, now_ts: object, window_minutes: object) -> bool:
        made = parse_float(self.coffee_made_at)
        now = parse_float(now_ts)
        window = parse_float(window_minutes)
        if made is None or now is None or window is None or made <= 0 or window <= 0:
            return False
        elapsed = now - made
        return 0 <= elapsed < window * 60

    def active_coffee_kind(self, now_ts: object, window_minutes: object) -> str | None:
        if not self.coffee_active(now_ts, window_minutes):
            return None
        return normalize_coffee_kind(self.coffee_kind)

    def coffee_signal(self, now_ts: object, window_minutes: object) -> str:
        kind = self.active_coffee_kind(now_ts, window_minutes)
        if kind is None:
            return ""
        return COFFEE_SIGNAL_LETTERS.get(kind, "k")

    def to_dict(self) -> dict[str, object]:
        return {
            "version": self.VERSION,
            "idle_events": dict(self.idle_events),
            "meeting_start": self.meeting_start,
            "total_seconds": self.total_seconds,
            "day": self.day,
            "last_session": dict(self.last_session)
            if isinstance(self.last_session, Mapping)
            else None,
            "coffee_made_at": self.coffee_made_at,
            "coffee_kind": self.coffee_kind,
        }

    @classmethod
    def from_dict(cls, data: object) -> PanelTimers:
        if not isinstance(data, Mapping):
            return cls()
        meeting_start = parse_float(data.get("meeting_start"))
        if meeting_start is not None and meeting_start <= 0:
            meeting_start = None
        total_seconds = parse_float(data.get("total_seconds"))
        if total_seconds is None or total_seconds < 0:
            total_seconds = 0
        day = data.get("day")
        if not isinstance(day, str) or not day:
            day = None
        last_session = None
        raw_last = data.get("last_session")
        if isinstance(raw_last, Mapping):
            start = parse_float(raw_last.get("start"))
            end = parse_float(raw_last.get("end"))
            if start is not None and end is not None and end >= start:
                last_session = {"start": start, "end": end}
        coffee_made_at = parse_float(data.get("coffee_made_at"))
        if coffee_made_at is None or coffee_made_at <= 0:
            coffee_made_at = 0
        coffee_kind = normalize_coffee_kind(data.get("coffee_kind"))
        result = cls(
            meeting_start=meeting_start,
            total_seconds=total_seconds,
            day=day,
            last_session=last_session,
            coffee_made_at=coffee_made_at,
            coffee_kind=coffee_kind,
        )
        events = data.get("idle_events")
        if isinstance(events, Mapping):
            for key in ("window", "cat"):
                event = events.get(key)
                if (
                    isinstance(event, (list, tuple))
                    and len(event) == 3
                    and isinstance(event[0], str)
                ):
                    start, end = parse_float(event[1]), parse_float(event[2])
                    if start is not None and end is not None and 0 < start <= end:
                        result.idle_events[key] = (event[0], start, end)
        return result
