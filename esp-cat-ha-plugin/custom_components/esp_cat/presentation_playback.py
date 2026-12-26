from __future__ import annotations

import asyncio
import time
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from homeassistant.util import dt as dt_util

from .presentation_compile import Plan

if TYPE_CHECKING:
    from .coordinator import ESPCatCoordinator


@dataclass
class Channel:
    pages: list[tuple[str, int]]
    end: float
    automatic: bool
    interactive: bool
    index: int = 0
    due: float = 0

    @classmethod
    def create(
        cls, pages: list[tuple[str, int]], data: dict[str, Any], now: float, limit: int | None
    ) -> Channel:
        options = data.get("pagination", {})
        interactive = (
            len(pages) > 1 and data.get("overflow") != "scroll" and data.get("type") != "countdown"
        )
        automatic = not interactive or options.get("automatic", True)
        duration = data.get("duration_ms", limit) or max(
            15000 if automatic else 60000, sum(t for _, t in pages)
        )
        item = cls(
            pages,
            now + duration / 1000 if pages else now,
            automatic,
            interactive and options.get("touch_navigation", True),
        )
        if pages:
            item.due = now + pages[0][1] / 1000
        return item

    def frame(self, now: float, delta: int) -> tuple[str, float]:
        if now >= self.end:
            return "", float("inf")
        change = delta if self.interactive else 0
        while (
            not change and self.automatic and now >= self.due and self.index + 1 < len(self.pages)
        ):
            self.index += 1
            self.due += self.pages[self.index][1] / 1000
        if change:
            self.index = max(0, min(self.index + change, len(self.pages) - 1))
            self.due = now + self.pages[self.index][1] / 1000
        deadline = self.end
        if self.automatic and self.index + 1 < len(self.pages):
            deadline = min(deadline, self.due)
        if self.interactive:
            deadline = min(deadline, now + 0.18)
        return self.pages[self.index][0], deadline


class Playback:
    def __init__(self, c: ESPCatCoordinator) -> None:
        self.c = c
        self.task: asyncio.Task[None] | None = None
        self.priority = 0
        self.protected = False
        self.lock = asyncio.Lock()
        self.pending = 0
        self.digest = ""
        self.last = 0.0

    def stop(self) -> None:
        if self.task:
            self.task.cancel()
            self.task = None
        self.priority = 0
        self.protected = False
        self.c.timers.bulletin = ""
        self.c.timers.bulletin_until = 0
        self.c.timers.speech = ""
        self.c.timers.vacuum = False

    async def play(self, plan: Plan, doc: dict[str, Any], digest: str) -> dict[str, Any]:
        if self.pending >= 4:
            return {"dispatched": False, "reason": "busy"}
        self.pending += 1
        try:
            async with self.lock:
                if self.c.meeting_active() or self.c._stopped:
                    return {"dispatched": False, "reason": "meeting"}
                life = doc.get("lifecycle", {})
                priority = life.get("priority", 100)
                if self.digest == digest and time.monotonic() - self.last < 2:
                    return {"dispatched": False, "reason": "duplicate"}
                if self.protected or priority < self.priority:
                    return {"dispatched": False, "reason": "priority"}
                self.stop()
                self.digest = digest
                self.last = time.monotonic()
                self.priority = priority
                self.protected = not life.get("interruptible", True)
                c = self.c
                now = time.monotonic()
                limit = life.get("duration_ms")
                widget = Channel.create(plan.widget, doc.get("widget", {}), now, limit)
                speech = Channel.create(plan.speech, doc.get("speech", {}), now, limit)
                vacuum = doc.get("environment", {}).get("vacuum", False)
                end = now + (limit or 15000) / 1000 if vacuum else now
                if plan.widget or plan.speech or vacuum:
                    self.apply(widget, speech, end, now, (0, 0))
                    try:
                        await c.async_push(raise_errors=True)
                    except Exception:
                        self.stop()
                        raise
                    if c.meeting_active() or c._stopped:
                        self.stop()
                        return {"dispatched": False, "reason": "meeting"}
                    c.client.take_page_events()
                    self.task = c.entry.async_create_background_task(
                        c.hass,
                        self.loop(widget, speech, end),
                        "Paul presentation",
                        eager_start=False,
                    )
                else:
                    self.priority = 0
                    self.protected = False
                result = {"dispatched": True, "reason": "sent"}
                if plan.state:
                    result = await c.async_dispatch_state(plan.state)
                    if not result.get("dispatched"):
                        self.stop()
                        await c.async_push()
                        return result
                if plan.notice:
                    await c.inbox.enqueue(**plan.notice)
                return result
        finally:
            self.pending -= 1

    def apply(
        self, w: Channel, s: Channel, end: float, now: float, changes: tuple[int, int]
    ) -> float:
        timers = self.c.timers
        timers.bulletin, wd = w.frame(now, changes[0])
        timers.speech, sd = s.frame(now, changes[1])
        timers.bulletin_until = dt_util.now().timestamp() + w.end - now if timers.bulletin else 0
        timers.vacuum = now < end
        return min(wd, sd, end if timers.vacuum else float("inf"))

    async def loop(self, w: Channel, s: Channel, end: float) -> None:
        c = self.c
        try:
            while not c._stopped and not c.meeting_active():
                now = time.monotonic()
                previous = (c.timers.bulletin, c.timers.speech, c.timers.vacuum)
                due = self.apply(w, s, end, now, c.client.take_page_events())
                if due == float("inf"):
                    break
                if previous != (c.timers.bulletin, c.timers.speech, c.timers.vacuum):
                    await c.async_push()
                await asyncio.sleep(max(0.01, due - time.monotonic()))
                now = time.monotonic()
                if (
                    not c.visitor._active()
                    and not c.inbox.dialog_visible
                    and any(
                        ch.interactive
                        and now < ch.end
                        and (not ch.automatic or now < ch.due or ch.index + 1 == len(ch.pages))
                        for ch in (w, s)
                    )
                ):
                    await c.async_push()
        finally:
            if self.task is asyncio.current_task():
                self.task = None
                self.stop()
                if not c._stopped:
                    c._request_push()
