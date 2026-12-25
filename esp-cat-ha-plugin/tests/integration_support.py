from __future__ import annotations

import json
from collections.abc import AsyncIterator
from typing import Any, Self
from unittest.mock import AsyncMock, patch

import pytest
from homeassistant import data_entry_flow
from homeassistant.config_entries import ConfigFlowResult
from homeassistant.core import HomeAssistant
from pytest_homeassistant_custom_component.common import MockConfigEntry

from custom_components.esp_cat.const import (
    CONF_API_KEY,
    CONF_COFFEE_ENTITY,
    CONF_COFFEE_TRIGGER_STATE,
    CONF_HOST,
    CONF_MEETING_ENTITY,
    CONF_PORT,
    CONF_PUSH_INTERVAL,
    DOMAIN,
)

VALID_DATA = {CONF_HOST: "10.0.0.5", CONF_PORT: 8080, CONF_API_KEY: "sekret-key"}


def _nested_options(**overrides: object) -> dict[str, Any]:
    core = {
        CONF_MEETING_ENTITY: "binary_sensor.meeting",
        CONF_COFFEE_ENTITY: "binary_sensor.coffee",
        CONF_COFFEE_TRIGGER_STATE: "on",
        "coffee_window_minutes": 20,
        "door_entity": "",
        "door_delay_minutes": 10,
        "guard_entity": "",
    }
    climate = {
        "temperature_entity": "sensor.temp",
        "cold_temperature_entity": "",
        "humidity_entity": "sensor.humidity",
        "sun_entity": "sun.sun",
        "cold_threshold": 19.0,
        "hot_threshold": 26.0,
    }
    events = {"wan_down_entity": "", "wan_up_entity": "", "rain_entity": "", "parcel_entity": ""}
    stocks = {f"stock_{index}_entity": "" for index in range(4)}
    advanced = {CONF_PUSH_INTERVAL: 5}
    return {
        "coffee": {k: core.pop(k) for k in tuple(core) if k.startswith("coffee_")},
        "security": {k: core.pop(k) for k in ("door_entity", "door_delay_minutes", "guard_entity")},
        "idle": {},
        "weather": {
            **{
                k: climate.pop(k)
                for k in (
                    "cold_temperature_entity",
                    "sun_entity",
                    "cold_threshold",
                    "hot_threshold",
                )
            },
            **{k: events.pop(k) for k in ("rain_entity", "parcel_entity")},
        },
        "core": core,
        "climate": climate,
        "events": events,
        "stocks": stocks,
        "advanced": advanced,
    }


async def _add_entry(
    hass: HomeAssistant,
    data: dict[str, Any] | None = None,
    options: dict[str, Any] | None = None,
    version: int = 2,
) -> MockConfigEntry:
    entry = MockConfigEntry(
        domain=DOMAIN,
        data=data or dict(VALID_DATA),
        options=options or {},
        version=version,
        unique_id=f"{(data or VALID_DATA)[CONF_HOST]}:{(data or VALID_DATA)[CONF_PORT]}",
    )
    entry.add_to_hass(hass)
    return entry


async def _choose_menu(hass: HomeAssistant, flow_id: str, option: str) -> ConfigFlowResult:
    return await hass.config_entries.options.async_configure(
        flow_id, user_input={"next_step_id": option}
    )


async def _open_options_menu(hass: HomeAssistant, entry: MockConfigEntry) -> ConfigFlowResult:
    result = await hass.config_entries.options.async_init(entry.entry_id)
    assert result["type"] is data_entry_flow.FlowResultType.MENU
    assert isinstance(result["menu_options"], (list, dict))
    assert set(result["menu_options"]) == {"entities", "widgets", "ai", "rules", "save"}
    return result


def _flat_options(**extra: object) -> dict[str, Any]:
    nested = _nested_options()
    flat = {key: value for section in nested.values() for key, value in section.items()}
    flat.update(extra)
    return flat


async def _setup_with_push(
    hass: HomeAssistant,
    entry: MockConfigEntry,
    monkeypatch: pytest.MonkeyPatch,
) -> tuple[Any, AsyncMock]:
    push = AsyncMock(return_value=None)
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    monkeypatch.setattr(entry.runtime_data.client, "async_push", push)
    push.reset_mock()
    return entry.runtime_data, push


def _last_path(push: AsyncMock) -> str:
    args = push.await_args
    assert args is not None
    if args.args:
        return str(args.args[-1])
    return str(args.kwargs.get("path"))


class _FakeResponse:
    def __init__(self, status: int, body: str) -> None:
        self.status = status
        self._body = body

    async def __aenter__(self) -> Self:
        return self

    async def __aexit__(self, *args: object) -> bool:
        return False

    @property
    def content(self) -> Self:
        return self

    async def iter_chunked(self, size: int) -> AsyncIterator[bytes]:
        raw = self._body.encode()
        for start in range(0, len(raw), size):
            yield raw[start : start + size]


class _FakeSession:
    def __init__(
        self,
        content: str = "{}",
        *,
        status: int = 200,
        body: str | None = None,
        error: Exception | None = None,
    ) -> None:
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self.status = status
        self.body = (
            body
            if body is not None
            else json.dumps({"choices": [{"message": {"content": content}}]})
        )
        self.error = error

    def post(self, url: str, **kwargs: object) -> _FakeResponse:
        self.calls.append((url, kwargs))
        if self.error is not None:
            raise self.error
        return _FakeResponse(self.status, self.body)


def _caps_payload(*, with_backflip: bool = False) -> dict[str, Any]:
    animations = [
        {"name": "idle", "duration_ms": 3000},
        {"name": "happy", "duration_ms": 2500},
        {"name": "dance", "duration_ms": 4000},
        {"name": "wave", "duration_ms": 3000},
        {"name": "look", "duration_ms": 3000},
        {"name": "purr", "duration_ms": 3000},
        {"name": "sleep", "duration_ms": 3000},
        {"name": "eat", "duration_ms": 3000},
        {"name": "drink", "duration_ms": 3000},
        {"name": "jump", "duration_ms": 3000},
        {"name": "shiver", "duration_ms": 3000},
        {"name": "celebrate", "duration_ms": 8500},
    ]
    if with_backflip:
        animations.append({"name": "backflip", "duration_ms": 4500})
    return {
        "schema_version": 2,
        "wire_version": 2,
        "no_reaction": True,
        "animations": animations,
        "emotions": [
            "neutral",
            "happy",
            "excited",
            "curious",
            "loved",
            "surprised",
            "sad",
            "sleepy",
            "hungry",
            "cold",
            "angry",
            "scared",
        ],
        "features": ["react_v1", "react_v2", "state_wire", "bubble", "tracks", "effects"],
    }


async def _setup_with_caps(
    hass: HomeAssistant,
    entry: MockConfigEntry,
    monkeypatch: pytest.MonkeyPatch,
    caps: dict[str, Any],
) -> tuple[Any, AsyncMock, AsyncMock]:
    push = AsyncMock(return_value=None)
    caps_mock = AsyncMock(return_value=caps)
    with (
        patch("custom_components.esp_cat.api.PanelClient.async_push", push),
        patch("custom_components.esp_cat.api.PanelClient.async_get_caps", caps_mock),
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    coordinator = entry.runtime_data
    monkeypatch.setattr(coordinator.client, "async_push", push)
    post_state = AsyncMock(
        return_value=(
            200,
            '{"received":true,"accepted":true,"played":true,"reason":"started","animation":"wave","version":2}',
        )
    )
    monkeypatch.setattr(coordinator.client, "async_post_state", post_state)
    push.reset_mock()
    return coordinator, push, post_state


def _ack(status: int, accepted: bool, played: bool, reason: str) -> tuple[int, str]:
    body = json.dumps(
        {
            "received": True,
            "accepted": accepted,
            "played": played,
            "reason": reason,
            "animation": "dance",
            "version": 2,
        }
    )
    return status, body


def _widget_caps_payload(**extra: object) -> dict[str, Any]:
    payload = _caps_payload()
    payload["features"] = [*payload["features"], "widgets_v2"]
    payload["widgets"] = {
        "version": 2,
        "types": ["clock", "calendar", "room_status", "pet", "meeting", "sensor"],
        "slots": list(range(9)),
        "max_bytes": 512,
    }
    payload.update(extra)
    return payload


class _FakeRequestResponse:
    def __init__(self, status: int, body: str) -> None:
        self.status = status
        self._body = body

    async def __aenter__(self) -> Self:
        return self

    async def __aexit__(self, *args: object) -> bool:
        return False

    async def text(self) -> str:
        return self._body


class _FakeRequestSession:
    def __init__(self, status: int = 200, body: str = "{}") -> None:
        self.status = status
        self.body = body
        self.calls: list[tuple[str, str, dict[str, Any]]] = []

    def request(self, method: str, url: str, **kwargs: object) -> _FakeRequestResponse:
        self.calls.append((method, url, kwargs))
        return _FakeRequestResponse(self.status, self.body)
