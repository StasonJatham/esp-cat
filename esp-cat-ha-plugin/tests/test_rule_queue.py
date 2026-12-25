from __future__ import annotations

import asyncio
from unittest.mock import AsyncMock

import pytest
from homeassistant.core import HomeAssistant

from .integration_support import _add_entry, _setup_with_push


def rule(name: str, priority: int = 100) -> dict[str, object]:
    return {
        "id": name,
        "emotion": "happy",
        "action": "wave",
        "cooldown_ms": 0,
        "priority": priority,
    }


async def test_rule_burst_during_locked_transfer(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    c, push = await _setup_with_push(hass, entry, monkeypatch)
    async with c.transfer_lock:
        for _ in range(40):
            c._maybe_fire_rule(rule("door"))
            await asyncio.sleep(0)
    await hass.async_block_till_done()
    assert push.await_count == 1
    c._maybe_fire_rule(rule("door"))
    await hass.async_block_till_done()
    assert push.await_count == 2


async def test_pending_rules_bounded_priority_and_cooldown(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    c, _ = await _setup_with_push(hass, entry, monkeypatch)
    dispatch = AsyncMock(return_value={"dispatched": True})
    monkeypatch.setattr(c, "async_dispatch_reaction", dispatch)
    for i in range(40):
        item = rule(str(i), i + 1)
        item["cooldown_ms"] = 60000
        c._maybe_fire_rule(item)
        c._maybe_fire_rule(item)
    await hass.async_block_till_done()
    assert [call.args[0]["priority"] for call in dispatch.await_args_list] == list(
        range(40, 32, -1)
    )
    c._maybe_fire_rule({**rule("39", 40), "cooldown_ms": 60000})
    c._maybe_fire_rule({**rule("0", 1), "cooldown_ms": 60000})
    await hass.async_block_till_done()
    assert dispatch.await_count == 9
    assert dispatch.await_args_list[-1].args[0]["priority"] == 1


async def test_stop_cancels_worker_and_drops_queue(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    c, push = await _setup_with_push(hass, entry, monkeypatch)
    started = asyncio.Event()
    cancelled = asyncio.Event()

    async def stalled(path: str) -> None:
        started.set()
        try:
            await asyncio.Event().wait()
        finally:
            cancelled.set()

    push.side_effect = stalled
    async with asyncio.timeout(3):
        c._maybe_fire_rule(rule("door"))
        await started.wait()
        c._maybe_fire_rule(rule("next"))
        c._request_push()
        dashboard = c._push_task
        assert dashboard is not None
        await asyncio.sleep(0)
        assert await hass.config_entries.async_unload(entry.entry_id)
    assert dashboard.done() and c._push_task is None
    assert cancelled.is_set()
    assert c._rule_task is None
    assert push.await_count == 1


async def test_meeting_preempts_rules_and_does_not_consume_cooldown(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    meeting = "binary_sensor.meeting"
    hass.states.async_set(meeting, "off")
    entry = await _add_entry(hass, options={"meeting_entity": meeting})
    c, _ = await _setup_with_push(hass, entry, monkeypatch)
    dispatch = AsyncMock(return_value={"dispatched": True})
    monkeypatch.setattr(c, "async_dispatch_reaction", dispatch)
    item = {**rule("door"), "cooldown_ms": 60000}
    c._maybe_fire_rule(item)
    hass.states.async_set(meeting, "on")
    await hass.async_block_till_done()
    c._maybe_fire_rule(item)
    hass.states.async_set(meeting, "off")
    await hass.async_block_till_done()
    dispatch.assert_not_awaited()
    c._maybe_fire_rule(item)
    await hass.async_block_till_done()
    dispatch.assert_awaited_once()
