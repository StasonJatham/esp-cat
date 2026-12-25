from __future__ import annotations

import asyncio
import logging
import secrets
from dataclasses import asdict, dataclass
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
from .const import DOMAIN
from .validation import vol

_LOGGER = logging.getLogger(__name__)
CAPACITY = 4
MAX_ID = 2**32 - 1


def message_text(value: object) -> str:
    if (
        not isinstance(value, str)
        or not 1 <= len(value) <= 150
        or not value.strip()
        or any(not (" " <= c <= "~" or c in "äöüÄÖÜß°€") for c in value)
    ):
        raise vol.Invalid("Expected 1-150 printable ASCII characters or äöüÄÖÜß°€")
    return value


def duration_seconds(value: object) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or not 1 <= value <= 86400:
        raise vol.Invalid("Expected an integer between 1 and 86400 seconds")
    return value


def inbox_store(hass: HomeAssistant, entry_id: str) -> Store[dict[str, Any]]:
    return Store(hass, 1, f"{DOMAIN}.notifications.{entry_id}", private=True, atomic_writes=True)


@dataclass(slots=True)
class Notice:
    message: str
    duration_seconds: int
    require_ack: bool
    remaining_ms: int
    pending: bool = False

    def __post_init__(self) -> None:
        message_text(self.message)
        duration_seconds(self.duration_seconds)
        if (
            type(self.remaining_ms) is not int
            or not 1 <= self.remaining_ms <= self.duration_seconds * 1000
            or not isinstance(self.pending, bool)
            or not isinstance(self.require_ack, bool)
        ):
            raise ValueError("Invalid stored notification")


class Inbox:
    def __init__(self, hass: HomeAssistant, entry_id: str, client: PanelClient) -> None:
        self._hass = hass
        self._store = inbox_store(hass, entry_id)
        self._client = client
        self._lock = asyncio.Lock()
        self._items: list[Notice] = []
        self._id = 0
        self._blocked = False
        self._stopped = asyncio.Event()
        self._unsaved = False
        self._retry = 0
        self._timer: asyncio.TimerHandle | None = None
        self._poll_task: asyncio.Task[None] | None = None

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
        self._id = self._id % MAX_ID + 1 if self._id else secrets.randbelow(MAX_ID) + 1

    def _command(self) -> str:
        if not self._items:
            return "0"
        item = self._items[0]
        prefix = f"{self._id}|{len(self._items)}|"
        if item.pending:
            return prefix + "0|0|"
        return f"{prefix}{item.remaining_ms}|{int(item.require_ack)}|{item.message}"

    async def enqueue(self, message: str, duration: int, require_ack: bool) -> None:
        async with self._lock:
            if self._stopped.is_set():
                raise HomeAssistantError(translation_domain=DOMAIN, translation_key="not_loaded")
            if len(self._items) >= CAPACITY:
                raise HomeAssistantError(translation_domain=DOMAIN, translation_key="inbox_full")
            first_pending = next(
                (i for i, item in enumerate(self._items) if item.pending), len(self._items)
            )
            self._items.insert(
                first_pending, Notice(message, duration, require_ack, duration * 1000)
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
            for _ in range(CAPACITY + 2):
                if self._stopped.is_set():
                    return
                try:
                    response = await self._notify(command)
                    if response is None:
                        return
                    identifier, status, remaining = response
                except NoticeRejectedError:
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
                    if command != "?":
                        raise PanelResponseError("notification_id_mismatch")
                    command = self._command()
                    continue
                item = self._items[0]
                if status in ("showing", "blocked", "ready") and remaining:
                    item.remaining_ms = min(item.remaining_ms, remaining)
                    self._unsaved = True
                was_blocked = self._blocked
                self._blocked = status == "blocked"
                if self._blocked:
                    if not was_blocked:
                        await self._save()
                    break
                if status == "ready":
                    command = self._command()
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
                        self._items.append(item)
                else:
                    raise PanelResponseError("notification_status_mismatch")
                self._next_id()
                await self._save()
                command = self._command()
            else:
                raise PanelResponseError("notification_sync_limit")
        except PanelError:
            if not self._retry:
                _LOGGER.warning("ESP Cat inbox delivery interrupted, retrying")
            self._retry = min(30, self._retry * 2 or 1)
        else:
            self._retry = 0
        self._schedule(self._retry or (2 if self._items and self._items[0].pending else 1))

    async def stop(self) -> None:
        self._stopped.set()
        self._schedule(0)
        if self._poll_task is not None:
            _ = await asyncio.wait({self._poll_task})
        async with self._lock:
            if self._unsaved:
                await self._save()
