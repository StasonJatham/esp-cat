from __future__ import annotations

import re
from collections import Counter, deque
from datetime import UTC, datetime
from typing import NamedTuple

_HEADER = re.compile(r"([0-9]{1,14}),([0-9]{1,10}),([0-9]{1,10}),([0-9]{1,10})(?:,([a-z_]{1,24}))?")
_CHANGE = re.compile(
    r"([0-9]{1,14}),([a-zA-Z0-9_-]{1,32}),([a-z_]{1,16}),"
    r"([a-z_]{1,24}),([0-9]{1,3}),([0-9a-f]{6})"
)
_WINDOW = 1_200_000


class Change(NamedTuple):
    at: int
    action: str
    reason: str
    story: str
    motion: int
    outfit: str


class Activity:
    def __init__(self) -> None:
        self._rows: deque[Change] = deque(maxlen=512)
        self._now = self._seq = self._rejected = self._lost = 0
        self._wall = 0.0
        self._reason: str | None = None
        self.changed = False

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
            self._rows.clear()
            self._seq = self._now = 0
        delta = seq - self._seq
        if delta > len(rows) and self._rows:
            self._rows.append(Change(self._now, "hidden", "gap", "none", 0, "000000"))
        if delta:
            new = rows[-delta:]
            if self._rows and new[0].at < self._now:
                return
            self._rows.extend(new)
        self.changed |= bool(
            delta
            or rejected != self._rejected
            or lost != self._lost
            or now // 30000 != self._now // 30000
        )
        self._now, self._seq, self._rejected, self._lost = now, seq, rejected, lost
        self._reason = match[5]
        self._wall = datetime.now(UTC).timestamp()
        while len(self._rows) > 1 and self._rows[1].at <= now - _WINDOW:
            self._rows.popleft()

    @property
    def current(self) -> str | None:
        return self._rows[-1].action if self._rows else None

    def snapshot(self, limit: int = 512) -> dict[str, object]:
        totals: Counter[str] = Counter()
        outfits = set()
        movements = set()
        timeline: list[dict[str, object]] = []
        end = self._now
        previous: Change | None = None
        episodes: Counter[str] = Counter()
        longest: Counter[str] = Counter()
        run = pairs = repeats = motion_repeats = interruptions = 0
        following = ""
        for row in reversed(self._rows):
            start = max(row.at, self._now - _WINDOW)
            duration = end - start
            end = start
            interrupted = row.reason in {"idle", "api", "touch"} and following in {
                "notice",
                "visitor",
                "meeting",
                "sensor",
                "weather",
            }
            interruptions += int(interrupted)
            following = row.reason
            if row.action != "hidden":
                totals[row.action] += duration
                outfits.add(row.outfit)
                movements.add((row.action, row.motion))
                pairs += int(previous is not None)
                if previous is not None and previous.action == row.action:
                    repeats += 1
                    motion_repeats += int(previous.motion == row.motion)
                    run += duration
                else:
                    episodes[row.action] += 1
                    run = duration
                longest[row.action] = max(longest[row.action], run)
                previous = row
            else:
                previous = None
            if len(timeline) < limit:
                at = self._wall - (self._now - start) / 1000
                timeline.append(
                    {
                        **row._asdict(),
                        "at": datetime.fromtimestamp(at, UTC).isoformat(timespec="milliseconds"),
                        "seconds": duration / 1000,
                        "interrupted": interrupted,
                    }
                )
        visible = max(1, totals.total())
        action_repeat_pct = round(100 * repeats / max(1, pairs), 1)
        return {
            "action_share_pct": {name: round(100 * ms / visible, 1) for name, ms in totals.items()},
            "episodes": dict(episodes),
            "longest_episode_seconds": {name: ms / 1000 for name, ms in longest.items()},
            "visible_seconds": {name: ms / 1000 for name, ms in totals.most_common()},
            "movements": len(movements),
            "outfits": len(outfits),
            "repeat_pct": action_repeat_pct,
            "action_repeat_pct": action_repeat_pct,
            "movement_repeat_pct": round(100 * motion_repeats / max(1, pairs), 1),
            "rejected_since_boot": self._rejected,
            "last_rejection": self._reason,
            "interruptions": interruptions,
            "lost_since_boot": self._lost,
            "timeline": timeline,
        }
