from __future__ import annotations

import asyncio
import logging
import secrets
from dataclasses import asdict, dataclass
from functools import cached_property
from typing import Any

from homeassistant.core import HomeAssistant, callback
from homeassistant.exceptions import ConfigEntryNotReady, HomeAssistantError
from homeassistant.helpers.storage import Store

from .api import (
    NoticeRejectedError,
    PanelClient,
    PanelConnectionError,
    PanelError,
    PanelResponseError,
)
from .bulletin import content_lines, display_text, reading_ms, sentence_end
from .const import DOMAIN
from .validation import vol

_LOGGER = logging.getLogger(__name__)
CAPACITY = 4
MAX_ID = 2**32 - 1


def message_text(value: object) -> str:
    if not isinstance(value, str) or not value.strip() or len(value) > 600:
        raise vol.Invalid("Expected 1-150 printable characters")
    try:
        value = display_text(value)
    except ValueError as err:
        raise vol.Invalid(str(err)) from err
    if not value.strip() or len(value) > 150 or len(value.encode()) > 450:
        raise vol.Invalid("Expected 1-150 printable characters, up to 450 UTF-8 bytes")
    return value


@dataclass(frozen=True, slots=True)
class NoticePage:
    text: str
    emphasis: int
    secondary: int

    def reading_ms(self, speed: int) -> int:
        return reading_ms(self.text, speed)


def notice_pages(message: str) -> list[NoticePage]:
    if not isinstance(message, str) or not message.strip() or len(message) > 6000:
        raise ValueError("Expected 1-6000 characters")
    pages: list[NoticePage] = []
    lines: list[str] = []
    title = secondary = 0
    for raw in message.splitlines():
        text = display_text(raw).strip()
        if not text:
            continue
        heading = text.startswith("# ")
        strong = text.startswith("**") and text.endswith("**") and len(text) > 4
        light = not strong and text.startswith("*") and text.endswith("*") and len(text) > 2
        if heading:
            text = text[2:]
        elif strong:
            text = text[2:-2]
        elif light:
            text = text[1:-1]
        elif text == "---":
            text = "-" * 21
            light = True
        wrapped = content_lines(text, 21)
        for index, line in enumerate(wrapped):
            if (
                len(lines) == 6
                or (heading and lines and index == 0 and len(lines) + len(wrapped) >= 6)
                or (len(lines) == 5 and index + 1 < len(wrapped) and sentence_end(lines[-1]))
                or len("\n".join([*lines, line]).encode()) > 420
            ):
                pages.append(NoticePage("\n".join(lines), title, secondary))
                lines = []
                title = secondary = 0
            if heading or strong:
                title |= 1 << len(lines)
            elif light:
                secondary |= 1 << len(lines)
            lines.append(line)
    if lines:
        pages.append(NoticePage("\n".join(lines), title, secondary))
    if not 1 <= len(pages) <= 255:
        raise ValueError("Expected 1-255 readable pages")
    return pages


def duration_seconds(value: object) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or not 1 <= value <= 86400:
        raise vol.Invalid("Expected an integer between 1 and 86400 seconds")
    return value


def inbox_store(hass: HomeAssistant, entry_id: str) -> Store[dict[str, Any]]:
    return Store(hass, 1, f"{DOMAIN}.notifications.{entry_id}", private=True, atomic_writes=True)


@dataclass
class Notice:
    message: str
    duration_seconds: int
    require_ack: bool
    remaining_ms: int
    pending: bool = False
    page: int = 0
    page_start_ms: int = 0
    allow_snooze: bool = True
    automatic: bool = False
    reading_speed_wpm: int = 180
    touch_navigation: bool = True
    show_indicator: bool = True

    rich: bool = False

    @cached_property
    def pages(self) -> list[NoticePage]:
        return notice_pages(self.message)

    def advanced(self) -> bool:
        return (
            (self.rich and len(self.pages) > 1)
            or len(self.message) > 150
            or len(self.message.encode()) > 450
            or "\n" in self.message
            or not self.allow_snooze
            or (self.rich and self.message.startswith(("# ", "*", "---")))
        )

    def __post_init__(self) -> None:
        if not self.advanced():
            self.message = message_text(self.message)
        duration_seconds(self.duration_seconds)
        if (
            type(self.page) is not int
            or not 0 <= self.page < (len(self.pages) if self.advanced() else 1)
            or type(self.page_start_ms) is not int
            or not 0 <= self.page_start_ms <= self.duration_seconds * 1000
            or type(self.reading_speed_wpm) is not int
            or not 1 <= self.reading_speed_wpm <= 1000
            or any(
                type(v) is not bool
                for v in (
                    self.rich,
                    self.allow_snooze,
                    self.automatic,
                    self.touch_navigation,
                    self.show_indicator,
                )
            )
            or (
                self.advanced()
                and len(self.pages) > 1
                and not (self.automatic or self.touch_navigation)
            )
            or type(self.remaining_ms) is not int
            or not 1 <= self.remaining_ms <= self.duration_seconds * 1000
            or not isinstance(self.pending, bool)
            or not isinstance(self.require_ack, bool)
        ):
            raise ValueError("Invalid stored notification")
        if not self.page_start_ms:
            self.page_start_ms = self.remaining_ms


class Inbox:
    def __init__(self, hass: HomeAssistant, entry_id: str, client: PanelClient) -> None:
        self._hass = hass
        self._store = inbox_store(hass, entry_id)
        self._client = client
        self._lock = asyncio.Lock()
        self._items: list[Notice] = []
        self._id = 0
        self.cache_enabled = False
        self._warm: set[int] = set()
        self._blocked = False
        self._stopped = asyncio.Event()
        self._unsaved = False
        self._retry = 0
        self._timer: asyncio.TimerHandle | None = None
        self._poll_task: asyncio.Task[None] | None = None

    @property
    def dialog_visible(self) -> bool:
        return bool(self._items and not self._blocked and not self._items[0].pending)

    async def load(self) -> None:
        try:
            data = await self._store.async_load()
            if data is None:
                return
            identifier, items = data["id"], data["items"]
            if (
                type(identifier) is not int
                or not 0 <= identifier <= MAX_ID
                or not isinstance(items, list)
                or len(items) > CAPACITY
                or (items and not identifier)
            ):
                raise ValueError("Invalid stored inbox")
            self._items = [Notice(**item) for item in items]
            self._id = identifier
        except KeyError, TypeError, ValueError, OSError, vol.Invalid:
            raise ConfigEntryNotReady("Cannot restore ESP Cat inbox") from None

    async def _save(self) -> None:
        await self._store.async_save({"id": self._id, "items": [asdict(n) for n in self._items]})
        self._unsaved = False

    def _next_id(self) -> None:
        self._warm.clear()
        self._id = self._id % MAX_ID + 1 if self._id else secrets.randbelow(MAX_ID) + 1

    def _command(self, neighbor: int | None = None) -> str:
        if not self._items:
            return "0"
        item = self._items[0]
        prefix = f"{self._id}|{len(self._items)}|"
        if item.pending:
            return prefix + "0|0|"
        if item.advanced():
            pages = item.pages
            index = item.page if neighbor is None else neighbor
            if neighbor is not None:
                prefix = f"+{self._id}|"
            page = pages[index]
            flags = (
                int(item.require_ack)
                + 2 * item.allow_snooze
                + 4 * item.touch_navigation
                + 8 * item.show_indicator
            )
            meta = f"p{flags}:{index + 1}:{len(pages)}:{page.emphasis}:{page.secondary}"
            return f"{prefix}{item.remaining_ms}|{meta}|{page.text}"
        return f"{prefix}{item.remaining_ms}|{int(item.require_ack)}|{item.message}"

    async def enqueue(
        self,
        message: str,
        duration_seconds: int,
        require_ack: bool,
        *,
        pending: bool = False,
        rich: bool | None = None,
        allow_snooze: bool = True,
        automatic: bool = False,
        reading_speed_wpm: int = 180,
        touch_navigation: bool = True,
        show_indicator: bool = True,
    ) -> None:
        async with self._lock:
            if self._stopped.is_set():
                raise HomeAssistantError(translation_domain=DOMAIN, translation_key="not_loaded")
            if len(self._items) >= CAPACITY:
                raise HomeAssistantError(translation_domain=DOMAIN, translation_key="inbox_full")
            first_pending = next(
                (i for i, item in enumerate(self._items) if item.pending), len(self._items)
            )
            self._items.insert(
                first_pending,
                Notice(
                    message,
                    duration_seconds,
                    require_ack,
                    duration_seconds * 1000,
                    pending=pending,
                    rich=message.startswith(("# ", "*", "---")) if rich is None else rich,
                    allow_snooze=allow_snooze,
                    automatic=automatic,
                    reading_speed_wpm=reading_speed_wpm,
                    touch_navigation=touch_navigation,
                    show_indicator=show_indicator,
                ),
            )
            if first_pending == 0:
                self._next_id()
            await self._save()
            if not self._blocked:
                await self._sync(self._command())

    @callback
    def start(self) -> None:
        if self._id:
            self._schedule(0)

    @callback
    def _schedule(self, delay: float) -> None:
        if self._timer is not None:
            self._timer.cancel()
            self._timer = None
        if self._id and not self._stopped.is_set():
            self._timer = self._hass.loop.call_later(delay, self._poll)

    @callback
    def _poll(self) -> None:
        self._timer = None
        if self._stopped.is_set() or self._poll_task is not None:
            return
        self._poll_task = self._hass.async_create_task(self.sync())
        self._poll_task.add_done_callback(self._poll_done)

    @callback
    def _poll_done(self, _task: asyncio.Task[None]) -> None:
        self._poll_task = None

    async def sync(self) -> None:
        async with self._lock:
            if self._id and not self._stopped.is_set():
                await self._sync("?" if self._items and not self._retry else self._command())

    async def _notify(self, command: str) -> tuple[int, str, int] | None:
        try:
            return await self._client.async_notify(command)
        except PanelConnectionError:
            try:
                async with asyncio.timeout(0.25):
                    await self._stopped.wait()
            except TimeoutError:
                if not self._stopped.is_set():
                    return await self._client.async_notify(command)
            return None

    async def _sync(self, command: str) -> None:
        try:
            for _ in range(CAPACITY + 4):
                if self._stopped.is_set():
                    return
                try:
                    response = await self._notify(command)
                    if response is None:
                        return
                    identifier, status, remaining = response
                except NoticeRejectedError:
                    if command.startswith("+"):
                        self.cache_enabled = False
                        break
                    if not self._items or command in ("?", "0"):
                        raise
                    _LOGGER.exception("ESP Cat panel rejected notification %s, skipping", self._id)
                    self._items.pop(0)
                    self._next_id()
                    await self._save()
                    command = self._command()
                    continue
                if not self._items:
                    if status != "empty":
                        raise PanelResponseError("notification_clear_failed")
                    self._id = 0
                    self._blocked = False
                    await self._save()
                    break
                if identifier != self._id:
                    if command != "?" and not command.startswith("+"):
                        raise PanelResponseError("notification_id_mismatch")
                    command = self._command()
                    continue
                item = self._items[0]
                if status in ("showing", "blocked", "ready", "prev", "next") and remaining:
                    item.remaining_ms = min(item.remaining_ms, remaining)
                    self._unsaved = True
                page = self._client.notice_page
                if self.cache_enabled and page and not item.pending and item.advanced():
                    if page > len(item.pages):
                        raise PanelResponseError("invalid_notice_page")
                    if item.page != page - 1:
                        item.page = page - 1
                        item.page_start_ms = item.remaining_ms
                        await self._save()
                was_blocked = self._blocked
                self._blocked = status == "blocked"
                if self._blocked:
                    self._warm.clear()
                    if not was_blocked:
                        await self._save()
                    break
                if status == "ready":
                    command = self._command()
                    continue
                if not item.pending and item.advanced() and status in ("showing", "prev", "next"):
                    pages = item.pages
                    if status == "showing" and item.automatic and item.page + 1 < len(pages):
                        delay = pages[item.page].reading_ms(item.reading_speed_wpm)
                        if item.page_start_ms - item.remaining_ms >= delay:
                            status = "next"
                    if status in ("prev", "next"):
                        page = item.page + (1 if status == "next" else -1)
                        if not 0 <= page < len(pages):
                            raise PanelResponseError("invalid_notice_page")
                        item.page = page
                        item.page_start_ms = item.remaining_ms
                        self._next_id()
                        await self._save()
                        command = self._command()
                        continue
                    if self.cache_enabled and item.touch_navigation and len(pages) > 1:
                        neighbors = (item.page + 1, item.page - 1)
                        self._warm.intersection_update((*neighbors, item.page))
                        self._warm.add(item.page)
                        missing = next(
                            (i for i in neighbors if 0 <= i < len(pages) and i not in self._warm),
                            None,
                        )
                        if missing is not None:
                            command = self._command(missing)
                            self._warm.add(missing)
                            continue
                if status in ("showing", "badge"):
                    break
                if status == "open" and item.pending:
                    item.pending = False
                elif status in ("read", "later", "expired") and not item.pending:
                    self._items.pop(0)
                    if status == "later" or (status == "expired" and item.require_ack):
                        item.pending = True
                        item.remaining_ms = item.duration_seconds * 1000
                        item.page_start_ms = item.remaining_ms
                        self._items.append(item)
                else:
                    raise PanelResponseError("notification_status_mismatch")
                self._next_id()
                await self._save()
                command = self._command()
            else:
                raise PanelResponseError("notification_sync_limit")
        except PanelError:
            self._warm.clear()
            if not self._retry:
                _LOGGER.warning("ESP Cat inbox delivery interrupted, retrying")
            self._retry = min(30, self._retry * 2 or 1)
        else:
            self._retry = 0
        poll_seconds = 1.0
        if self._items and not self._blocked:
            current = self._items[0]
            if current.pending:
                poll_seconds = 0.45
            elif current.touch_navigation and current.advanced() and len(current.pages) > 1:
                poll_seconds = 0.2 if self.cache_enabled and len(self._warm) > 1 else 0.09
        self._schedule(self._retry or poll_seconds)

    async def stop(self) -> None:
        self._stopped.set()
        self._schedule(0)
        if self._poll_task is not None:
            _ = await asyncio.wait({self._poll_task})
        async with self._lock:
            if self._unsaved:
                await self._save()
