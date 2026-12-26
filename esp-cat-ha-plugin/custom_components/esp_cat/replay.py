from __future__ import annotations

import asyncio
import itertools
import json
import logging
import math
import re
import shutil
from collections import deque
from collections.abc import AsyncIterator, Callable, Mapping
from datetime import timedelta
from typing import TYPE_CHECKING, Protocol
from urllib.parse import urlsplit

from aiohttp import ClientTimeout
from homeassistant.components.recorder import history
from homeassistant.config_entries import ConfigEntryState
from homeassistant.const import CONF_URL
from homeassistant.core import HomeAssistant
from homeassistant.core import callback as ha_callback
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.recorder import get_instance
from homeassistant.util import dt as dt_util

from .protocol.config import replay_errors
from .protocol.schema import DEFAULTS

if TYPE_CHECKING:
    from homeassistant.components.mqtt import ReceiveMessage

_LOGGER = logging.getLogger(__name__)
DURATION_SECONDS = 60
FRAME_BYTES = 192 * 128 * 9 // 8
CACHE_FRAMES = 24
FPS = 3
MAX_BYTES = 4 * 1024 * 1024


class FrigateClient(Protocol):
    async def async_get_reviews(
        self, *, cameras: list[str], labels: list[str], zones: list[str], severity: str, limit: int
    ) -> list[dict[str, object]]: ...

    async def get_auth_headers(self) -> Mapping[str, str]: ...


def review(payload: str | bytes, camera: str, zone: str) -> tuple[str, int, int] | None:
    if len(payload) > 65536:
        return None
    try:
        event = json.loads(payload)
    except ValueError, RecursionError:
        return None
    if not isinstance(event, dict) or event.get("type") != "end":
        return None
    return _match(event.get("after"), camera, zone)


def _match(after: object, camera: str, zone: str) -> tuple[str, int, int] | None:
    if (
        not isinstance(after, dict)
        or after.get("camera") != camera
        or after.get("severity") != "alert"
    ):
        return None
    data = after.get("data")
    if not isinstance(data, dict):
        return None
    objects, zones = data.get("objects"), data.get("zones")
    if (
        not isinstance(objects, list)
        or "person" not in objects
        or not isinstance(zones, list)
        or zone not in zones
    ):
        return None
    key, start, end = after.get("id"), after.get("start_time"), after.get("end_time")
    if (
        not isinstance(key, str)
        or not 1 <= len(key) <= 128
        or not isinstance(start, (int, float))
        or isinstance(start, bool)
        or not isinstance(end, (int, float))
        or isinstance(end, bool)
        or not 0 < start <= end <= 9999999999
    ):
        return None
    stop = math.ceil(end) + 2
    return key, max(0, int(start) - 2), stop


async def perimeter_preview(hass: HomeAssistant, camera: str, stamp: int) -> bytes | None:
    return await preview(hass, camera, stamp - 6, stamp + 4)


async def last_detection(hass: HomeAssistant, entity: str) -> int:
    if not entity or "recorder" not in hass.config.components:
        return 0
    now = dt_util.utcnow()
    rows = await get_instance(hass).async_add_executor_job(
        history.state_changes_during_period,
        hass,
        now - timedelta(hours=1),
        now,
        entity,
        True,
        True,
        32,
        False,
    )
    states = sorted(rows.get(entity, []), key=lambda s: s.last_changed)
    return max(
        (
            int(b.last_changed.timestamp())
            for a, b in itertools.pairwise(states)
            if a.state == "off" and b.state == "on"
        ),
        default=0,
    )


async def latest(hass: HomeAssistant, camera: str, zone: str, entity: str = "") -> bytes | None:
    entries = [
        entry
        for entry in hass.config_entries.async_entries("frigate")
        if entry.state == ConfigEntryState.LOADED
    ]
    if len(entries) != 1:
        return None
    client: FrigateClient = hass.data["frigate"][entries[0].entry_id]["client"]
    async with asyncio.timeout(15):
        events = await client.async_get_reviews(
            cameras=[camera], labels=["person"], zones=[zone], severity="alert", limit=5
        )
        stamp = await last_detection(hass, entity)
        for event in events:
            if match := _match(event, camera, zone):
                if stamp > match[2]:
                    break
                return await preview(hass, camera, match[1], match[2])
        if stamp:
            return await perimeter_preview(hass, camera, stamp)
    return None


async def preview(hass: HomeAssistant, camera: str, start: int, end: int) -> bytes | None:
    if not re.fullmatch(r"[a-zA-Z0-9_-]{1,128}", camera) or not 0 <= start < end <= 9999999999:
        return None
    start = max(start, end - 60)
    entries = [
        entry
        for entry in hass.config_entries.async_entries("frigate")
        if entry.state == ConfigEntryState.LOADED
    ]
    if len(entries) != 1:
        return None
    entry = entries[0]
    base = str(entry.data[CONF_URL]).rstrip("/")
    url = urlsplit(base)
    if (
        url.scheme not in ("http", "https")
        or not url.hostname
        or url.username is not None
        or url.query
        or url.fragment
    ):
        return None
    client: FrigateClient = hass.data["frigate"][entry.entry_id]["client"]
    headers = await client.get_auth_headers()
    session = async_get_clientsession(hass, verify_ssl=entry.data.get("validate_ssl", True))
    async with session.get(
        f"{base}/api/{camera}/start/{start}/end/{end}/preview.mp4",
        headers=headers,
        allow_redirects=False,
        timeout=ClientTimeout(total=12),
    ) as response:
        if response.status != 200 or (response.content_length or 0) > MAX_BYTES:
            return None
        buf = bytearray()
        async for part in response.content.iter_chunked(65536):
            if len(buf) + len(part) > MAX_BYTES:
                return None
            buf.extend(part)
        return bytes(buf) if buf[4:8] == b"ftyp" else None


async def subscribe(
    hass: HomeAssistant,
    config: Mapping[str, object],
    callback: Callable[[bytes], None],
    covered: Callable[[int, int], bool] | None = None,
) -> Callable[[], None]:
    camera = str(config.get("replay_camera") or "")
    if not camera or replay_errors(config) or "mqtt" not in hass.config.components:
        return lambda: None
    from homeassistant.components import mqtt

    zone = str(config["replay_zone"])
    topic = str(config.get("replay_topic") or DEFAULTS["replay_topic"])
    recent: deque[str] = deque(maxlen=64)
    task: asyncio.Task[None] | None = None

    async def load(start: int, end: int) -> None:
        try:
            async with asyncio.timeout(15):
                clip = await preview(hass, camera, start, end)
                if clip is None:
                    await asyncio.sleep(2)
                    clip = await preview(hass, camera, start, end)
        except Exception as err:
            _LOGGER.warning("Frigate replay unavailable (%s)", type(err).__name__)
            return
        if clip and task == asyncio.current_task() and not (covered and covered(start, end)):
            callback(clip)

    @ha_callback
    def receive(message: ReceiveMessage) -> None:
        nonlocal task
        if message.retain or not isinstance(message.payload, (str, bytes)):
            return
        match = review(message.payload, camera, zone)
        if match is None or match[0] in recent:
            return
        key, start, end = match
        recent.append(key)
        if covered and covered(start, end):
            return
        if task is not None and not task.done():
            task.cancel()
        task = hass.async_create_background_task(
            load(start, end), "ESP Cat replay", eager_start=False
        )

    detach = await mqtt.async_subscribe(hass, topic, receive)

    @ha_callback
    def unsubscribe() -> None:
        nonlocal task
        detach()
        if task is not None:
            task.cancel()
            task = None

    return unsubscribe


async def ffmpeg_binary() -> str:
    return await asyncio.to_thread(lambda: shutil.which("ffmpeg")) or "/usr/bin/ffmpeg"


async def _decode(mp4: bytes, rate: int, *, gate: bool = False) -> bytes:
    if len(mp4) > MAX_BYTES or mp4[4:8] != b"ftyp":
        return b""
    process = await asyncio.create_subprocess_exec(
        await ffmpeg_binary(),
        "-nostdin",
        "-loglevel",
        "quiet",
        "-threads",
        "1",
        "-protocol_whitelist",
        "pipe",
        "-f",
        "mp4",
        "-i",
        "pipe:0",
        "-an",
        "-sn",
        "-filter_threads",
        "1",
        "-vf",
        "scale=160:90"
        if gate
        else f"fps={rate}:round=up,scale=192:128:force_original_aspect_ratio=decrease,"
        "pad=192:128:(ow-iw)/2:(oh-ih)/2",
        "-pix_fmt",
        "gray" if gate else "yuv410p",
        "-frames:v",
        "48" if gate else str(rate * DURATION_SECONDS),
        "-threads:v",
        "1",
        "-f",
        "rawvideo",
        "pipe:1",
        stdin=asyncio.subprocess.PIPE,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.DEVNULL,
    )
    try:
        async with asyncio.timeout(8):
            video, _ = await process.communicate(mp4)
    finally:
        if process.returncode is None:
            process.kill()
            await process.communicate()
    if process.returncode:
        return b""
    return video


def crossed(video: bytes, rect: tuple[int, int, int, int]) -> bool:
    x, y, r, b = rect
    left, top, right, bottom = x * 160 // 100, y * 90 // 100, r * 160 // 100, b * 90 // 100
    size = 160 * 90
    if len(video) % size or len(video) < 3 * size:
        return False
    needed = max(8, (right - left) * (bottom - top) // 15)
    prior = False
    for offset in range(size, len(video), size):
        if sum(abs(video[j] - video[j - size]) > 25 for j in range(offset, offset + size, 71)) > 32:
            prior = False
            continue
        moved = (
            sum(
                abs(video[j] - video[j - size]) > 25
                for row in range(top, bottom)
                for j in range(offset + row * 160 + left, offset + row * 160 + right)
            )
            >= needed
        )
        if prior and moved:
            return True
        prior = moved
    return False


async def gate_preview(
    hass: HomeAssistant, camera: str, stamp: int, rect: tuple[int, int, int, int]
) -> bytes | None:
    clip = await preview(hass, camera, stamp - 7, stamp + 5)
    if not clip:
        raise OSError("Preview not ready")
    video = await _decode(clip, 1, gate=True)
    if len(video) < 3 * 160 * 90:
        raise OSError("Incomplete passage preview")
    match = await asyncio.to_thread(crossed, video, rect)
    return clip if match else None


async def frames(mp4: bytes, *, smooth: bool = False) -> AsyncIterator[bytes]:
    rate = 6 if smooth else FPS
    video = await _decode(mp4, rate)
    if not video or len(video) % FRAME_BYTES:
        return
    loop = asyncio.get_running_loop()
    frames: tuple[bytes, ...] = ()
    if smooth and len(video) <= CACHE_FRAMES * FRAME_BYTES:
        frames = tuple(video[i : i + FRAME_BYTES] for i in range(0, len(video), FRAME_BYTES))
        video = b""
    started = loop.time()
    index = 0
    while index < DURATION_SECONDS * rate:
        await asyncio.sleep(max(0, started + index / rate - loop.time()))
        index = max(index, int((loop.time() - started) * rate))
        if index >= DURATION_SECONDS * rate:
            break
        if frames:
            yield frames[index % len(frames)]
        else:
            offset = index * FRAME_BYTES % len(video)
            yield video[offset : offset + FRAME_BYTES]
        index += 1
