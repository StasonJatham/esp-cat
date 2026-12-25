from __future__ import annotations

import re
from collections import Counter, deque
from datetime import UTC, datetime
from itertools import islice
from typing import NamedTuple

_HEADER = re.compile(r"([0-9]{1,14}),([0-9]{1,10}),([0-9]{1,10}),([0-9]{1,10})(?:,([a-z_]{1,24}))?")
_CHANGE = re.compile(
    r"([0-9]{1,14}),([a-zA-Z0-9_-]{1,32}),([a-z_]{1,16}),"
    r"([a-z_]{1,24}),([0-9]{1,3}),([0-9a-f]{6})"
)
_WINDOW = 1_200_000
_MAX_CHANGES = 4096


class Change(NamedTuple):
    at: int
    action: str
    reason: str
    story: str
    motion: int
    outfit: str


def _interrupted(row: Change, following: str) -> bool:
    return row.reason in {"idle", "api", "touch"} and following in {
        "notice",
        "visitor",
        "meeting",
        "sensor",
        "weather",
    }


class Activity:
    def __init__(self) -> None:
        self._reset()

    def _reset(self) -> None:
        self._rows: deque[Change] = deque()
        self._runs: deque[Change] = deque()
        self._outfits: Counter[str] = Counter()
        self._moves: Counter[tuple[str, int]] = Counter()
        self._pairs = self._repeats = self._motion_repeats = self._interruptions = 0
        self._truncated_until = 0
        self._now = self._seq = self._rejected = self._lost = 0
        self._wall = 0.0
        self._reason: str | None = None
        self.changed = False

    def _count(self, row: Change, step: int) -> None:
        if row.action != "hidden":
            key = row.action, row.motion
            self._outfits[row.outfit] += step
            self._moves[key] += step
            if not self._outfits[row.outfit]:
                del self._outfits[row.outfit]
            if not self._moves[key]:
                del self._moves[key]

    def _pair(self, older: Change, newer: Change, step: int) -> None:
        if _interrupted(older, newer.reason):
            self._interruptions += step
        if older.action != "hidden" and newer.action != "hidden":
            self._pairs += step
            if older.action == newer.action:
                self._repeats += step
                if older.motion == newer.motion:
                    self._motion_repeats += step

    def _append(self, row: Change) -> None:
        if self._rows:
            self._pair(self._rows[-1], row, 1)
        if not self._runs or self._runs[-1].action != row.action:
            self._runs.append(row)
        self._count(row, 1)
        self._rows.append(row)

    def _expire(self, now: int) -> None:
        while len(self._rows) > 1 and (
            self._rows[1].at <= now - _WINDOW or len(self._rows) > _MAX_CHANGES
        ):
            old = self._rows.popleft()
            first = self._rows[0]
            if first.at > now - _WINDOW:
                self._truncated_until = first.at + _WINDOW
            self._pair(old, first, -1)
            self._count(old, -1)
            if old.action != first.action:
                self._runs.popleft()
            else:
                self._runs[0] = first

    def read(self, raw: object) -> None:
        if not isinstance(raw, str) or len(raw) > 660:
            return
        header, *items = raw.split(";")
        match = _HEADER.fullmatch(header)
        if not match or not 1 <= len(items) <= 6:
            return
        now, seq, rejected, lost = map(int, match.groups()[:4])
        if seq < len(items):
            return
        rows: list[Change] = []
        for item in items:
            m = _CHANGE.fullmatch(item)
            if not m or int(m[5]) > 255:
                return
            row = Change(int(m[1]), m[2], m[3], m[4], int(m[5]), m[6])
            if row.at > now or (rows and row.at < rows[-1].at):
                return
            rows.append(row)
        if now < self._now or seq < self._seq:
            self._reset()
        delta = seq - self._seq
        if delta:
            new = rows[-delta:]
            if self._rows and new[0].at < self._now:
                return
            if delta > len(rows) and self._rows:
                self._append(Change(self._now, "hidden", "gap", "none", 0, "000000"))
            for item_row in new:
                self._append(item_row)
        self.changed |= bool(
            delta
            or rejected != self._rejected
            or lost != self._lost
            or now // 30000 != self._now // 30000
        )
        self._now, self._seq, self._rejected, self._lost = now, seq, rejected, lost
        self._reason = match[5]
        self._wall = datetime.now(UTC).timestamp()
        self._expire(now)

    @property
    def current(self) -> str | None:
        return self._rows[-1].action if self._rows else None

    def snapshot(self, limit: int = 512) -> dict[str, object]:
        totals: Counter[str] = Counter()
        episodes: Counter[str] = Counter()
        longest: Counter[str] = Counter()
        end = self._now
        for row in reversed(self._runs):
            start = max(row.at, self._now - _WINDOW)
            if row.action != "hidden":
                duration = end - start
                totals[row.action] += duration
                episodes[row.action] += 1
                longest[row.action] = max(longest[row.action], duration)
            end = start
        timeline: list[dict[str, object]] = []
        end = self._now
        following = ""
        for row in islice(reversed(self._rows), max(0, min(limit, 512))):
            start = max(row.at, self._now - _WINDOW)
            at = self._wall - (self._now - start) / 1000
            timeline.append(
                {
                    **row._asdict(),
                    "at": datetime.fromtimestamp(at, UTC).isoformat(timespec="milliseconds"),
                    "seconds": (end - start) / 1000,
                    "interrupted": _interrupted(row, following),
                }
            )
            following = row.reason
            end = start
        visible = max(1, totals.total())
        action_repeat_pct = round(100 * self._repeats / max(1, self._pairs), 1)
        return {
            "action_share_pct": {name: round(100 * ms / visible, 1) for name, ms in totals.items()},
            "episodes": dict(episodes),
            "longest_episode_seconds": {name: ms / 1000 for name, ms in longest.items()},
            "visible_seconds": {name: ms / 1000 for name, ms in totals.most_common()},
            "movements": len(self._moves),
            "outfits": len(self._outfits),
            "repeat_pct": action_repeat_pct,
            "action_repeat_pct": action_repeat_pct,
            "movement_repeat_pct": round(100 * self._motion_repeats / max(1, self._pairs), 1),
            "rejected_since_boot": self._rejected,
            "last_rejection": self._reason,
            "interruptions": self._interruptions,
            "history_truncated": self._now < self._truncated_until,
            "lost_since_boot": self._lost,
            "timeline": timeline,
        }
