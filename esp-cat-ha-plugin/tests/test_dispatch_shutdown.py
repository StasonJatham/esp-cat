from __future__ import annotations

import asyncio

import pytest
from homeassistant.core import HomeAssistant

from .integration_support import _ack, _add_entry, _caps_payload, _setup_with_caps, _setup_with_push


@pytest.mark.parametrize("v2", [False, True])
async def test_late_panel_response_does_not_restart_timer(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, *, v2: bool
) -> None:
    entry = await _add_entry(hass)
    if v2:
        c, _, request = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    else:
        c, request = await _setup_with_push(hass, entry, monkeypatch)
    started = asyncio.Event()
    release = asyncio.Event()

    async def delayed(_payload: str) -> tuple[int, str] | None:
        started.set()
        await release.wait()
        return _ack(200, True, True, "started") if v2 else None

    request.side_effect = delayed
    async with asyncio.timeout(5):
        task = asyncio.create_task(
            c.async_dispatch_reaction({"emotion": "happy", "action": "wave", "duration_ms": 60000})
        )
        await started.wait()
        stop = asyncio.create_task(c.async_stop())
        await asyncio.sleep(0)
        assert c._stopped
        release.set()
        await asyncio.gather(task, stop)
    assert task.result()["dispatched"]
    assert c._reaction_timer is None
    assert c._active_priority is None
    assert c._active_until is None
    assert await hass.config_entries.async_unload(entry.entry_id)
