from __future__ import annotations

import asyncio
from unittest.mock import AsyncMock, call, patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import ServiceValidationError

from custom_components.esp_cat.const import DOMAIN

from .integration_support import _ack, _add_entry, _caps_payload, _setup_with_caps

_SLEEP = "custom_components.esp_cat.dispatch.sleep"
_MEETING = "binary_sensor.meeting"


def _story() -> list[dict[str, object]]:
    return [
        {"action": "look", "duration_ms": 8500},
        {"action": "wave", "emotion": "happy"},
        {"action": "jump", "duration_ms": 4500},
        {"action": "dance", "speed_pct": 150},
        {"action": "sleep", "duration_ms": 10000},
    ]


async def _react(
    hass: HomeAssistant, sequence: list[dict[str, object]], *, preview: bool = False
) -> dict[str, object]:
    result = await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"sequence": sequence}, "preview": preview},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    return dict(result)


@pytest.mark.asyncio
async def test_story_previews_then_plays_in_order(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    sequence = _story()
    with patch(_SLEEP, new_callable=AsyncMock) as sleep:
        preview = await _react(hass, sequence, preview=True)
        assert preview["outcome"] == "preview"
        assert not preview["dispatched"]
        post.assert_not_awaited()
        sleep.assert_not_awaited()
        result = await _react(hass, sequence)
    assert result["state"] == preview["state"]
    state = result["state"]
    assert isinstance(state, dict)
    expected = [item["action"] for item in sequence]
    assert [item["action"] for item in state["sequence"]] == expected
    assert [item.args[0].split("|")[2] for item in post.await_args_list] == expected
    assert sleep.await_args_list == [call(8.5), call(3), call(4.5), call(4)]
    steps = result["steps"]
    assert isinstance(steps, list) and len(steps) == 5
    assert all(step["played"] is True for step in steps)
    assert result["played"] is True
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "sequence",
    [
        _story()[:1],
        [*_story(), {"action": "look"}],
        [*_story()[:1], {"no_reaction": True}],
        [*_story()[:1], {"action": "no_reaction"}],
        [*_story()[:1], {"sequence": _story()}],
        [*_story()[:4], {"action": "unsupported_action"}],
        [*_story()[:1], {"action": "wave", "duration_ms": 10001}],
        [{"action": "celebrate"}] * 4,
    ],
)
async def test_invalid_story_rejected_before_first_post(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, sequence: list[dict[str, object]]
) -> None:
    entry = await _add_entry(hass)
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    with pytest.raises(ServiceValidationError):
        await _react(hass, sequence)
    post.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_story_stops_after_hidden_frame(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    post.side_effect = [_ack(200, True, True, "started"), _ack(200, True, False, "suppressed")]
    with patch(_SLEEP, new_callable=AsyncMock) as sleep:
        result = await _react(hass, _story())
    assert result["reason"] == "suppressed"
    assert result["played"] is False
    steps = result["steps"]
    assert isinstance(steps, list) and len(steps) == 2
    assert steps[0]["played"] is True and steps[1]["played"] is False
    assert post.await_count == 2
    sleep.assert_awaited_once()
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
@pytest.mark.parametrize("brief", [False, True])
async def test_meeting_preempts_remaining_story(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, brief: bool
) -> None:
    hass.states.async_set(_MEETING, "off")
    entry = await _add_entry(hass, options={"meeting_entity": _MEETING})
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())

    async def meeting_starts(delay: float) -> None:
        assert delay == 8.5
        hass.states.async_set(_MEETING, "on")
        if brief:
            await asyncio.sleep(0)
            hass.states.async_set(_MEETING, "off")

    with patch(_SLEEP, side_effect=meeting_starts):
        result = await _react(hass, _story())
    assert result["reason"] == ("interrupted" if brief else "meeting")
    assert not result["played"]
    post.assert_awaited_once()
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_manual_override_cancels_remaining_story(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())

    async def override(delay: float) -> None:
        assert delay == 8.5
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"reaction": {"version": 2, "action": "drink", "interrupt": True}},
            blocking=True,
            return_response=True,
        )
        assert result is not None and result["played"]

    with patch(_SLEEP, side_effect=override):
        result = await _react(hass, _story())
    assert result["reason"] == "interrupted"
    assert not result["played"]
    assert [item.args[0].split("|")[2] for item in post.await_args_list] == ["look", "drink"]
    assert await hass.config_entries.async_unload(entry.entry_id)
