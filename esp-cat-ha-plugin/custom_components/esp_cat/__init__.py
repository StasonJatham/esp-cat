from __future__ import annotations

import time
from collections.abc import Mapping
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, ServiceCall, SupportsResponse
from homeassistant.exceptions import (
    ConfigEntryNotReady,
    HomeAssistantError,
    ServiceValidationError,
    Unauthorized,
    UnknownUser,
)
from homeassistant.helpers import config_validation as cv
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.util import dt as dt_util

from . import replay
from .ai import AiClient
from .ai_context import (
    _collect_context_entities,
    _director_environment,
    _director_protocol,
    _effective_ai_settings,
)
from .ai_protocol import (
    AiConfigError,
    AiJsonError,
    AiRequestError,
    AiResponseError,
    build_context,
    redact_context,
)
from .api import PanelClient, PanelError
from .bulletin import widget_segment
from .capabilities import caps_supports_state_wire
from .const import (
    ATTR_ACTION,
    ATTR_ANIMATION,
    ATTR_API_KEY,
    ATTR_BASE_URL,
    ATTR_BUILD,
    ATTR_CONTEXT,
    ATTR_COOLDOWN_MS,
    ATTR_DURATION_MS,
    ATTR_EMOTION,
    ATTR_ENTITIES,
    ATTR_ENTRY_ID,
    ATTR_FALLBACK,
    ATTR_FUR,
    ATTR_GLASSES,
    ATTR_HAT,
    ATTR_INPUT,
    ATTR_INTENSITY,
    ATTR_MODEL,
    ATTR_MOUTH_ITEM,
    ATTR_PREVIEW,
    ATTR_PRIORITY,
    ATTR_REACTION,
    ATTR_RESET,
    ATTR_TAIL,
    CONF_AI_API_KEY,
    CONF_API_KEY,
    CONFIG_ENTRY_VERSION,
    DOMAIN,
    PLATFORMS,
    SERVICE_PERSONALITY,
    SERVICE_REACT,
)
from .coordinator import ESPCatConfigEntry, ESPCatCoordinator, entry_stores
from .credentials import resolve_key
from .director import (
    MAX_CONTEXT_ENTITIES,
    RUNTIME_ONLY_KEYS,
    DirectorError,
    bound_context,
    build_response_schema,
    build_system_prompt,
    collect_binding_values,
    context_fingerprint,
    deterministic_fallback,
    state_to_reaction,
    summarize_input,
)
from .inbox import inbox_store
from .ota import attempt_store
from .panel_services import panel_error, register_panel_services, resolve_entry
from .personality import METRIC_NAMES
from .presentation_service import PresentationView, register_present
from .protocol import migrate_entry, normalize_config
from .reaction import LOOK_KEYS, ReactionValidationError
from .story import requested_steps
from .validation import vol
from .visitor import VisitorView

REACTION_FLAT_FIELDS: tuple[str, ...] = (
    ATTR_EMOTION,
    ATTR_ACTION,
    ATTR_ANIMATION,
    ATTR_INTENSITY,
    ATTR_PRIORITY,
    ATTR_DURATION_MS,
    ATTR_COOLDOWN_MS,
    "text",
    *LOOK_KEYS,
)


async def async_setup(hass: HomeAssistant, _config: dict[str, Any]) -> bool:
    if "http" in hass.config.components:
        hass.http.register_view(VisitorView(hass))
        hass.http.register_view(PresentationView(hass))
    _async_register_services(hass)
    return True


async def async_migrate_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
    if entry.version > CONFIG_ENTRY_VERSION:
        return False
    if entry.version < CONFIG_ENTRY_VERSION:
        data, options = migrate_entry(entry.version, dict(entry.data), dict(entry.options))
        hass.config_entries.async_update_entry(
            entry, data=data, options=options, version=CONFIG_ENTRY_VERSION
        )
    return True


def _async_register_services(hass: HomeAssistant) -> None:
    register_panel_services(hass)
    register_present(hass)
    if not hass.services.has_service(DOMAIN, SERVICE_REACT):
        optional_token = vol.Any(cv.string, None)
        react_schema = vol.Schema(
            {
                vol.Optional(ATTR_ENTRY_ID): cv.string,
                vol.Optional(ATTR_INPUT): vol.Any(dict, list, str),
                vol.Optional(ATTR_CONTEXT): vol.Any(dict, list, str),
                vol.Optional(ATTR_ENTITIES): vol.All(cv.ensure_list, [cv.entity_id]),
                vol.Optional(ATTR_BASE_URL): str,
                vol.Optional(ATTR_MODEL): str,
                vol.Optional(ATTR_API_KEY): str,
                vol.Optional(ATTR_FALLBACK): vol.Boolean(),
                vol.Optional(ATTR_REACTION): vol.Any(dict, None),
                vol.Optional(ATTR_EMOTION): optional_token,
                vol.Optional(ATTR_ACTION): optional_token,
                vol.Optional(ATTR_ANIMATION): optional_token,
                vol.Optional(ATTR_INTENSITY): vol.Any(int, float, str, None),
                vol.Optional(ATTR_PRIORITY): vol.Any(int, float, str, None),
                vol.Optional(ATTR_DURATION_MS): vol.Any(int, float, str, None),
                vol.Optional(ATTR_COOLDOWN_MS): vol.Any(int, float, str, None),
                vol.Optional("widget"): str,
                vol.Optional("text"): optional_token,
                vol.Optional(ATTR_HAT): optional_token,
                vol.Optional(ATTR_GLASSES): optional_token,
                vol.Optional(ATTR_MOUTH_ITEM): optional_token,
                vol.Optional(ATTR_FUR): optional_token,
                vol.Optional(ATTR_BUILD): optional_token,
                vol.Optional(ATTR_TAIL): optional_token,
                vol.Optional(ATTR_PREVIEW, default=False): vol.Boolean(),
            }
        )

        async def show_widget(
            call: ServiceCall, text: str, duration: int, preview: bool
        ) -> dict[str, Any]:
            coordinator = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID)).runtime_data
            if coordinator.config.get("room_theme") not in (
                "berlin",
                "mountains",
            ) or "text_widget_v1" not in coordinator.capabilities.get("features", ()):
                raise ServiceValidationError(
                    "Text widgets require City or Mountains with text_widget_v1"
                )
            try:
                segment = widget_segment(
                    text, "bubble_hex_v1" in coordinator.capabilities.get("features", ())
                )
            except ValueError as err:
                raise ServiceValidationError(str(err)) from err
            if not preview and coordinator.meeting_active():
                return {"dispatched": False, "reason": "meeting"}
            if not preview:
                timers = coordinator.timers
                deadline = dt_util.now().timestamp() + duration / 1000
                timers.bulletin = segment
                timers.bulletin_until = deadline
                try:
                    await coordinator.async_push(raise_errors=True)
                except Exception:
                    if timers.bulletin_until == deadline:
                        timers.bulletin_until = 0
                        timers.bulletin = ""
                    raise
                if timers.bulletin_until != deadline:
                    return {"dispatched": False, "reason": "superseded"}
            return {
                "widget": text,
                "duration_ms": duration,
                "preview": preview,
                "dispatched": not preview,
            }

        async def _handle_react(call: ServiceCall) -> dict[str, Any]:
            data = call.data
            if "widget" in data:
                duration = data.get(ATTR_DURATION_MS, 15000)
                if (
                    set(data) - {"widget", ATTR_ENTRY_ID, ATTR_DURATION_MS, ATTR_PREVIEW}
                    or type(duration) is not int
                    or not 1000 <= duration <= 600000
                ):
                    raise ServiceValidationError(
                        "Use widget alone, optionally with duration_ms (1000-600000)"
                    )
                return await show_widget(call, data["widget"], duration, data[ATTR_PREVIEW])
            ai = any(key in data for key in (ATTR_INPUT, ATTR_CONTEXT, ATTR_ENTITIES))
            manual = any(key in data for key in (ATTR_REACTION, *REACTION_FLAT_FIELDS))
            overrides = any(
                key in data for key in (ATTR_BASE_URL, ATTR_MODEL, ATTR_API_KEY, ATTR_FALLBACK)
            )
            if (ai and manual) or (overrides and not ai):
                raise ServiceValidationError(
                    translation_domain=DOMAIN, translation_key="reaction_mode"
                )
            if ai:
                if call.context.user_id:
                    user = await hass.auth.async_get_user(call.context.user_id)
                    if user is None:
                        raise UnknownUser(context=call.context)
                    if not user.is_admin:
                        raise Unauthorized(context=call.context)
                return await _direct_animation(call)
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            reaction = call.data.get(ATTR_REACTION)
            flat = {field: call.data[field] for field in REACTION_FLAT_FIELDS if field in call.data}
            preview = bool(call.data.get(ATTR_PREVIEW, False))
            try:
                if isinstance(reaction, dict) and RUNTIME_ONLY_KEYS.intersection(reaction):
                    if flat:
                        raise ReactionValidationError({"reaction": "mixed_runtime_fields"})
                    result = await coordinator.async_dispatch_state(
                        reaction, preview=preview, social=bool(call.context.user_id)
                    )
                else:
                    result = await coordinator.async_dispatch_reaction(
                        reaction, flat=flat, preview=preview, social=bool(call.context.user_id)
                    )
                action = reaction.get("action") if isinstance(reaction, dict) else None
                await coordinator.async_learn_manual(
                    call.context, result, flat.get("action", action)
                )
            except ReactionValidationError as err:
                raise ServiceValidationError(
                    translation_domain=DOMAIN,
                    translation_key="invalid_reaction",
                    translation_placeholders={"error": str(err)},
                ) from err
            except PanelError as err:
                raise panel_error(err, coordinator.host_port) from err
            status = result.get("status")
            if not isinstance(status, int):
                status = 204 if result.get("dispatched") else 200
            return {
                "status": status,
                "host": coordinator.host_port,
                **result,
            }

        def _ai_info(settings: Mapping[str, object] | None) -> dict[str, Any]:
            if settings is None:
                return {"configured": False}
            return {
                "base_url": str(settings["base_url"]),
                "model": str(settings["model"]),
            }

        def _raise_ai_failure(err: Exception, settings: Mapping[str, object] | None) -> None:
            if isinstance(err, (DirectorError, ReactionValidationError)):
                key = "ai_invalid_reaction"
                placeholders = {"error": str(err)}
            elif isinstance(err, AiJsonError):
                key = "ai_invalid_json"
                placeholders = {"error": str(err)}
            elif isinstance(err, AiResponseError):
                key = "ai_bad_response"
                placeholders = {"error": str(err)}
            elif isinstance(err, AiRequestError):
                key = "ai_request_failed"
                placeholders = {
                    "base_url": str(settings["base_url"]) if settings else "",
                    "error": str(err),
                }
            elif isinstance(err, AiConfigError):
                raise ServiceValidationError(
                    translation_domain=DOMAIN,
                    translation_key="ai_invalid_base_url",
                ) from err
            else:
                raise err
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key=key,
                translation_placeholders=placeholders,
            ) from err

        async def _direct_animation(call: ServiceCall) -> dict[str, Any]:
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            preview = bool(call.data.get(ATTR_PREVIEW, False))
            try:
                steps = requested_steps(call.data.get(ATTR_INPUT))
            except ValueError as err:
                raise ServiceValidationError(
                    translation_domain=DOMAIN, translation_key="invalid_step_count"
                ) from err
            allow_fallback = steps is None and bool(call.data.get(ATTR_FALLBACK, True))
            now = dt_util.now()
            facts = coordinator.personality_facts(now)
            await coordinator.async_evolve_personality(now, facts)
            settings = _effective_ai_settings(coordinator.config, call.data)
            if settings is None and not allow_fallback:
                raise ServiceValidationError(
                    translation_domain=DOMAIN,
                    translation_key="ai_not_configured",
                )
            protocol = _director_protocol(coordinator)

            async def meeting_result() -> dict[str, Any]:
                result: dict[str, Any] = {
                    "dispatched": False,
                    "reason": "meeting",
                    "outcome": "suppressed",
                    "status": 200,
                    "protocol": protocol,
                    "received": False,
                    "accepted": None,
                    "played": None,
                    "reaction": None,
                    "state": None,
                    "path": None,
                }
                if preview:
                    result["preview"] = True
                await coordinator.async_record_director(
                    {
                        "input_summary": {"meeting_active": True},
                        "validation_outcome": "meeting_preempted",
                        "source": "meeting",
                        "fallback": False,
                        "preview": preview,
                        "model": settings["model"] if settings else None,
                        "base_url": settings["base_url"] if settings else None,
                        "dispatch_result": {
                            "dispatched": False,
                            "status": 200,
                            "reason": "meeting",
                            "outcome": "suppressed",
                        },
                    }
                )
                return {
                    "host": coordinator.host_port,
                    **result,
                    "ai": _ai_info(settings),
                    "director": {
                        "validation_outcome": "meeting_preempted",
                        "preview": preview,
                        "capabilities_negotiated": coordinator.capabilities_negotiated,
                    },
                }

            if coordinator.meeting_active():
                return await meeting_result()
            requested = call.data.get(ATTR_ENTITIES)
            entities = _collect_context_entities(
                hass,
                coordinator.config,
                requested if isinstance(requested, list) else None,
            )
            context = build_context(
                now.isoformat(),
                entities,
                call.data.get(ATTR_CONTEXT),
            )
            if isinstance(requested, list) and requested:
                context["focus_entities"] = list(dict.fromkeys(requested))[:MAX_CONTEXT_ENTITIES]
            if isinstance(requested, list) and len(requested) == 1:
                attrs = context["entities"].get(requested[0], {}).get("attributes", {})
                if "symbol" in attrs and "change_pct" in attrs:
                    context["stock_entity"] = requested[0]
                    allow_fallback = False
            raw_input = call.data.get(ATTR_INPUT)
            if raw_input is not None and raw_input != "":
                context["input"] = redact_context(raw_input)
            context["environment"] = _director_environment(facts)
            try:
                context = bound_context(context)
            except ValueError as err:
                raise ServiceValidationError(
                    translation_domain=DOMAIN, translation_key="ai_context_too_large"
                ) from err
            binding_values = collect_binding_values(context["entities"])
            caps = coordinator.capabilities
            if coordinator.config.get("room_theme") not in ("berlin", "mountains"):
                caps = {
                    **caps,
                    "features": tuple(f for f in caps.get("features", ()) if f != "text_widget_v1"),
                }
            widget_enabled = "text_widget_v1" in caps.get("features", ())
            provider_key = (
                f"{settings['base_url']}|{settings['model']}|{settings['thinking']}|"
                f"caps:{','.join(caps.get('animations', ()))}"
                if settings is not None
                else f"fallback|caps:{','.join(caps.get('animations', ()))}"
            )
            state_wire = caps_supports_state_wire(caps, coordinator.capabilities_negotiated)
            if steps and not state_wire:
                raise ServiceValidationError(
                    translation_domain=DOMAIN, translation_key="invalid_step_count"
                )
            rich_text = "bubble_hex_v1" in caps.get("features", ())
            fingerprint = context_fingerprint(
                context, f"{provider_key}|wire:{state_wire}|widget:{widget_enabled}|utf:{rich_text}"
            )
            cache_enabled = not preview and ATTR_API_KEY not in call.data
            cache_status: str = "miss"
            cached_decision: dict[str, Any] | None = None
            if cache_enabled and allow_fallback:
                cache_status, cached_decision = coordinator.director_cache.check(
                    fingerprint, time.monotonic()
                )
            decision: dict[str, Any] | None = None
            ai_error_code: str | None = None
            latency_ms: float | None = None
            repairs = 0
            tokens: dict[str, int] = {}
            validation_outcome = "not_called"
            cached = False
            if cache_status == "cooldown":
                decision = cached_decision
                cached = True
                validation_outcome = "cooldown"
            elif cache_status == "hit" and cached_decision is not None:
                decision = cached_decision
                cached = True
                validation_outcome = "cached"
            else:
                generated_decision: dict[str, Any] | None = None
                if settings is not None:
                    system_prompt = build_system_prompt(
                        caps,
                        coordinator.personality,
                        str(settings.get("system_prompt") or ""),
                        state_wire=state_wire,
                        steps=steps,
                    )
                    if "stock_entity" in context:
                        system_prompt += (
                            " Stock event: express the user's mood through action and emotion. "
                            "HA displays the selected sensor price and change. Omit bubble."
                        )
                    response_schema = build_response_schema(
                        caps, state_wire=state_wire, steps=steps
                    )
                    client = AiClient(
                        async_get_clientsession(hass),
                        base_url=str(settings["base_url"]),
                        model=str(settings["model"]),
                        api_key=str(settings["api_key"]),
                        timeout_seconds=int(settings["timeout_seconds"]),
                        system_prompt=system_prompt,
                        temperature=float(settings["temperature"]),
                        max_tokens=int(settings["max_tokens"]),
                        thinking=str(settings["thinking"]),
                        json_schema_supported=bool(settings["json_schema"]),
                        response_schema=response_schema,
                    )
                    start = time.monotonic()
                    try:
                        generated_decision = await client.async_generate_decision(
                            context,
                            caps,
                            binding_values,
                            coordinator.meeting_active,
                            state_wire=state_wire,
                        )
                        if generated_decision is None:
                            return await meeting_result()
                        latency_ms = round((time.monotonic() - start) * 1000, 2)
                        tokens = dict(client.last_usage)
                        repairs = len(client.validation_failures)
                        validation_outcome = "validated"
                    except (
                        AiConfigError,
                        AiRequestError,
                        AiResponseError,
                        DirectorError,
                        ReactionValidationError,
                    ) as err:
                        latency_ms = round((time.monotonic() - start) * 1000, 2)
                        tokens = dict(client.last_usage)
                        ai_error_code = (
                            err.code if isinstance(err, DirectorError) else type(err).__name__
                        )
                        validation_outcome = (
                            f"fallback:{ai_error_code}"
                            if allow_fallback
                            else f"error:{ai_error_code}"
                        )
                        if client.validation_failures or not allow_fallback:
                            await coordinator.async_record_director(
                                {
                                    "source": "ai",
                                    "validation_outcome": f"error:{ai_error_code}",
                                    "validation_failures": client.validation_failures,
                                    "dispatch_result": {"dispatched": False},
                                    "latency_ms": latency_ms,
                                    "tokens": tokens,
                                }
                            )
                            _raise_ai_failure(err, settings)
                else:
                    ai_error_code = "ai_not_configured"
                    validation_outcome = "ai_not_configured"
                if generated_decision is None:
                    generated_decision = deterministic_fallback(
                        facts, coordinator.personality, caps, entities
                    )
                    generated_decision["fallback_reason"] = ai_error_code or "ai_not_configured"
                decision = generated_decision
                if cache_enabled:
                    coordinator.director_cache.store(fingerprint, decision, time.monotonic())
            if decision is None:
                raise HomeAssistantError("Missing director decision")
            fallback = decision.get("source") == "fallback"
            fallback_reason = decision.get("fallback_reason")
            if fallback:
                ai_error_code = fallback_reason
            if decision.get("no_reaction"):
                result = {
                    "dispatched": False,
                    "reason": "no_reaction",
                    "outcome": "no_reaction",
                    "no_reaction": True,
                    "status": 200,
                    "protocol": protocol,
                    "received": False,
                    "accepted": False,
                    "played": False,
                    "reaction": None,
                    "state": decision.get("state"),
                    "path": None,
                }
                if preview:
                    result["preview"] = True
            else:
                dry_run = preview or cache_status == "cooldown"
                try:
                    if protocol == "v2-state":
                        result = await coordinator.async_dispatch_state(
                            decision["state"], preview=dry_run, social=bool(call.context.user_id)
                        )
                    else:
                        reaction = decision.get("legacy_reaction") or state_to_reaction(
                            decision["state"], caps
                        )
                        result = await coordinator.async_dispatch_reaction(
                            reaction, preview=dry_run, social=bool(call.context.user_id)
                        )
                        if dry_run:
                            result["state"] = decision["state"]
                    if cache_status == "cooldown" and result.get("reason") == "preview":
                        result.pop("preview")
                        result.update(reason="cooldown", outcome="suppressed", cached=True)
                except PanelError as err:
                    raise panel_error(err, coordinator.host_port) from err
                except ReactionValidationError as err:
                    raise HomeAssistantError(
                        translation_domain=DOMAIN,
                        translation_key="ai_invalid_reaction",
                        translation_placeholders={"error": str(err)},
                    ) from err
            if "widget" in decision and (preview or result.get("dispatched")):
                duration = decision["state"].get("duration_ms") or 15000
                result["widget"] = await show_widget(
                    call, decision["widget"], max(1000, duration), preview
                )
            if cache_enabled and result.get("dispatched"):
                coordinator.director_cache.mark_dispatched(fingerprint, time.monotonic())
            status = result.get("status")
            if not isinstance(status, int):
                status = 204 if result.get("dispatched") else 200
            dispatch_summary = {
                "status": status,
                "dispatched": bool(result.get("dispatched")),
                "reason": result.get("reason"),
                "outcome": result.get("outcome"),
                "received": result.get("received"),
                "accepted": result.get("accepted"),
                "played": result.get("played"),
                "firmware_reason": result.get("firmware_reason"),
            }
            director_summary = {
                "validation_outcome": validation_outcome,
                "source": decision.get("source"),
                "fallback": fallback,
                "fallback_reason": fallback_reason,
                "ai_error": ai_error_code,
                "cached": cached,
                "latency_ms": latency_ms,
                "tokens": tokens,
                "repairs": repairs,
                "preview": preview,
                "capabilities_negotiated": coordinator.capabilities_negotiated,
                "wire": result.get("protocol"),
            }
            await coordinator.async_record_director(
                {
                    "input_summary": summarize_input(context),
                    "generated": {
                        "state": decision.get("state"),
                        "reaction": decision.get("legacy_reaction"),
                    },
                    "validation_outcome": validation_outcome,
                    "source": decision.get("source"),
                    "fallback": fallback,
                    "fallback_reason": fallback_reason,
                    "ai_error": ai_error_code,
                    "model": settings["model"] if settings else None,
                    "base_url": settings["base_url"] if settings else None,
                    "latency_ms": latency_ms,
                    "tokens": tokens,
                    "repairs": repairs,
                    "cached": cached,
                    "preview": preview,
                    "capabilities_negotiated": coordinator.capabilities_negotiated,
                    "dispatch_result": dispatch_summary,
                }
            )
            return {
                "status": status,
                "host": coordinator.host_port,
                **result,
                "ai": _ai_info(settings),
                "director": director_summary,
            }

        hass.services.async_register(
            DOMAIN,
            SERVICE_REACT,
            _handle_react,
            schema=react_schema,
            supports_response=SupportsResponse.OPTIONAL,
        )

    if not hass.services.has_service(DOMAIN, SERVICE_PERSONALITY):
        personality_schema = vol.Schema(
            {
                vol.Optional(ATTR_ENTRY_ID): cv.string,
                vol.Optional("energy"): vol.Any(int, float, str, None),
                vol.Optional("hunger"): vol.Any(int, float, str, None),
                vol.Optional("happiness"): vol.Any(int, float, str, None),
                vol.Optional("curiosity"): vol.Any(int, float, str, None),
                vol.Optional("fatigue"): vol.Any(int, float, str, None),
                vol.Optional("boredom"): vol.Any(int, float, str, None),
                vol.Optional("social_engagement"): vol.Any(int, float, str, None),
                vol.Optional("reset_habits", default=False): vol.Boolean(),
                vol.Optional(ATTR_RESET, default=False): vol.Boolean(),
            }
        )

        async def _handle_personality(call: ServiceCall) -> dict[str, Any]:
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            values = {name: call.data[name] for name in METRIC_NAMES if name in call.data}
            snapshot = await coordinator.async_update_personality(
                values,
                reset=bool(call.data.get(ATTR_RESET, False)),
                reset_habits=call.data["reset_habits"],
            )
            return {"host": coordinator.host_port, "personality": snapshot}

        hass.services.async_register(
            DOMAIN,
            SERVICE_PERSONALITY,
            _handle_personality,
            schema=personality_schema,
            supports_response=SupportsResponse.OPTIONAL,
        )


async def _async_update_listener(hass: HomeAssistant, entry: ESPCatConfigEntry) -> None:
    await hass.config_entries.async_reload(entry.entry_id)


async def async_setup_entry(hass: HomeAssistant, entry: ESPCatConfigEntry) -> bool:
    config = normalize_config(entry.data, entry.options)
    try:
        config[CONF_API_KEY] = await resolve_key(hass, config[CONF_API_KEY])
        config[CONF_AI_API_KEY] = await resolve_key(hass, config[CONF_AI_API_KEY], ai=True)
    except ValueError:
        raise ConfigEntryNotReady("Check ESP Cat credentials in secrets.yaml") from None
    coordinator = ESPCatCoordinator(hass, entry, config=config)
    await coordinator.async_load()
    await coordinator.inbox.load()
    await coordinator.async_first_push()
    entry.async_on_unload(
        await replay.subscribe(hass, config, coordinator.visitor.play, coordinator.visitor.covered)
    )
    entry.runtime_data = coordinator
    try:
        await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
        coordinator.async_start()
        coordinator.inbox.start()
    except BaseException:
        await _stop_runtime(coordinator)
        raise
    entry.async_on_unload(entry.add_update_listener(_async_update_listener))
    return True


async def _stop_runtime(coordinator: ESPCatCoordinator) -> None:
    try:
        await coordinator.inbox.stop()
    finally:
        await coordinator.async_stop()


async def async_unload_entry(hass: HomeAssistant, entry: ESPCatConfigEntry) -> bool:
    unload_ok = await hass.config_entries.async_unload_platforms(entry, PLATFORMS)
    if unload_ok:
        await _stop_runtime(entry.runtime_data)
    return unload_ok


async def async_remove_entry(hass: HomeAssistant, entry: ESPCatConfigEntry) -> None:
    store = inbox_store(hass, entry.entry_id)
    try:
        if (await store.async_load() or {}).get("id"):
            cfg = normalize_config(entry.data, entry.options)
            key = await resolve_key(hass, cfg[CONF_API_KEY])
            client = PanelClient(async_get_clientsession(hass), cfg["host"], cfg["port"], key)
            await client.async_notify("0")
    except PanelError, ValueError, OSError:
        pass
    finally:
        await store.async_remove()
        await attempt_store(hass, entry.entry_id).async_remove()
        for state_store in entry_stores(hass, entry.entry_id):
            await state_store.async_remove()
