from __future__ import annotations

import asyncio
import json
import re
from collections.abc import AsyncIterator
from contextlib import AbstractAsyncContextManager
from typing import Final, Protocol

import aiohttp

from .activity import Activity
from .capabilities import MAX_CAPS_BYTES
from .const import LOG_TIMEOUT_SECONDS, PUSH_TIMEOUT_SECONDS

PUSH_TIMEOUT: Final = aiohttp.ClientTimeout(total=PUSH_TIMEOUT_SECONDS)
LOG_TIMEOUT: Final = aiohttp.ClientTimeout(total=LOG_TIMEOUT_SECONDS)
CAPS_TIMEOUT: Final = aiohttp.ClientTimeout(total=PUSH_TIMEOUT_SECONDS)
AUTH_STATUSES: Final = frozenset({401, 403})


class PanelContent(Protocol):
    def iter_chunked(self, size: int, /) -> AsyncIterator[bytes]: ...


class PanelResponse(Protocol):
    @property
    def status(self) -> int: ...
    @property
    def content(self) -> PanelContent: ...


class PanelSession(Protocol):
    def request(
        self,
        method: str,
        url: str,
        *,
        headers: dict[str, str],
        allow_redirects: bool,
        data: str | bytes | None,
        timeout: aiohttp.ClientTimeout,
    ) -> AbstractAsyncContextManager[PanelResponse]: ...


class PanelError(Exception):
    pass


class PanelConnectionError(PanelError):
    pass


class PanelConnectError(PanelConnectionError):
    pass


class PanelAuthError(PanelError):
    pass


class PanelResponseError(PanelError):
    pass


class NoticeRejectedError(PanelResponseError):
    pass


class PanelDebugDisabledError(PanelError):
    pass


class PanelClient:
    def __init__(
        self,
        session: PanelSession,
        host: str,
        port: int,
        api_key: str,
    ) -> None:
        self.ota_lock = asyncio.Lock()
        self._wire = asyncio.Lock()
        self.notice_page = 0
        self.activity = Activity()
        self._pet_counts: tuple[int, int, int] | None = None
        self._pet_delta: tuple[int, int, int] | None = None
        self._page_counts: tuple[int, ...] | None = None
        self._page_delta = (0, 0)
        self._session = session
        self._host = host
        self._port = port
        self._headers = {"X-Panel-Key": api_key}

    @property
    def host_port(self) -> str:
        return f"{self._host}:{self._port}"

    @property
    def base_url(self) -> str:
        return f"http://{self.host_port}"

    def _read_pet_events(self, raw: object) -> None:
        if not isinstance(raw, str) or not re.fullmatch(r"[0-9a-f]{24}", raw):
            return
        current = (int(raw[:8], 16), int(raw[8:16], 16), int(raw[16:], 16))
        previous = self._pet_counts
        self._pet_counts = current
        if previous is None or previous == current:
            return
        taps, meals, naps = (new - old for new, old in zip(current, previous, strict=True))
        if min(taps, meals, naps) >= 0:
            pending = self._pet_delta or (0, 0, 0)
            self._pet_delta = (pending[0] + taps, pending[1] + meals, pending[2] + naps)

    def take_pet_events(self) -> tuple[int, int, int] | None:
        events = self._pet_delta
        self._pet_delta = None
        return events

    def _read_page_events(self, raw: object) -> None:
        if not isinstance(raw, str) or not re.fullmatch(r"[0-9a-f]{32}", raw):
            self._page_counts = None
            self._page_delta = (0, 0)
            return
        current = tuple(int(raw[i : i + 8], 16) for i in range(0, 32, 8))
        previous = self._page_counts
        self._page_counts = current
        if previous is None or previous == current:
            return
        changes = [new - old for new, old in zip(current, previous, strict=True)]
        if min(changes) < 0 or sum(changes) > 64:
            self._page_delta = (0, 0)
            return
        back, forward, speech_back, speech_forward = changes
        self._page_delta = (
            self._page_delta[0] + forward - back,
            self._page_delta[1] + speech_forward - speech_back,
        )

    def take_page_events(self) -> tuple[int, int]:
        delta = self._page_delta
        self._page_delta = (0, 0)
        return delta

    async def _request(
        self,
        method: str,
        path: str,
        request_timeout: aiohttp.ClientTimeout,
        *,
        data: str | bytes | None = None,
        content_type: str | None = None,
    ) -> tuple[int, str]:
        if path != "/ota" and self.ota_lock.locked():
            async with self.ota_lock:
                pass
        headers = dict(self._headers)
        if content_type:
            headers["Content-Type"] = content_type
        try:
            async with (
                asyncio.timeout(request_timeout.total),
                self._wire,
                self._session.request(
                    method,
                    f"{self.base_url}{path}",
                    headers=headers,
                    allow_redirects=False,
                    data=data,
                    timeout=request_timeout,
                ) as response,
            ):
                if response.status in AUTH_STATUSES:
                    raise PanelAuthError(f"HTTP {response.status}")
                limit = 32768 if path.startswith("/logs?") else MAX_CAPS_BYTES
                if path in ("/ota", "/v2/notify"):
                    limit = 256
                raw = bytearray()
                async for chunk in response.content.iter_chunked(4096):
                    if len(raw) + len(chunk) > limit:
                        raise PanelResponseError("panel_response_too_large")
                    raw.extend(chunk)
                body = raw.decode()
                if response.status == 204:
                    headers = getattr(response, "headers", {})
                    self._read_pet_events(headers.get("X-Paul-Events"))
                    if "X-Paul-Pages" in headers or "X-Paul-Events" in headers:
                        self._read_page_events(headers.get("X-Paul-Pages"))
                    self.activity.read(headers.get("X-Paul-Activity"))
                return response.status, body
        except UnicodeError:
            raise PanelResponseError("invalid_response_encoding") from None
        except (aiohttp.ClientConnectorError, aiohttp.ConnectionTimeoutError) as err:
            raise PanelConnectError(type(err).__name__) from None
        except (aiohttp.ClientError, TimeoutError, OSError) as err:
            raise PanelConnectionError(type(err).__name__) from None

    async def async_ota_status(self) -> tuple[str, bool, bool, str]:
        status, body = await self._request("GET", "/ota", PUSH_TIMEOUT)
        if status != 200:
            raise PanelResponseError(f"ota_status_{status}")
        try:
            data = json.loads(body)
        except ValueError, RecursionError:
            raise PanelResponseError("invalid_ota_status") from None
        if isinstance(data, dict):
            version, ready, key = data.get("version"), data.get("ready"), data.get("key_id")
            confirmed = data.get("confirmed")
            if (
                isinstance(confirmed, bool)
                and isinstance(version, str)
                and re.fullmatch(r"(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){2}", version)
                and all(int(part) <= 65535 for part in version.split("."))
                and isinstance(ready, bool)
                and isinstance(key, str)
                and re.fullmatch(r"[0-9a-f]{16}", key)
            ):
                return version, ready, confirmed, key
        raise PanelResponseError("invalid_ota_status")

    async def async_ota_install(self, payload: bytes) -> None:
        status, body = await self._request(
            "POST",
            "/ota",
            aiohttp.ClientTimeout(total=180),
            data=payload,
            content_type="application/octet-stream",
        )
        if status != 200:
            raise PanelResponseError(f"ota_install_{status}")
        try:
            ack = json.loads(body)
        except ValueError, RecursionError:
            raise PanelResponseError("invalid_ota_ack") from None
        if not isinstance(ack, dict) or ack.get("accepted") is not True:
            raise PanelResponseError("invalid_ota_ack")

    async def async_validate(self) -> None:
        status, _ = await self._request("GET", "/logs?level=error", LOG_TIMEOUT)
        if status == 200:
            return
        raise PanelResponseError(f"HTTP {status}")

    async def async_push(self, path: str) -> None:
        await self._post_no_content(path)

    async def async_react(self, path: str) -> None:
        await self._post_no_content(path)

    async def async_visitor(self, token: bytes) -> None:
        if token and not re.fullmatch(rb"[0-9a-f]{64}", token):
            raise PanelResponseError("invalid_visitor_token")
        await self._post_no_content("/v2/visitor", token)

    async def async_notify(self, payload: str) -> tuple[int, str, int]:
        status, body = await self._request(
            "POST", "/v2/notify", PUSH_TIMEOUT, data=payload.encode(), content_type="text/plain"
        )
        if status in (400, 413):
            raise NoticeRejectedError("notification_rejected")
        if status != 200:
            raise PanelResponseError("invalid_notification_response")
        try:
            data = json.loads(body)
        except ValueError, RecursionError:
            raise PanelResponseError("invalid_notification_response") from None
        if not isinstance(data, dict):
            raise PanelResponseError("invalid_notification_response")
        page = data.get("page", 0)
        identifier, state, remaining = data.get("id"), data.get("status"), data.get("remaining_ms")
        if (
            type(page) is not int
            or not 0 <= page <= 255
            or type(identifier) is not int
            or not 0 <= identifier <= 0xFFFFFFFF
            or type(remaining) is not int
            or not 0 <= remaining <= 86400000
            or state
            not in (
                "empty",
                "showing",
                "blocked",
                "ready",
                "badge",
                "open",
                "later",
                "read",
                "expired",
                "next",
                "prev",
            )
            or (identifier == 0) != (state == "empty")
        ):
            raise PanelResponseError("invalid_notification_response")
        self.notice_page = page
        return identifier, state, remaining

    async def _post_no_content(self, path: str, data: bytes | None = None) -> None:
        status, _ = await self._request(
            "POST",
            path,
            PUSH_TIMEOUT,
            data=data,
            content_type="application/octet-stream" if data is not None else None,
        )
        if status == 204:
            return
        raise PanelResponseError(f"HTTP {status}")

    async def async_negotiate(self, *, retry: bool) -> dict[str, object]:
        if retry:
            for delay in (0.15, 0.3, 0.45, 0.6):
                try:
                    return await self.async_get_caps()
                except PanelConnectionError:
                    await asyncio.sleep(delay)
        return await self.async_get_caps()

    async def async_get_caps(self) -> dict[str, object]:
        status, body = await self._request("GET", "/v2/caps", CAPS_TIMEOUT)
        if status != 200:
            raise PanelResponseError(f"HTTP {status}")
        try:
            parsed = json.loads(body)
        except (ValueError, RecursionError) as err:
            raise PanelResponseError("invalid_caps_json") from err
        if not isinstance(parsed, dict):
            raise PanelResponseError("invalid_caps")
        return parsed

    async def async_post_state(self, payload: str) -> tuple[int, str]:
        if len(payload.encode("utf-8")) > 1024:
            raise PanelResponseError("state_payload_too_large")
        return await self._request(
            "POST",
            "/v2/state",
            PUSH_TIMEOUT,
            data=payload,
            content_type="text/plain",
        )

    async def async_react_v2(self, path: str) -> tuple[int, str]:
        return await self._request("POST", path, PUSH_TIMEOUT)

    async def async_fetch_debug(self, section: str = "all") -> dict[str, object]:
        allowed = ("identity", "runtime", "display", "reactions", "network", "all")
        if section not in allowed:
            raise PanelResponseError("invalid_debug_section")
        path = "/debug" if section == "all" else f"/debug?section={section}"
        status, body = await self._request("GET", path, LOG_TIMEOUT)
        if status in (404, 501):
            raise PanelDebugDisabledError(f"HTTP {status}")
        if status != 200:
            raise PanelResponseError(f"HTTP {status}")
        try:
            parsed = json.loads(body)
        except (ValueError, RecursionError) as err:
            raise PanelResponseError("invalid_debug_json") from err
        if not isinstance(parsed, dict):
            raise PanelResponseError("invalid_debug")
        if parsed.get("enabled") is False or parsed.get("disabled") is True:
            raise PanelDebugDisabledError("debug_disabled")
        return parsed

    async def async_fetch_logs(self, level: str) -> str:
        status, body = await self._request("GET", f"/logs?level={level}", LOG_TIMEOUT)
        if status == 200:
            return body
        raise PanelResponseError(f"HTTP {status}")
