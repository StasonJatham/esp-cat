from __future__ import annotations

import asyncio
import logging
import re
import secrets
import socket
import zlib
from collections.abc import AsyncGenerator, Callable, Mapping
from contextlib import suppress
from urllib.parse import urlsplit

from aiohttp import ClientError, HttpVersion10, web
from homeassistant.const import STATE_OFF, STATE_ON, STATE_UNAVAILABLE, STATE_UNKNOWN
from homeassistant.core import EventStateChangedData, HomeAssistant
from homeassistant.exceptions import HomeAssistantError
from homeassistant.helpers.http import HomeAssistantView
from homeassistant.util.hass_dict import HassKey

from . import replay
from .api import PanelClient, PanelError
from .protocol.config import gate_rect

_LOGGER = logging.getLogger(__name__)
WIDTH, HEIGHT = 240, 216
VISITOR_BYTES = WIDTH * HEIGHT * 9 // 8
VIDEO_CHUNK = 1460
ACTIVE: HassKey[set[VisitorStream]] = HassKey("esp_cat_active_visitors")
CROP_X = {"left": "0", "center": "(iw-ow)/2", "right": "iw-ow"}
FIT = (
    f"fps=3,scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=decrease,"
    f"pad={WIDTH}:{HEIGHT}:(ow-iw)/2:(oh-ih)/2"
)


async def camera_source(hass: HomeAssistant, camera: str) -> str | None:
    from homeassistant.components.camera import async_get_stream_source

    return await async_get_stream_source(hass, camera)


def video_filter(framing: str) -> str:
    x = CROP_X.get(framing)
    if x is None:
        return FIT
    return (
        f"fps=3,scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=increase,"
        f"crop={WIDTH}:{HEIGHT}:{x}:(ih-oh)/2"
    )


def delta_packet(current: bytes, previous: bytes) -> bytes:
    if len(current) not in (replay.FRAME_BYTES, 160 * 144 * 9 // 8) or (
        previous and len(previous) != len(current)
    ):
        raise ValueError("Invalid video frame size")
    diff = int.from_bytes(current, "little") ^ int.from_bytes(previous, "little")
    packet = zlib.compress(diff.to_bytes(len(current), "little"), 6)
    return len(packet).to_bytes(2, "big") + packet


async def open_camera(
    source: str, framing: str = "fit", *, compact: bool = False, smooth: bool = False
) -> asyncio.subprocess.Process:
    url = urlsplit(source)
    if (
        url.scheme != "rtsp"
        or not url.hostname
        or url.username is not None
        or url.query
        or url.fragment
    ):
        raise ValueError("Expected local RTSP camera without credentials")
    return await asyncio.create_subprocess_exec(
        await replay.ffmpeg_binary(),
        "-nostdin",
        "-loglevel",
        "quiet",
        "-rtsp_transport",
        "tcp",
        "-probesize",
        "32768",
        "-analyzeduration",
        "1",
        "-fpsprobesize",
        "0",
        "-threads",
        "1",
        "-i",
        source,
        "-an",
        "-sn",
        "-filter_threads",
        "1",
        "-vf",
        video_filter(framing)
        .replace("240:216", "160:144")
        .replace("fps=3", "fps=4" if smooth else "fps=2")
        if compact
        else video_filter(framing),
        "-pix_fmt",
        "yuv410p",
        "-threads:v",
        "1",
        "-flush_packets",
        "1",
        "-f",
        "rawvideo",
        "pipe:1",
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.DEVNULL,
        limit=VISITOR_BYTES,
    )


class VisitorStream:
    def __init__(
        self,
        hass: HomeAssistant,
        client: PanelClient,
        config: Mapping[str, object],
        meeting: Callable[[], bool],
    ) -> None:
        self.hass = hass
        self.client = client
        self.sensor = str(config.get("visitor_entity", ""))
        self.doorbell = str(config.get("doorbell_entity") or "")
        self._pending: dict[asyncio.Task[None], str] = {}
        self._ring_task: asyncio.Task[None] | None = None
        self._ring_playing = False
        self._property_task: asyncio.Task[None] | None = None
        self._played_edge = 0
        self.gate_sensor = str(config.get("gate_person_entity") or "")
        self.gate = gate_rect(config.get("replay_gate"))
        self.property_sensor = str(config.get("visitor_property_entity", ""))
        self.camera = str(config.get("visitor_camera_entity", ""))
        self.framing = str(config.get("visitor_framing", "fit"))
        self.meeting = meeting
        self.task: asyncio.Task[None] | None = None
        self.stopped = False
        self._token: bytes | None = None
        self._reader: asyncio.Task[None] | None = None

        self.replay_zone = str(config.get("replay_zone") or "")
        self.replay_camera = str(config.get("replay_camera") or "")
        self.clip: bytes | None = None
        self.testing = False
        self._holding = False
        self._expiry: asyncio.TimerHandle | None = None
        self._connected = asyncio.Event()

    def _live(self) -> bool:
        return bool(
            self.camera.startswith("camera.")
            and (
                self.testing
                or self._holding
                or (
                    self.sensor.startswith("binary_sensor.")
                    and self.hass.states.is_state(self.sensor, STATE_ON)
                )
            )
            and (state := self.hass.states.get(self.camera)) is not None
            and state.state not in (STATE_UNAVAILABLE, STATE_UNKNOWN)
        )

    def _active(self) -> bool:
        return (
            not self.stopped
            and ACTIVE in self.hass.data
            and not self.meeting()
            and (self.clip is not None or self._live())
        )

    def _reset(self) -> None:
        if self._expiry is not None:
            self._expiry.cancel()
            self._expiry = None
        self._ring_playing = False
        self.clip = None
        self.testing = False
        self._holding = False

    def _expire(self) -> None:
        self._reset()
        self.refresh()

    def play(self, clip: bytes, *, doorbell: bool = False) -> None:
        if not doorbell and (self._ring_playing or self._ring_task is not None):
            return
        if self.stopped or self.meeting() or self._live():
            return
        if self._property_task and self._property_task is not asyncio.current_task():
            self._property_task.cancel()
        self._reset()
        self._ring_playing = doorbell
        self.clip = clip
        self._expiry = asyncio.get_running_loop().call_later(replay.DURATION_SECONDS, self._expire)
        if self.task is not None:
            self.task.cancel()
        self.refresh()

    async def test_video(self, *, use_replay: bool) -> None:
        if self.meeting() or self.stopped or self._active():
            raise HomeAssistantError("Video test unavailable during a meeting or active video")
        if use_replay:
            if not self.replay_camera:
                raise HomeAssistantError("Configure a Frigate replay camera first")
            try:
                clip = await replay.latest(
                    self.hass, self.replay_camera, self.replay_zone, self.property_sensor
                )
            except Exception:
                raise HomeAssistantError("Cannot load the latest completed Frigate event") from None
            if not clip:
                raise HomeAssistantError("Frigate preview unavailable")
            self.play(clip)
        else:
            self.testing = True
            if not self._live():
                self._reset()
                raise HomeAssistantError("Configure an available live camera first")
            self._expiry = asyncio.get_running_loop().call_later(30, self._expire)
            self.refresh()

    def _track(self, task: asyncio.Task[None], kind: str) -> asyncio.Task[None]:
        self._pending[task] = kind
        task.add_done_callback(self._pending.pop)
        return task

    def _signal(self, path: str) -> None:
        if any(
            kind == path and not task.done() and not task.cancelling()
            for task, kind in self._pending.items()
        ):
            return
        _ = self._track(
            self.hass.async_create_task(
                self._push_signal(path), "ESP Cat signal", eager_start=False
            ),
            path,
        )

    async def _push_signal(self, path: str) -> None:
        if not self.stopped and self.meeting() == (path == "/v2/bell/quiet"):
            with suppress(PanelError):
                await self.client.async_push(path)

    async def _ring(self, end: int) -> None:
        try:
            if self.stopped or self.meeting():
                return
            try:
                await self.client.async_push("/v2/bell")
            except PanelError as err:
                _LOGGER.warning("ESP Cat bell unavailable (%s)", type(err).__name__)
            if not self.replay_camera or self._live():
                return
            async with asyncio.timeout(15):
                clip = await replay.preview(self.hass, self.replay_camera, end - 60, end)
                if clip is None:
                    await asyncio.sleep(2)
                    clip = await replay.preview(self.hass, self.replay_camera, end - 60, end)
            if clip and self._ring_task is asyncio.current_task():
                self.play(clip, doorbell=True)
        except Exception as err:
            _LOGGER.warning("Doorbell replay unavailable (%s)", type(err).__name__)
        finally:
            if self._ring_task is asyncio.current_task():
                self._ring_task = None

    def state_changed(self, data: EventStateChangedData) -> None:
        if self.stopped:
            return
        old, new = data.get("old_state"), data.get("new_state")
        if (
            self.doorbell
            and data.get("entity_id") == self.doorbell
            and old is not None
            and old.state == STATE_OFF
            and new is not None
            and new.state == STATE_ON
            and self.hass.is_running
        ):
            if self.meeting():
                self.refresh()
                self._signal("/v2/bell/quiet")
                return
            if self._ring_task is not None:
                self._ring_task.cancel()
            if self.clip is not None:
                self._reset()
            self._ring_task = self._track(
                self.hass.async_create_task(
                    self._ring(int(new.last_changed.timestamp())),
                    "ESP Cat doorbell",
                    eager_start=False,
                ),
                "ring",
            )
        if (
            data.get("entity_id") == self.sensor
            and new is not None
            and new.state == STATE_ON
            and (old is None or old.state != STATE_ON)
            and not self.meeting()
        ):
            if self.clip is not None and self.task is not None:
                self.task.cancel()
            self._reset()
            self._holding = True
            self._expiry = asyncio.get_running_loop().call_later(60, self._expire)
        self.refresh()
        if (
            self.gate
            and self.replay_camera
            and self.gate_sensor
            and data.get("entity_id") == self.gate_sensor
            and old is not None
            and old.state == STATE_OFF
            and new is not None
            and new.state == STATE_ON
            and self.hass.is_running
            and not self.meeting()
            and not self._active()
            and not self._property_task
            and not self._ring_task
        ):
            self._property_task = self._track(
                self.hass.async_create_background_task(
                    self._perimeter(int(new.last_changed.timestamp()), gate=True), "ESP Cat passage"
                ),
                "passage",
            )
        if (
            data.get("entity_id") == self.property_sensor
            and self.property_sensor != self.sensor
            and old is not None
            and new is not None
            and {old.state, new.state} == {STATE_ON, STATE_OFF}
            and self.hass.is_running
            and not self.meeting()
        ):
            self._signal("/v2/watch")
            if (
                new.state == STATE_ON
                and self.replay_camera
                and not self.stopped
                and not self._live()
            ):
                if self._property_task:
                    self._property_task.cancel()
                self._property_task = self._track(
                    self.hass.async_create_background_task(
                        self._perimeter(int(new.last_changed.timestamp())), "ESP Cat perimeter"
                    ),
                    "perimeter",
                )

    def covered(self, start: int, end: int) -> bool:
        return bool(self._played_edge and start <= self._played_edge <= end)

    async def _perimeter(self, stamp: int, *, gate: bool = False) -> None:
        try:
            for wait in (7, 4) if gate else (5, 4, 8, 15):
                await asyncio.sleep(wait)
                if (
                    self.stopped
                    or self.meeting()
                    or self._live()
                    or self._ring_playing
                    or self._ring_task
                ):
                    return
                try:
                    if gate and self.gate:
                        clip = await replay.gate_preview(
                            self.hass, self.replay_camera, stamp, self.gate
                        )
                        if not clip:
                            return
                    else:
                        clip = await replay.perimeter_preview(self.hass, self.replay_camera, stamp)
                except TimeoutError, OSError, ClientError:
                    continue
                if clip:
                    self.play(clip)
                    if self.clip is clip:
                        self._played_edge = stamp
                    return
            _LOGGER.warning("ESP Cat perimeter preview unavailable after retries")
        finally:
            if self._property_task is asyncio.current_task():
                self._property_task = None

    def refresh(self) -> None:
        if self.stopped:
            return
        stale = "/v2/watch" if self.meeting() else "/v2/bell/quiet"
        for task, kind in self._pending.items():
            if kind == stale and not task.cancelling():
                task.cancel()
        if self._property_task and (self.meeting() or self._live() or self._ring_task):
            self._property_task.cancel()
        if self._ring_task is not None and self.meeting():
            self._ring_task.cancel()
            self._ring_task = None
        if self.meeting() or (self.clip is not None and self._live()):
            if self.clip is not None and self.task is not None and not self.task.cancelling():
                self.task.cancel()
            self._reset()
        if self._active():
            if self.task is None:
                self.task = self.hass.async_create_background_task(self._run(), "ESP Cat visitor")
                self.task.add_done_callback(self._done)
        elif self.task is not None and not self.task.cancelling():
            self.task.cancel()

    def _done(self, task: asyncio.Task[None]) -> None:
        self.task = None
        if task.cancelled() and not self.hass.is_stopping:
            self.refresh()

    async def stop(self) -> None:
        self.stopped = True
        self._reset()
        tasks = list(self._pending)
        if self.task is not None:
            tasks.append(self.task)
        for task in tasks:
            if not task.cancelling():
                task.cancel()
        if tasks:
            await asyncio.gather(*tasks, return_exceptions=True)
        self._ring_task = self._property_task = None

    async def _run(self) -> None:
        self._token = secrets.token_hex(32).encode("ascii")
        sessions = self.hass.data[ACTIVE]
        sessions.add(self)
        try:
            while self._active():
                try:
                    if self._reader is None:
                        self._connected.clear()
                        await self.client.async_visitor(self._token)
                        try:
                            async with asyncio.timeout(12):
                                await self._connected.wait()
                        except TimeoutError:
                            continue
                    await asyncio.sleep(12)
                except PanelError:
                    await asyncio.sleep(2)
        finally:
            self._token = None
            sessions.discard(self)
            if self._reader is not None:
                self._reader.cancel()
                with suppress(asyncio.CancelledError):
                    await self._reader
            with suppress(PanelError):
                await self.client.async_visitor(b"")

    def authorized(self, token: bytes) -> bool:
        return (
            self._token is not None
            and secrets.compare_digest(self._token, token)
            and self._active()
            and self.task is not None
            and not self.task.cancelling()
        )

    async def serve(self, request: web.Request) -> web.StreamResponse:
        if self._reader is not None:
            raise web.HTTPConflict
        response = web.StreamResponse(headers={"Cache-Control": "no-store"})
        modern = request.headers.get("X-ESP-Cat-Video") == "2"
        if self.clip is not None and not modern:
            raise web.HTTPForbidden
        if modern:
            encoding = "replay" if self.clip is not None else "compact"
            if request.headers.get("X-ESP-Cat-Delta") == "1":
                encoding = "delta-replay" if self.clip is not None else "delta-live"
            response.headers["X-ESP-Cat-Video"] = encoding
        self._connected.set()
        response.content_type = "application/octet-stream"
        response.force_close()
        self._reader = self.hass.async_create_background_task(
            self._stream(request, response), "ESP Cat camera"
        )
        try:
            with suppress(asyncio.CancelledError):
                await self._reader
        finally:
            self._reader = None
        if not response.prepared:
            raise web.HTTPServiceUnavailable
        return response

    async def _video(self, compact: bool, smooth: bool) -> AsyncGenerator[bytes]:
        if self.clip is not None:
            async for frame in replay.frames(self.clip, smooth=smooth):
                yield frame
            return
        async with asyncio.timeout(5):
            source = await camera_source(self.hass, self.camera)
        if not source or not self._active():
            return
        process = await open_camera(source, self.framing, compact=compact, smooth=smooth)
        try:
            if process.stdout is None:
                return
            size = 160 * 144 * 9 // 8 if compact else VISITOR_BYTES
            while self._active():
                async with asyncio.timeout(5):
                    data = await process.stdout.readexactly(size)
                yield data
        finally:
            if process.returncode is None:
                with suppress(ProcessLookupError):
                    process.kill()
            await process.communicate()

    async def _stream(self, request: web.Request, response: web.StreamResponse) -> None:
        transport = request.transport
        if transport is None or not self._active():
            return
        smooth = response.headers.get("X-ESP-Cat-Video", "").startswith("delta-")
        previous = b""
        packets: dict[tuple[bytes, bytes], bytes] | None = (
            {} if response.headers.get("X-ESP-Cat-Video") == "delta-replay" else None
        )
        video = self._video("X-ESP-Cat-Video" in response.headers, smooth)
        try:
            sock = transport.get_extra_info("socket")
            if sock is not None:
                sock.setsockopt(socket.SOL_SOCKET, socket.SO_SNDBUF, 8192)
            transport.set_write_buffer_limits(high=VISITOR_BYTES, low=0)
            loop = asyncio.get_running_loop()
            blocked_since: float | None = None
            async for frame in video:
                if not self._active() or transport.is_closing():
                    break
                if not response.prepared:
                    await response.prepare(request)
                if transport.get_write_buffer_size():
                    if blocked_since is None:
                        blocked_since = loop.time()
                    elif loop.time() - blocked_since >= 4:
                        transport.abort()
                        break
                    continue
                blocked_since = None
                if smooth:
                    pair = (frame, previous)
                    if packets is not None and pair in packets:
                        data = packets[pair]
                    else:
                        data = await asyncio.to_thread(delta_packet, frame, previous)
                        if packets is not None:
                            if len(packets) <= replay.CACHE_FRAMES:
                                packets[pair] = data
                            else:
                                packets = None
                    previous = frame
                else:
                    data = frame
                async with asyncio.timeout(4):
                    for offset in range(0, len(data), VIDEO_CHUNK):
                        if offset and transport.get_write_buffer_size():
                            await asyncio.sleep(0.016)
                        if not self._active() or transport.is_closing():
                            return
                        await response.write(data[offset : offset + VIDEO_CHUNK])
        except OSError, EOFError, HomeAssistantError, ValueError, ImportError:
            return
        finally:
            await video.aclose()


class VisitorView(HomeAssistantView):
    url: str | None = "/api/esp_cat/visitor"
    name = "api:esp_cat:visitor"
    requires_auth = False

    def __init__(self, hass: HomeAssistant) -> None:
        self.sessions: set[VisitorStream] = set()
        hass.data[ACTIVE] = self.sessions

    async def get(self, request: web.Request) -> web.StreamResponse:
        auth = request.headers.getall("Authorization", [])
        if len(auth) != 1 or not re.fullmatch(r"Bearer [0-9a-f]{64}", auth[0]):
            raise web.HTTPForbidden
        token = auth[0][7:].encode("ascii")
        for session in self.sessions:
            if session.authorized(token):
                if request.version != HttpVersion10:
                    raise web.HTTPBadRequest
                return await session.serve(request)
        raise web.HTTPForbidden
