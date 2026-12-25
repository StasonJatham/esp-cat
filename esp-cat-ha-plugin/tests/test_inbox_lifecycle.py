from __future__ import annotations

import asyncio
from unittest.mock import patch

import pytest
from homeassistant.core import HomeAssistant

from custom_components.esp_cat.api import PanelClient, PanelConnectionError
from custom_components.esp_cat.inbox import Inbox, inbox_store

from .integration_support import _FakeRequestSession


@pytest.mark.parametrize("reply", ["read", "showing", "offline"])
async def test_unload_drains_poll_without_starting_more_requests(
    hass: HomeAssistant, reply: str
) -> None:
    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    inbox = Inbox(hass, "drain", client)
    started = asyncio.Event()
    release = asyncio.Event()
    calls: list[str] = []

    async def delayed(command: str) -> tuple[int, str, int]:
        calls.append(command)
        if command == "0":
            return 0, "empty", 0
        if command != "?":
            return 7, "showing", 5000
        started.set()
        await release.wait()
        if reply == "offline":
            raise PanelConnectionError("offline")
        return 7, reply, 1700 if reply == "showing" else 0

    with patch.object(client, "async_notify", delayed), patch("secrets.randbelow", return_value=6):
        await inbox.enqueue("Hello", 5, True)
        inbox.start()
        async with asyncio.timeout(3):
            await started.wait()
            stop = asyncio.create_task(inbox.stop())
            await inbox._stopped.wait()
            assert not stop.done()
            release.set()
            await stop
        assert calls == ["7|1|5000|1|Hello", "?"]
        assert inbox._timer is None
        assert inbox._poll_task is None
        stored = await inbox_store(hass, "drain").async_load()
        assert stored is not None
        if reply == "read":
            assert stored == {"id": 8, "items": []}
            restored = Inbox(hass, "drain", client)
            await restored.load()
            await restored.sync()
            await restored.stop()
            assert calls[-1] == "0"
            assert await inbox_store(hass, "drain").async_load() == {"id": 0, "items": []}
        else:
            assert stored["items"][0]["remaining_ms"] == (1700 if reply == "showing" else 5000)
