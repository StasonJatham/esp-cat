from __future__ import annotations

import asyncio
import re
import zlib
from collections.abc import AsyncGenerator
from unittest.mock import AsyncMock, MagicMock, patch

import pytest
from aiohttp.test_utils import TestServer
from homeassistant.components.http.server import HomeAssistantHTTP
from homeassistant.core import HomeAssistant

from custom_components.esp_cat.api import PanelClient, PanelResponseError
from custom_components.esp_cat.visitor import (
    VISITOR_BYTES,
    VisitorStream,
    delta_packet,
    open_camera,
    video_filter,
)

from .integration_support import _add_entry, _FakeRequestSession, _flat_options, _setup_with_push


def test_visitor_framing() -> None:
    assert "pad=240:216" in video_filter("fit")
    assert video_filter("unknown") == video_filter("fit")
    for mode, offset in (("left", "0"), ("center", "(iw-ow)/2"), ("right", "iw-ow")):
        assert f"crop=240:216:{offset}:" in video_filter(mode)


@pytest.mark.real_panel_api
async def test_visitor_control_transport() -> None:
    session = _FakeRequestSession(204, "")
    client = PanelClient(session, "10.0.0.5", 8080, "panel-key")
    for invalid in (bytes(VISITOR_BYTES), b"a" * 63, b"g" * 64, b"a" * 65):
        with pytest.raises(PanelResponseError):
            await client.async_visitor(invalid)
    for payload in (b"a" * 64, b""):
        await client.async_visitor(payload)
        method, url, kwargs = session.calls[-1]
        assert method == "POST" and url.endswith("/v2/visitor")
        assert kwargs["data"] == payload
        assert kwargs["headers"]["Content-Type"] == "application/octet-stream"
        assert kwargs["headers"]["X-Panel-Key"] == "panel-key"
        assert kwargs["allow_redirects"] is False


@pytest.mark.parametrize("source", ["rtsp://user@camera/feed", "rtsp://camera/?x=1", "file:///x"])
async def test_visitor_rejects_unsafe_sources(source: str) -> None:
    with (
        patch("asyncio.create_subprocess_exec") as spawn,
        pytest.raises(ValueError, match="Expected local RTSP camera"),
    ):
        await open_camera(source)
    spawn.assert_not_called()


async def test_door_stream_lifecycle(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, socket_enabled: None
) -> None:
    sensor = "binary_sensor.visitor"
    camera = "camera.entry"
    meeting = "binary_sensor.meeting"
    hass.config.components.add("http")
    hass.http = HomeAssistantHTTP(hass, None, None, None, None, 8123, [], "modern")
    hass.states.async_set(sensor, "on")
    hass.states.async_set(camera, "idle")
    hass.states.async_set(meeting, "off")
    entry = await _add_entry(
        hass, options=_flat_options(visitor_entity=sensor, visitor_camera_entity=camera)
    )
    commands: asyncio.Queue[bytes] = asyncio.Queue()
    processes: list[MagicMock] = []
    frame = bytes([224]) * VISITOR_BYTES

    async def receive() -> bytes:
        async with asyncio.timeout(2):
            return await commands.get()

    async def spawn(*args: object, **kwargs: object) -> MagicMock:
        process = MagicMock()
        process.stdout = asyncio.StreamReader()
        process.stdout.feed_data(frame)
        process.returncode = None
        process.communicate = AsyncMock()
        processes.append(process)
        return process

    async def request(
        token: bytes, status: int, *, compact: bool = False
    ) -> tuple[asyncio.StreamReader, asyncio.StreamWriter]:
        reader, writer = await asyncio.open_connection("127.0.0.1", server.port)
        writer.write(
            b"GET /api/esp_cat/visitor HTTP/1.0\r\nAuthorization: Bearer "
            + token
            + (b"\r\nX-ESP-Cat-Video: 2" if compact else b"")
            + b"\r\n\r\n"
        )
        async with asyncio.timeout(2):
            headers = await reader.readuntil(b"\r\n\r\n")
        assert int(headers.split()[1]) == status
        if status == 200:
            assert b"application/octet-stream" in headers
            assert b"chunked" not in headers.lower()
            assert b"no-store" in headers
            assert (b"X-ESP-Cat-Video: compact" in headers) == compact
        else:
            writer.close()
            await writer.wait_closed()
        return reader, writer

    with (
        patch("custom_components.esp_cat.visitor.camera_source", return_value="rtsp://camera/live"),
        patch("asyncio.create_subprocess_exec", side_effect=spawn),
        patch.object(PanelClient, "async_visitor", side_effect=commands.put),
    ):
        await _setup_with_push(hass, entry, monkeypatch)
        async with TestServer(hass.http.app) as server:
            token = await receive()
            assert re.fullmatch(rb"[0-9a-f]{64}", token)
            for invalid in (b"", b"c" * 64, token + b"\r\nAuthorization: Bearer " + token):
                await request(invalid, 403)
            assert not processes
            first, connection = await request(token, 200)
            async with asyncio.timeout(2):
                assert await first.readexactly(VISITOR_BYTES) == frame
                processes[-1].stdout.feed_data(frame)
                assert await first.readexactly(VISITOR_BYTES) == frame
                processes[-1].stdout.feed_eof()
                assert await first.read() == b""
            connection.close()
            await connection.wait_closed()
            assert commands.empty()
            for entity, off, on in (
                (meeting, "on", "off"),
                (camera, "unavailable", "idle"),
            ):
                reader, writer = await request(token, 200)
                async with asyncio.timeout(2):
                    assert await reader.readexactly(VISITOR_BYTES) == frame
                await request(token, 409)
                hass.states.async_set(entity, off)
                assert await receive() == b""
                processes[-1].kill.assert_called_once()
                processes[-1].communicate.assert_awaited_once()
                writer.close()
                await writer.wait_closed()
                hass.states.async_set(entity, on)
                previous = token
                token = await receive()
                assert previous != token
                await request(previous, 403)
            reader, writer = await request(token, 200, compact=True)
            async with asyncio.timeout(2):
                assert await reader.readexactly(25920) == frame[:25920]
            writer.close()
            await writer.wait_closed()
            assert await hass.config_entries.async_unload(entry.entry_id)
            assert await receive() == b""
            await request(token, 403)


async def test_only_separate_property_edges_trigger_a_watch_without_frames(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    door = "binary_sensor.door_person"
    outside = "binary_sensor.property"
    meeting = "binary_sensor.meeting"
    hass.states.async_set(door, "on")
    hass.states.async_set(meeting, "off")
    entry = await _add_entry(
        hass, options=_flat_options(visitor_entity=door, visitor_property_entity=outside)
    )
    _, push = await _setup_with_push(hass, entry, monkeypatch)

    async def change(entity_id: str, state: str, watches: int) -> None:
        hass.states.async_set(entity_id, state, {"count": watches})
        await hass.async_block_till_done()
        assert sum(c.args == ("/v2/watch",) for c in push.await_args_list) == watches

    await change(outside, "off", 0)
    await change(outside, "on", 1)
    await change(outside, "on", 1)
    await change(outside, "off", 2)
    await change(outside, "unknown", 2)
    await change(outside, "on", 2)
    await change(door, "off", 2)
    await change(door, "on", 2)
    await change(meeting, "on", 2)
    await change(door, "off", 2)
    await change(outside, "off", 2)
    await change(meeting, "off", 2)


async def test_replay_preemption_and_manual_live_test(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    door = "binary_sensor.gate"
    meeting = "binary_sensor.meeting"
    camera = "camera.gate"
    hass.config.components.add("http")
    hass.http = HomeAssistantHTTP(hass, None, None, None, None, 8123, [], "modern")
    hass.states.async_set(door, "off")
    hass.states.async_set(meeting, "off")
    hass.states.async_set(camera, "idle")
    entry = await _add_entry(
        hass, options=_flat_options(visitor_entity=door, visitor_camera_entity=camera)
    )
    commands: asyncio.Queue[bytes] = asyncio.Queue()
    with patch.object(PanelClient, "async_visitor", side_effect=commands.put):
        await _setup_with_push(hass, entry, monkeypatch)
        visitor = entry.runtime_data.visitor
        async with asyncio.timeout(3):
            visitor.play(b"preview")
            token = await commands.get()
            assert visitor.authorized(token)
            hass.states.async_set(door, "on")
            assert await commands.get() == b""
            live = await commands.get()
            assert visitor.clip is None and visitor.authorized(live)
            hass.states.async_set(door, "off")
            await hass.async_block_till_done()
            assert visitor.authorized(live)
            expiry = visitor._expiry
            assert expiry is not None
            assert 58 < expiry.when() - asyncio.get_running_loop().time() <= 60
            visitor._expire()
            assert await commands.get() == b""
            await hass.async_block_till_done()
            await hass.services.async_call("esp_cat", "test_video", {}, blocking=True)
            assert await commands.get()
            assert hass.states.is_state(door, "off")
            hass.states.async_set(meeting, "on")
            assert await commands.get() == b""
            visitor.play(b"preview")
            assert visitor.clip is None and not visitor.testing
            assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.parametrize("size", [25920, 27648])
def test_delta_packet_exact_roundtrip(size: int) -> None:
    previous = b""
    for value in (1, 12, 12, 255, 0):
        current = bytes((index * value) % 256 for index in range(size))
        wire = delta_packet(current, previous)
        assert int.from_bytes(wire[:2], "big") == len(wire) - 2
        diff = zlib.decompress(wire[2:])
        assert len(diff) == size
        assert (int.from_bytes(diff, "little") ^ int.from_bytes(previous, "little")).to_bytes(
            size, "little"
        ) == current
        previous = current
    with pytest.raises(ValueError, match="Invalid video frame size"):
        delta_packet(b"", previous)


async def test_backpressure_skips_frames_without_resetting_delta(hass: HomeAssistant) -> None:
    stream = VisitorStream(hass, MagicMock(spec=PanelClient), {}, lambda: False)
    request = MagicMock()
    transport = request.transport
    transport.is_closing.return_value = False
    transport.get_write_buffer_size.side_effect = [0, *([1] * 12), 0]
    response = MagicMock()
    response.headers = {"X-ESP-Cat-Video": "delta-replay"}
    response.write = AsyncMock()
    size = 192 * 128 * 9 // 8

    async def frames() -> AsyncGenerator[bytes]:
        for value in range(1, 15):
            yield bytes([value]) * size

    with (
        patch.object(stream, "_active", return_value=True),
        patch.object(stream, "_video", return_value=frames()),
    ):
        await stream._stream(request, response)
    transport.abort.assert_not_called()
    assert response.write.await_count == 2
    assert zlib.decompress(response.write.await_args_list[1].args[0][2:]) == bytes([1 ^ 14]) * size
