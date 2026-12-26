from __future__ import annotations

import asyncio
import json
from collections.abc import AsyncIterator
from typing import override
from unittest.mock import AsyncMock, patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError, ServiceValidationError

from custom_components.esp_cat.api import (
    PanelAuthError,
    PanelClient,
    PanelConnectionError,
    PanelDebugDisabledError,
    PanelResponseError,
)
from custom_components.esp_cat.capability_schema import AckParseError, parse_v2_ack
from custom_components.esp_cat.const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_MODEL,
    CONF_API_KEY,
    CONF_HOST,
    CONF_PORT,
    DOMAIN,
)
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics

from .integration_support import (
    _add_entry,
    _caps_payload,
    _FakeRequestResponse,
    _FakeRequestSession,
    _FakeSession,
    _flat_options,
    _setup_with_push,
)


@pytest.mark.real_panel_api
@pytest.mark.asyncio
async def test_panel_api_v2_caps_state_and_debug_paths() -> None:
    caps_body = json.dumps(_caps_payload())
    session = _FakeRequestSession(200, caps_body)
    client = PanelClient(session, "10.0.0.5", 8080, "panel-key")
    caps = await client.async_get_caps()
    assert caps["schema_version"] == 2
    method, url, kwargs = session.calls[-1]
    assert method == "GET" and url == "http://10.0.0.5:8080/v2/caps"
    assert kwargs["allow_redirects"] is False
    assert kwargs["headers"]["X-Panel-Key"] == "panel-key"

    for status, error_type in (
        (401, PanelAuthError),
        (403, PanelAuthError),
        (500, PanelResponseError),
    ):
        bad = PanelClient(_FakeRequestSession(status, "{}"), "10.0.0.5", 8080, "k")
        with pytest.raises(error_type):
            await bad.async_get_caps()
    with pytest.raises(PanelResponseError):
        await PanelClient(_FakeRequestSession(200, "[]"), "10.0.0.5", 8080, "k").async_get_caps()
    with pytest.raises(PanelResponseError):
        await PanelClient(
            _FakeRequestSession(200, "x" * 20000), "10.0.0.5", 8080, "k"
        ).async_get_caps()

    state_session = _FakeRequestSession(200, '{"received":true,"accepted":true,"played":true}')
    state_client = PanelClient(state_session, "10.0.0.5", 8080, "panel-key")
    status, body = await state_client.async_post_state(
        "v2|happy|dance|50|0|100|none,none,none,orange,fluffy,classic|open,neutral,upright,center,neutral|-|-|-|cut,cut,1|100|0"
    )
    assert status == 200 and "received" in body
    method, url, kwargs = state_session.calls[-1]
    assert method == "POST" and url == "http://10.0.0.5:8080/v2/state"
    assert kwargs["headers"]["Content-Type"] == "text/plain"
    assert kwargs["headers"]["X-Panel-Key"] == "panel-key"
    with pytest.raises(PanelResponseError):
        await state_client.async_post_state("x" * 1025)

    debug_session = _FakeRequestSession(200, json.dumps({"identity": {"fw": "x"}}))
    debug_client = PanelClient(debug_session, "10.0.0.5", 8080, "panel-key")
    data = await debug_client.async_fetch_debug("display")
    assert isinstance(data["identity"], dict)
    assert data["identity"]["fw"] == "x"
    method, url, kwargs = debug_session.calls[-1]
    assert method == "GET" and url == "http://10.0.0.5:8080/debug?section=display"
    assert kwargs["headers"]["X-Panel-Key"] == "panel-key"
    await debug_client.async_fetch_debug("all")
    assert debug_session.calls[-1][1] == "http://10.0.0.5:8080/debug"
    with pytest.raises(PanelResponseError):
        await debug_client.async_fetch_debug("secrets")
    with pytest.raises(PanelDebugDisabledError):
        await PanelClient(_FakeRequestSession(404, "{}"), "10.0.0.5", 8080, "k").async_fetch_debug()
    with pytest.raises(PanelDebugDisabledError):
        await PanelClient(_FakeRequestSession(501, "{}"), "10.0.0.5", 8080, "k").async_fetch_debug()
    with pytest.raises(PanelDebugDisabledError):
        await PanelClient(
            _FakeRequestSession(200, json.dumps({"enabled": False})), "10.0.0.5", 8080, "k"
        ).async_fetch_debug()
    with pytest.raises(PanelAuthError):
        await PanelClient(_FakeRequestSession(403, "{}"), "10.0.0.5", 8080, "k").async_fetch_debug()
    with pytest.raises(PanelResponseError):
        await PanelClient(_FakeRequestSession(500, "{}"), "10.0.0.5", 8080, "k").async_fetch_debug()
    with pytest.raises(PanelResponseError):
        await PanelClient(
            _FakeRequestSession(200, "not json"), "10.0.0.5", 8080, "k"
        ).async_fetch_debug()
    with pytest.raises(PanelResponseError):
        await PanelClient(
            _FakeRequestSession(200, "x" * 20000), "10.0.0.5", 8080, "k"
        ).async_fetch_debug()

    class _BoomSession(_FakeRequestSession):
        @override
        def request(self, method: str, url: str, **kwargs: object) -> _FakeRequestResponse:
            raise OSError("offline")

    with pytest.raises(PanelConnectionError):
        await PanelClient(_BoomSession(), "10.0.0.5", 8080, "k").async_fetch_debug()


@pytest.mark.asyncio
async def test_fetch_debug_service_redaction_validation_multiple_and_diagnostics(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry1 = await _add_entry(hass)
    coordinator1, _push1 = await _setup_with_push(hass, entry1, monkeypatch)
    debug_data = {
        "identity": {"firmware": "x", "api_key": "debug-secret-key", "token": "debug-token"},
        "display": {"fps": 60},
    }
    dbg = AsyncMock(return_value=debug_data)
    monkeypatch.setattr(coordinator1.client, "async_fetch_debug", dbg)
    result = await hass.services.async_call(
        DOMAIN,
        "fetch_debug",
        {"section": "display"},
        blocking=True,
        return_response=True,
    )
    assert result is not None
    assert result["status"] == 200
    assert result["host"] == "10.0.0.5:8080"
    assert result["section"] == "display"
    assert isinstance(result["debug"], dict)
    assert isinstance(result["debug"]["identity"], dict)
    assert result["debug"]["identity"]["api_key"] == "**REDACTED**"
    assert isinstance(result["debug"], dict)
    redacted_value = result["debug"]["identity"]["token"]
    assert redacted_value == "**REDACTED**"
    assert "debug-secret-key" not in json.dumps(result)
    assert "debug-token" not in json.dumps(result)
    dbg.assert_awaited_with("display")

    with pytest.raises(ServiceValidationError) as ctx:
        await hass.services.async_call(
            DOMAIN,
            "fetch_debug",
            {"section": "secrets"},
            blocking=True,
            return_response=True,
        )
    assert ctx.value.translation_key == "invalid_debug_section"
    assert dbg.await_count == 1

    monkeypatch.setattr(
        coordinator1.client,
        "async_fetch_debug",
        AsyncMock(side_effect=PanelDebugDisabledError("HTTP 404")),
    )
    with pytest.raises(HomeAssistantError) as debug_error:
        await hass.services.async_call(
            DOMAIN, "fetch_debug", {}, blocking=True, return_response=True
        )
    assert debug_error.value.translation_key == "debug_disabled"

    monkeypatch.setattr(
        coordinator1.client, "async_fetch_debug", AsyncMock(return_value=debug_data)
    )
    diagnostics = await async_get_config_entry_diagnostics(hass, entry1)
    assert diagnostics["panel_debug"]["available"] is True
    assert diagnostics["panel_debug"]["data"]["identity"]["api_key"] == "**REDACTED**"
    text = json.dumps(diagnostics)
    assert "sekret-key" not in text
    assert "debug-secret-key" not in text
    assert "debug-token" not in text

    monkeypatch.setattr(
        coordinator1.client,
        "async_fetch_debug",
        AsyncMock(side_effect=PanelDebugDisabledError("HTTP 404")),
    )
    disabled = await async_get_config_entry_diagnostics(hass, entry1)
    assert disabled["panel_debug"] == {"available": False, "error": "debug_disabled"}
    monkeypatch.setattr(
        coordinator1.client,
        "async_fetch_debug",
        AsyncMock(side_effect=PanelConnectionError("offline")),
    )
    offline = await async_get_config_entry_diagnostics(hass, entry1)
    assert offline["panel_debug"] == {"available": False, "error": "panel_unreachable"}
    monkeypatch.setattr(
        coordinator1.client,
        "async_fetch_debug",
        AsyncMock(side_effect=PanelAuthError("HTTP 403")),
    )
    auth = await async_get_config_entry_diagnostics(hass, entry1)
    assert auth["panel_debug"] == {"available": False, "error": "panel_auth_failed"}
    monkeypatch.setattr(
        coordinator1.client,
        "async_fetch_debug",
        AsyncMock(side_effect=RuntimeError("boom sekret-key")),
    )
    generic = await async_get_config_entry_diagnostics(hass, entry1)
    assert generic["panel_debug"] == {"available": False, "error": "debug_unavailable"}
    assert "sekret-key" not in json.dumps(generic)

    entry2 = await _add_entry(
        hass, data={CONF_HOST: "10.0.0.6", CONF_PORT: 8080, CONF_API_KEY: "other-key"}
    )
    await _setup_with_push(hass, entry2, monkeypatch)
    with pytest.raises(ServiceValidationError) as ctx:
        await hass.services.async_call(
            DOMAIN, "fetch_debug", {}, blocking=True, return_response=True
        )
    assert ctx.value.translation_key == "multiple_entries"
    monkeypatch.setattr(
        entry2.runtime_data.client, "async_fetch_debug", AsyncMock(return_value={"runtime": {}})
    )
    second = await hass.services.async_call(
        DOMAIN,
        "fetch_debug",
        {"entry_id": entry2.entry_id, "section": "runtime"},
        blocking=True,
        return_response=True,
    )
    assert second is not None
    assert second["host"] == "10.0.0.6:8080"
    assert second["debug"] == {"runtime": {}}
    assert await hass.config_entries.async_unload(entry1.entry_id)
    assert await hass.config_entries.async_unload(entry2.entry_id)
    await hass.async_block_till_done()


@pytest.mark.asyncio
async def test_debug_data_never_leaks_to_llm_context(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    options = _flat_options(
        **{
            CONF_AI_BASE_URL: "http://localhost:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret-key",
        }
    )
    entry = await _add_entry(hass, options=options)
    coordinator, _push = await _setup_with_push(hass, entry, monkeypatch)
    monkeypatch.setattr(
        coordinator.client,
        "async_fetch_debug",
        AsyncMock(return_value={"identity": {"marker": "debug-secret-marker"}}),
    )
    diagnostics = await async_get_config_entry_diagnostics(hass, entry)
    assert "debug-secret-marker" in json.dumps(diagnostics["panel_debug"])
    fake = _FakeSession(content='{"emotion":"happy","action":"wave"}')
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "hello", "preview": True},
            blocking=True,
            return_response=True,
        )
        assert result is not None
    assert result["preview"] is True
    request_text = json.dumps(fake.calls[0][1]["json"]["messages"])
    assert "debug-secret-marker" not in request_text
    assert "debug-secret-marker" not in json.dumps(result)
    assert "debug-secret-marker" not in json.dumps(coordinator.last_director)
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()


def test_parser_rejection_preserves_reason_without_animation() -> None:
    body = (
        '{"received":true,"accepted":false,"played":false,"reason":"limit_exceeded",'
        '"animation":"-","version":2}'
    )
    result = parse_v2_ack(409, body)
    assert result["outcome"] == "rejected"
    assert result["reason"] == "limit_exceeded"
    assert result["animation"] is None
    assert parse_v2_ack(409, body.replace('"-"', "null")) == result
    with pytest.raises(AckParseError, match="invalid_animation"):
        parse_v2_ack(200, body)
    with pytest.raises(AckParseError, match="invalid_animation"):
        parse_v2_ack(409, body.replace('"-"', '"-bad"'))


def test_hidden_first_frame_is_accepted_without_playback() -> None:
    result = parse_v2_ack(
        200,
        '{"received":true,"accepted":true,"played":false,"reason":"suppressed","animation":"dance","version":2}',
    )
    assert result["accepted"] is True
    assert result["played"] is False
    assert result["outcome"] == "suppressed"


@pytest.mark.parametrize(
    ("status", "received", "accepted", "played", "reason"),
    [
        (200, False, True, True, "started"),
        (409, True, True, True, "started"),
        (200, True, False, True, "started"),
        (200, True, True, True, "suppressed"),
        (200, True, True, False, "no_reaction"),
        (200, True, True, True, "meeting"),
        (200, True, True, False, "meeting"),
    ],
)
def test_bad_ack(status: int, received: bool, accepted: bool, played: bool, reason: str) -> None:
    with pytest.raises(AckParseError):
        parse_v2_ack(
            status,
            json.dumps(
                {"received": received, "accepted": accepted, "played": played, "reason": reason}
            ),
        )


async def _broken_bytes() -> AsyncIterator[bytes]:
    yield b"\xff"


@pytest.mark.real_panel_api
async def test_invalid_unicode_response() -> None:
    with (
        patch.object(_FakeRequestResponse, "iter_chunked", return_value=_broken_bytes()),
        pytest.raises(PanelResponseError),
    ):
        await PanelClient(_FakeRequestSession(), "10.0.0.5", 8080, "k").async_notify("?")


@pytest.mark.real_panel_api
async def test_panel_stops_reading_at_byte_limit() -> None:
    async def response() -> AsyncIterator[bytes]:
        yield b"x" * 256
        yield b"y"
        pytest.fail("read beyond the OTA reply limit")

    client = PanelClient(_FakeRequestSession(), "panel", 8080, "test")
    with (
        patch.object(_FakeRequestResponse, "iter_chunked", return_value=response()),
        pytest.raises(PanelResponseError, match="panel_response_too_large"),
    ):
        await client.async_ota_status()


@pytest.mark.real_panel_api
async def test_bad_json_and_auth_errors_stay_typed() -> None:
    client = PanelClient(_FakeRequestSession(200, "[" * 5000), "panel", 8080, "test")
    with pytest.raises(PanelResponseError, match="invalid_caps_json"):
        await client.async_get_caps()
    with pytest.raises(PanelResponseError, match="invalid_debug_json"):
        await client.async_fetch_debug()
    denied = PanelClient(_FakeRequestSession(403, "x" * 300), "panel", 8080, "test")
    with pytest.raises(PanelAuthError):
        await denied.async_ota_status()
    with pytest.raises(PanelAuthError):
        await denied.async_ota_install(b"test")


@pytest.mark.real_panel_api
async def test_page_refresh_and_notice_do_not_compete_for_panel_socket() -> None:
    session = _FakeRequestSession()
    client = PanelClient(session, "panel", 8080, "test")
    started = asyncio.Event()
    release = asyncio.Event()

    class HeldResponse(_FakeRequestResponse):
        @override
        async def iter_chunked(self, size: int) -> AsyncIterator[bytes]:
            started.set()
            await release.wait()
            yield b""

    with patch.object(
        session,
        "request",
        side_effect=[
            HeldResponse(204, ""),
            _FakeRequestResponse(200, '{"id":7,"status":"next","remaining_ms":12000}'),
        ],
    ) as send:
        first = asyncio.create_task(client.async_push("/state"))
        await asyncio.wait_for(started.wait(), 1)
        second = asyncio.create_task(client.async_notify("?"))
        await asyncio.sleep(0)
        assert send.call_count == 1
        release.set()
        await first
        assert await second == (7, "next", 12000)
        assert len(send.call_args_list) == 2
