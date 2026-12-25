from __future__ import annotations

import asyncio
from unittest.mock import AsyncMock, MagicMock

import pytest
from homeassistant.core import HomeAssistant, State

from custom_components.esp_cat.api import PanelClient
from custom_components.esp_cat.visitor import VisitorStream


def trigger(stream: VisitorStream, entity: str) -> None:
    stream.state_changed(
        {
            "entity_id": entity,
            "old_state": State(entity, "off"),
            "new_state": State(entity, "on"),
        }
    )


@pytest.mark.parametrize(
    ("meeting", "setting", "path"),
    [
        (True, "doorbell_entity", "/v2/bell/quiet"),
        (False, "visitor_property_entity", "/v2/watch"),
        (False, "doorbell_entity", "/v2/bell"),
    ],
)
async def test_stop_joins_pending_panel_io(
    hass: HomeAssistant, meeting: bool, setting: str, path: str
) -> None:
    entity = "binary_sensor.front"
    started, finished, release = asyncio.Event(), asyncio.Event(), asyncio.Event()

    async def pending(command: str) -> None:
        assert command == path
        started.set()
        try:
            await release.wait()
        finally:
            await asyncio.sleep(0)
            finished.set()

    client = MagicMock(spec=PanelClient)
    client.async_push = AsyncMock(side_effect=pending)
    stream = VisitorStream(hass, client, {setting: entity}, lambda: meeting)
    try:
        async with asyncio.timeout(2):
            trigger(stream, entity)
            await started.wait()
            await stream.stop()
            assert finished.is_set()
            trigger(stream, entity)
            await asyncio.sleep(0)
            await stream.stop()
        client.async_push.assert_awaited_once_with(path)
    finally:
        release.set()
        await hass.async_block_till_done()


async def test_meeting_switch_cancels_pending_watch(hass: HomeAssistant) -> None:
    entity = "binary_sensor.front"
    meeting = False
    started, finished = asyncio.Event(), asyncio.Event()

    async def pending(command: str) -> None:
        assert command == "/v2/watch"
        started.set()
        try:
            await asyncio.Event().wait()
        finally:
            finished.set()

    client = MagicMock(spec=PanelClient)
    client.async_push = AsyncMock(side_effect=pending)
    stream = VisitorStream(hass, client, {"visitor_property_entity": entity}, lambda: meeting)
    try:
        async with asyncio.timeout(2):
            trigger(stream, entity)
            await started.wait()
            for _ in range(100):
                trigger(stream, entity)
            await asyncio.sleep(0)
            client.async_push.assert_awaited_once_with("/v2/watch")
            meeting = True
            stream.refresh()
            await finished.wait()
            await hass.async_block_till_done()
            assert not stream._pending
    finally:
        await stream.stop()


async def test_stop_joins_superseded_doorbell(hass: HomeAssistant) -> None:
    entity = "binary_sensor.front"
    started, cancelled, release, finished = (asyncio.Event() for _ in range(4))

    async def pending(command: str) -> None:
        assert command == "/v2/bell"
        if started.is_set():
            return
        started.set()
        try:
            await asyncio.Event().wait()
        finally:
            cancelled.set()
            await release.wait()
            finished.set()

    client = MagicMock(spec=PanelClient)
    client.async_push = AsyncMock(side_effect=pending)
    stream = VisitorStream(hass, client, {"doorbell_entity": entity}, lambda: False)
    try:
        async with asyncio.timeout(2):
            trigger(stream, entity)
            await started.wait()
            trigger(stream, entity)
            await cancelled.wait()
            stopping = hass.async_create_task(stream.stop())
            await asyncio.sleep(0)
            assert not stopping.done()
            release.set()
            await stopping
            assert finished.is_set()
            assert not stream._pending
    finally:
        release.set()
        await stream.stop()
