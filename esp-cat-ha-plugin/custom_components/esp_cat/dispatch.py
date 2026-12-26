from __future__ import annotations

import asyncio
import logging
import time
from asyncio import sleep
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

from homeassistant.util import dt as dt_util

from .api import (
    AUTH_STATUSES,
    PanelAuthError,
    PanelConnectError,
    PanelConnectionError,
    PanelResponseError,
)
from .capabilities import (
    AckParseError,
    AnimationValidationError,
    animation_default_duration,
    caps_supports_state_wire,
    encode_normalized_state,
    normalize_runtime_state,
    parse_v2_ack,
    runtime_duration_ms,
    select_animation,
)
from .const import (
    RETRY_DELAYS,
)
from .director import select_action, state_to_reaction
from .reaction import (
    ReactionValidationError,
    build_reaction_path,
    merge_reaction,
    normalize_reaction,
    reaction_signature,
)
from .story import normalize_sequence

_LOGGER = logging.getLogger(__name__)

if TYPE_CHECKING:
    from .coordinator import ESPCatCoordinator
DEFAULT_ACTIVE_WINDOW_MS = 3000


class MeetingActiveError(Exception):
    pass


async def _observe_interaction(
    coordinator: ESPCatCoordinator, action: str, emotion: str, *, social: bool
) -> None:
    now_ts = dt_util.now().timestamp()
    coordinator.personality.observe_interaction(action, emotion, now_ts, social=social)
    await coordinator._save_personality_if_changed()


def _suppressed_result(
    coordinator: ESPCatCoordinator,
    reason: str,
    *,
    reaction: Mapping[str, Any] | None,
    state: Mapping[str, Any] | None,
    path: str | None,
    protocol: str,
    status: int = 200,
    preview: bool = False,
    payload: str | None = None,
) -> dict[str, Any]:
    result: dict[str, Any] = {
        "dispatched": False,
        "reason": reason,
        "outcome": "preview" if preview else "suppressed",
        "status": status,
        "protocol": protocol,
        "received": False,
        "accepted": None,
        "played": None,
        "reaction": dict(reaction) if reaction is not None else None,
    }
    if preview:
        result["preview"] = True
    if state is not None:
        result["state"] = state
    if path is not None:
        result["path"] = path
    if payload is not None:
        result["payload"] = payload
    return result


def can_retry(
    coordinator: ESPCatCoordinator, err: PanelConnectionError | PanelResponseError
) -> bool:
    if coordinator.meeting_active():
        raise MeetingActiveError from err
    return isinstance(err, PanelConnectError)


async def _send_v2_state_payload(coordinator: ESPCatCoordinator, payload: str) -> tuple[int, str]:
    last_error: PanelConnectionError | PanelResponseError | None = None
    for attempt, delay in enumerate((0.0, *RETRY_DELAYS)):
        if delay:
            await asyncio.sleep(delay)
        if coordinator._stopped:
            raise PanelConnectionError("stopped")
        if coordinator.meeting_active():
            raise MeetingActiveError
        try:
            status, body = await coordinator.client.async_post_state(payload)
        except PanelAuthError:
            raise
        except (PanelConnectionError, PanelResponseError) as err:
            last_error = err
            if not can_retry(coordinator, err):
                break
            _LOGGER.debug(
                "ESP Cat panel %s v2 state attempt %s failed: %s",
                coordinator.host_port,
                attempt + 1,
                err,
            )
            continue
        if status in AUTH_STATUSES:
            coordinator._handle_push_failure("auth", f"HTTP {status}")
            if not coordinator._reauth_started:
                coordinator._reauth_started = True
                coordinator.entry.async_start_reauth(coordinator.hass)
            raise PanelAuthError(f"HTTP {status}")
        if status in (200, 204, 409):
            coordinator._handle_push_success()
            return status, body
        if status == 400:
            coordinator._handle_push_success()
            raise PanelResponseError(f"HTTP {status}")
        last_error = PanelResponseError(f"HTTP {status}")
        break
    if last_error is None:
        raise PanelConnectionError("No panel request attempted")
    kind = "connection" if isinstance(last_error, PanelConnectionError) else "response"
    coordinator._handle_push_failure(kind, str(last_error))
    raise last_error


def _record_active_window(
    coordinator: ESPCatCoordinator, priority: int, duration_ms: int, sent_at: float
) -> None:
    if coordinator._stopped:
        return
    active_ms = duration_ms if duration_ms > 0 else DEFAULT_ACTIVE_WINDOW_MS
    coordinator.story_epoch += 1
    coordinator._active_priority = priority
    coordinator._active_until = sent_at + active_ms / 1000
    coordinator._schedule_active_clear(active_ms / 1000)


def _record_signature_cooldown(
    coordinator: ESPCatCoordinator, signature: str, sent_at: float
) -> None:
    history = coordinator._reaction_cooldowns
    history.pop(signature, None)
    if len(history) >= 256:
        del history[next(iter(history))]
    history[signature] = sent_at


def _reaction_to_state_input(
    coordinator: ESPCatCoordinator, normalized: Mapping[str, Any]
) -> dict[str, Any]:
    caps = coordinator.capabilities
    action = select_action(str(normalized["action"]), str(normalized["emotion"]), caps)
    state_input: dict[str, Any] = {
        "version": 2,
        "emotion": normalized["emotion"],
        "action": action,
        "intensity": normalized["intensity"],
        "duration_ms": normalized["duration_ms"],
        "look": dict(normalized["look"]),
        "priority": normalized["priority"],
        "cooldown_ms": normalized["cooldown_ms"],
    }
    if normalized.get("text"):
        state_input["bubble"] = {"type": "thought", "text": normalized["text"]}
    return state_input


async def _dispatch_state_v2(
    coordinator: ESPCatCoordinator,
    normalized: Mapping[str, Any],
    *,
    social: bool,
    preview: bool = False,
    epoch: int | None = None,
) -> dict[str, Any]:
    caps = coordinator.capabilities
    reaction = state_to_reaction(normalized, caps)
    payload = encode_normalized_state(normalized, caps)
    path = "/v2/state"
    if coordinator.meeting_active():
        return _suppressed_result(
            coordinator,
            "meeting",
            reaction=reaction,
            state=normalized,
            path=path,
            protocol="v2-state",
            preview=preview,
            payload=payload,
        )
    if preview:
        return {
            "dispatched": False,
            "reason": "preview",
            "outcome": "preview",
            "preview": True,
            "status": 200,
            "protocol": "v2-state",
            "received": False,
            "accepted": None,
            "played": None,
            "reaction": reaction,
            "state": normalized,
            "path": path,
            "payload": payload,
        }
    async with coordinator._lock:
        if epoch is not None and (epoch != coordinator.story_epoch or coordinator._stopped):
            return _suppressed_result(
                coordinator,
                "interrupted",
                reaction=reaction,
                state=normalized,
                path=path,
                protocol="v2-state",
            )
        now = time.monotonic()
        if coordinator._active_until is not None and now >= coordinator._active_until:
            coordinator._clear_active_reaction()
        priority = int(normalized.get("priority", 100))
        if coordinator._active_priority is not None and priority < coordinator._active_priority:
            return _suppressed_result(
                coordinator,
                "priority",
                reaction=reaction,
                state=normalized,
                path=path,
                protocol="v2-state",
                payload=payload,
            )
        signature = payload.rsplit("|", 2)[0]
        cooldown_ms = int(normalized.get("cooldown_ms", 0))
        last = coordinator._reaction_cooldowns.get(signature)
        if cooldown_ms > 0 and last is not None and (now - last) * 1000 < cooldown_ms:
            return _suppressed_result(
                coordinator,
                "cooldown",
                reaction=reaction,
                state=normalized,
                path=path,
                protocol="v2-state",
                payload=payload,
            )
        try:
            status, body = await _send_v2_state_payload(coordinator, payload)
        except MeetingActiveError:
            return _suppressed_result(
                coordinator,
                "meeting",
                reaction=reaction,
                state=normalized,
                path=path,
                protocol="v2-state",
                payload=payload,
            )
        try:
            ack = parse_v2_ack(status, body)
        except AckParseError as err:
            raise PanelResponseError(str(err)) from err
        outcome = str(ack["outcome"])
        result: dict[str, Any] = {
            "dispatched": outcome in ("played", "accepted"),
            "reason": ack["reason"],
            "outcome": outcome,
            "status": status,
            "protocol": "v2-state",
            "received": ack["received"],
            "accepted": ack["accepted"],
            "played": ack["played"],
            "firmware_reason": ack["reason"],
            "firmware_animation": ack["animation"],
            "firmware_version": ack["version"],
            "reaction": reaction,
            "state": normalized,
            "path": path,
            "payload": payload,
        }
        if outcome in ("played", "accepted"):
            sent_at = time.monotonic()
            _record_signature_cooldown(coordinator, signature, sent_at)
            duration_ms = runtime_duration_ms(normalized, caps)
            _record_active_window(coordinator, priority, duration_ms, sent_at)
            await _observe_interaction(
                coordinator,
                str(normalized.get("action", "idle")),
                str(normalized.get("emotion", "neutral")),
                social=social,
            )
        if outcome == "no_reaction":
            result["no_reaction"] = True
        return result


async def _dispatch_reaction_v1(
    coordinator: ESPCatCoordinator,
    normalized: dict[str, Any],
    *,
    social: bool,
    preview: bool = False,
) -> dict[str, Any]:
    path = build_reaction_path(normalized)
    if coordinator.meeting_active():
        return _suppressed_result(
            coordinator,
            "meeting",
            reaction=normalized,
            state=None,
            path=path,
            protocol="v1",
            preview=preview,
        )
    if preview:
        return {
            "dispatched": False,
            "reason": "preview",
            "outcome": "preview",
            "preview": True,
            "status": 200,
            "protocol": "v1",
            "received": False,
            "accepted": None,
            "played": None,
            "reaction": normalized,
            "path": path,
        }
    async with coordinator._lock:
        now = time.monotonic()
        if coordinator._active_until is not None and now >= coordinator._active_until:
            coordinator._clear_active_reaction()
        priority = int(normalized["priority"])
        if coordinator._active_priority is not None and priority < coordinator._active_priority:
            return _suppressed_result(
                coordinator,
                "priority",
                reaction=normalized,
                state=None,
                path=path,
                protocol="v1",
            )
        signature = reaction_signature(normalized)
        cooldown_ms = int(normalized["cooldown_ms"])
        last = coordinator._reaction_cooldowns.get(signature)
        if cooldown_ms > 0 and last is not None and (now - last) * 1000 < cooldown_ms:
            return _suppressed_result(
                coordinator,
                "cooldown",
                reaction=normalized,
                state=None,
                path=path,
                protocol="v1",
            )
        try:
            await coordinator._send_path(path)
        except MeetingActiveError:
            return _suppressed_result(
                coordinator,
                "meeting",
                reaction=normalized,
                state=None,
                path=path,
                protocol="v1",
            )
        sent_at = time.monotonic()
        _record_signature_cooldown(coordinator, signature, sent_at)
        duration_ms = int(normalized["duration_ms"])
        if duration_ms <= 0:
            animation = select_animation(
                str(normalized["action"]), str(normalized["emotion"]), coordinator.capabilities
            )
            duration_ms = animation_default_duration(coordinator.capabilities, animation)
        _record_active_window(coordinator, priority, duration_ms, sent_at)
        await _observe_interaction(
            coordinator, str(normalized["action"]), str(normalized["emotion"]), social=social
        )
        return {
            "dispatched": True,
            "reason": "dispatched",
            "outcome": "received",
            "status": 204,
            "protocol": "v1",
            "received": True,
            "accepted": None,
            "played": None,
            "reaction": normalized,
            "path": path,
        }


async def async_dispatch_state(
    coordinator: ESPCatCoordinator,
    state_input: Mapping[str, Any],
    *,
    preview: bool = False,
    social: bool = False,
) -> dict[str, Any]:
    try:
        if "sequence" in state_input:
            if len(state_input) != 1:
                raise AnimationValidationError({"sequence": "mixed_fields"})
            if not caps_supports_state_wire(
                coordinator.capabilities, coordinator.capabilities_negotiated
            ):
                raise AnimationValidationError({"sequence": "requires_state_wire"})
            steps = normalize_sequence(state_input["sequence"], coordinator.capabilities)
            return await _dispatch_sequence(coordinator, steps, preview=preview, social=social)
        normalized = normalize_runtime_state(state_input, coordinator.capabilities)
    except AnimationValidationError as err:
        raise ReactionValidationError(err.errors) from err
    if coordinator.meeting_active():
        protocol = (
            "v2-state"
            if caps_supports_state_wire(
                coordinator.capabilities, coordinator.capabilities_negotiated
            )
            else "v1"
        )
        return _suppressed_result(
            coordinator,
            "meeting",
            reaction=None
            if normalized.get("no_reaction")
            else state_to_reaction(normalized, coordinator.capabilities),
            state=normalized,
            path="/v2/state" if protocol == "v2-state" else None,
            protocol=protocol,
            preview=preview,
        )
    if normalized.get("no_reaction"):
        protocol = (
            "v2-state"
            if caps_supports_state_wire(
                coordinator.capabilities, coordinator.capabilities_negotiated
            )
            else "v1"
        )
        return {
            "dispatched": False,
            "reason": "no_reaction",
            "outcome": "no_reaction",
            "preview": preview,
            "no_reaction": True,
            "status": 200,
            "protocol": protocol,
            "received": False,
            "accepted": False,
            "played": False,
            "reaction": None,
            "state": normalized,
            "path": None,
        }
    if caps_supports_state_wire(coordinator.capabilities, coordinator.capabilities_negotiated):
        return await _dispatch_state_v2(coordinator, normalized, preview=preview, social=social)
    reaction = state_to_reaction(normalized, coordinator.capabilities)
    return await _dispatch_reaction_v1(coordinator, reaction, preview=preview, social=social)


async def async_dispatch_reaction(
    coordinator: ESPCatCoordinator,
    reaction: Mapping[str, Any] | None = None,
    *,
    flat: Mapping[str, Any] | None = None,
    preview: bool = False,
    social: bool = False,
) -> dict[str, Any]:
    normalized = normalize_reaction(merge_reaction(reaction, flat))
    if caps_supports_state_wire(coordinator.capabilities, coordinator.capabilities_negotiated):
        state_input = _reaction_to_state_input(coordinator, normalized)
        try:
            state = normalize_runtime_state(state_input, coordinator.capabilities)
        except AnimationValidationError as err:
            raise ReactionValidationError(err.errors) from err
        return await _dispatch_state_v2(coordinator, state, preview=preview, social=social)
    return await _dispatch_reaction_v1(coordinator, normalized, preview=preview, social=social)


async def _dispatch_sequence(
    coordinator: ESPCatCoordinator,
    steps: list[dict[str, Any]],
    *,
    preview: bool,
    social: bool,
) -> dict[str, Any]:
    epoch = coordinator.story_epoch
    result: dict[str, Any] = {}
    results = []
    for index, step in enumerate(steps):
        result = await _dispatch_state_v2(
            coordinator, step, preview=preview, social=social, epoch=epoch
        )
        results.append(
            {k: result[k] for k in ("reason", "played", "accepted", "status", "outcome")}
        )
        if preview and result["reason"] == "preview":
            continue
        if not result["played"]:
            break
        epoch += 1
        if index + 1 < len(steps):
            await sleep(runtime_duration_ms(step, coordinator.capabilities) / 1000)
    return {
        **result,
        "state": {"sequence": steps},
        "steps": results,
        "reaction": None,
        "payload": None,
    }
