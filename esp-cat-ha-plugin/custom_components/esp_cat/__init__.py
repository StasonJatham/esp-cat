from __future__ import annotations

import time
from collections.abc import Mapping
from typing import Any, cast

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, ServiceCall, SupportsResponse
from homeassistant.exceptions import ConfigEntryNotReady, HomeAssistantError, ServiceValidationError
from homeassistant.helpers import config_validation as cv
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.service import async_register_admin_service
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
from .api import (
    PanelAuthError,
    PanelConnectionError,
    PanelDebugDisabledError,
    PanelError,
    PanelResponseError,
)
from .capabilities import caps_supports_state_wire, compile_state_payload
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
    ATTR_LEVEL,
    ATTR_MODEL,
    ATTR_MOUTH_ITEM,
    ATTR_PREVIEW,
    ATTR_PRIORITY,
    ATTR_REACTION,
    ATTR_RESET,
    ATTR_SECTION,
    ATTR_TAIL,
    CONF_AI_API_KEY,
    CONF_API_KEY,
    CONFIG_ENTRY_VERSION,
    DEBUG_SECTIONS,
    DOMAIN,
    LOG_LEVELS,
    PLATFORMS,
    SERVICE_FETCH_DEBUG,
    SERVICE_FETCH_LOGS,
    SERVICE_PERSONALITY,
    SERVICE_REACT,
    SERVICE_REACT_AI,
)
from .coordinator import ESPCatConfigEntry, ESPCatCoordinator
from .credentials import resolve_key
from .director import (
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
from .personality import METRIC_NAMES
from .protocol import migrate_entry, normalize_config
from .reaction import LOOK_KEYS, ReactionValidationError, build_reaction_path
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


def _resolve_entry(hass: HomeAssistant, entry_id: str | None) -> ESPCatConfigEntry:
    entries = hass.config_entries.async_entries(DOMAIN)
    if entry_id:
        entry = hass.config_entries.async_get_entry(entry_id)
        if entry is None or entry.domain != DOMAIN:
            raise ServiceValidationError(
                translation_domain=DOMAIN,
                translation_key="unknown_entry",
            )
        return cast(ESPCatConfigEntry, entry)
    if len(entries) == 1:
        return cast(ESPCatConfigEntry, entries[0])
    if not entries:
        raise ServiceValidationError(
            translation_domain=DOMAIN,
            translation_key="not_loaded",
        )
    raise ServiceValidationError(
        translation_domain=DOMAIN,
        translation_key="multiple_entries",
    )


def _panel_error(err: PanelError, host: str) -> HomeAssistantError:
    if isinstance(err, PanelAuthError):
        return HomeAssistantError(
            translation_domain=DOMAIN,
            translation_key="panel_auth_failed",
            translation_placeholders={"host": host},
        )
    if isinstance(err, PanelConnectionError):
        return HomeAssistantError(
            translation_domain=DOMAIN,
            translation_key="panel_unreachable",
            translation_placeholders={"host": host},
        )
    if isinstance(err, PanelResponseError):
        return HomeAssistantError(
            translation_domain=DOMAIN,
            translation_key="panel_bad_response",
            translation_placeholders={"host": host},
        )
    return HomeAssistantError(str(err))


def _async_register_services(hass: HomeAssistant) -> None:
    if not hass.services.has_service(DOMAIN, "test_video"):

        async def test_video(call: ServiceCall) -> None:
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            await entry.runtime_data.visitor.test_video(use_replay=call.data["replay"])

        async_register_admin_service(
            hass,
            DOMAIN,
            "test_video",
            test_video,
            schema=vol.Schema(
                {
                    vol.Optional(ATTR_ENTRY_ID): cv.string,
                    vol.Optional("replay", default=False): cv.boolean,
                }
            ),
        )
    if not hass.services.has_service(DOMAIN, SERVICE_FETCH_LOGS):
        fetch_schema = vol.Schema(
            {
                vol.Optional(ATTR_LEVEL, default="debug"): vol.In(LOG_LEVELS),
                vol.Optional(ATTR_ENTRY_ID): cv.string,
            }
        )

        async def _handle_fetch_logs(call: ServiceCall) -> dict[str, Any]:
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            level = str(call.data.get(ATTR_LEVEL, "debug"))
            try:
                body = await coordinator.async_fetch_logs(level)
            except PanelError as err:
                raise _panel_error(err, coordinator.host_port) from err
            return {"status": 200, "body": body}

        async_register_admin_service(
            hass,
            DOMAIN,
            SERVICE_FETCH_LOGS,
            _handle_fetch_logs,
            schema=fetch_schema,
            supports_response=SupportsResponse.OPTIONAL,
        )

    if not hass.services.has_service(DOMAIN, SERVICE_FETCH_DEBUG):
        debug_schema = vol.Schema(
            {
                vol.Optional(ATTR_SECTION, default="all"): cv.string,
                vol.Optional(ATTR_ENTRY_ID): cv.string,
            }
        )

        async def _handle_fetch_debug(call: ServiceCall) -> dict[str, Any]:
            section = str(call.data.get(ATTR_SECTION, "all")).strip().lower()
            if section not in DEBUG_SECTIONS:
                raise ServiceValidationError(
                    translation_domain=DOMAIN,
                    translation_key="invalid_debug_section",
                )
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            try:
                data = await coordinator.async_fetch_debug(section)
            except PanelDebugDisabledError as err:
                raise HomeAssistantError(
                    translation_domain=DOMAIN,
                    translation_key="debug_disabled",
                    translation_placeholders={"host": coordinator.host_port},
                ) from err
            except PanelError as err:
                raise _panel_error(err, coordinator.host_port) from err
            return {
                "status": 200,
                "host": coordinator.host_port,
                "section": section,
                "debug": redact_context(data),
                "data": redact_context(data),
            }

        async_register_admin_service(
            hass,
            DOMAIN,
            SERVICE_FETCH_DEBUG,
            _handle_fetch_debug,
            schema=debug_schema,
            supports_response=SupportsResponse.OPTIONAL,
        )

    if not hass.services.has_service(DOMAIN, SERVICE_REACT):
        optional_token = vol.Any(cv.string, None)
        react_schema = vol.Schema(
            {
                vol.Optional(ATTR_ENTRY_ID): cv.string,
                vol.Optional(ATTR_REACTION): vol.Any(dict, None),
                vol.Optional(ATTR_EMOTION): optional_token,
                vol.Optional(ATTR_ACTION): optional_token,
                vol.Optional(ATTR_ANIMATION): optional_token,
                vol.Optional(ATTR_INTENSITY): vol.Any(int, float, str, None),
                vol.Optional(ATTR_PRIORITY): vol.Any(int, float, str, None),
                vol.Optional(ATTR_DURATION_MS): vol.Any(int, float, str, None),
                vol.Optional(ATTR_COOLDOWN_MS): vol.Any(int, float, str, None),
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

        async def _handle_react(call: ServiceCall) -> dict[str, Any]:
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            reaction = call.data.get(ATTR_REACTION)
            flat = {field: call.data[field] for field in REACTION_FLAT_FIELDS if field in call.data}
            preview = bool(call.data.get(ATTR_PREVIEW, False))
            try:
                result = await coordinator.async_dispatch_reaction(
                    reaction, flat=flat, preview=preview
                )
            except ReactionValidationError as err:
                raise ServiceValidationError(
                    translation_domain=DOMAIN,
                    translation_key="invalid_reaction",
                    translation_placeholders={"error": str(err)},
                ) from err
            except PanelError as err:
                raise _panel_error(err, coordinator.host_port) from err
            status = result.get("status")
            if not isinstance(status, int):
                status = 204 if result.get("dispatched") else 200
            return {
                "status": status,
                "host": coordinator.host_port,
                **result,
            }

        hass.services.async_register(
            DOMAIN,
            SERVICE_REACT,
            _handle_react,
            schema=react_schema,
            supports_response=SupportsResponse.OPTIONAL,
        )

    if not hass.services.has_service(DOMAIN, SERVICE_REACT_AI):
        react_ai_schema = vol.Schema(
            {
                vol.Optional(ATTR_ENTRY_ID): cv.string,
                vol.Optional(ATTR_ENTITIES): vol.All(cv.ensure_list, [cv.entity_id]),
                vol.Optional(ATTR_CONTEXT): vol.Any(dict, cv.string, None),
                vol.Optional(ATTR_INPUT): vol.Any(dict, cv.string, None),
                vol.Optional(ATTR_BASE_URL): vol.Any(cv.string, None),
                vol.Optional(ATTR_MODEL): vol.Any(cv.string, None),
                vol.Optional(ATTR_API_KEY): vol.Any(cv.string, None),
                vol.Optional(ATTR_PREVIEW, default=False): vol.Boolean(),
                vol.Optional(ATTR_FALLBACK, default=True): vol.Boolean(),
            }
        )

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

        async def _handle_react_ai(call: ServiceCall) -> dict[str, Any]:
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            preview = bool(call.data.get(ATTR_PREVIEW, False))
            allow_fallback = bool(call.data.get(ATTR_FALLBACK, True))
            now = dt_util.now()
            await coordinator.async_evolve_personality(now.timestamp())
            facts = coordinator.personality_facts(now)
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
            raw_input = call.data.get(ATTR_INPUT)
            if raw_input is not None and raw_input != "":
                context["input"] = redact_context(raw_input)
            context["environment"] = _director_environment(facts)
            context = bound_context(context)
            binding_values = collect_binding_values(entities)
            caps = coordinator.capabilities
            provider_key = (
                f"{settings['base_url']}|{settings['model']}|"
                f"caps:{','.join(caps.get('animations', ()))}"
                if settings is not None
                else f"fallback|caps:{','.join(caps.get('animations', ()))}"
            )
            fingerprint = context_fingerprint(context, provider_key)
            mono_now = time.monotonic()
            cache_status: str = "miss"
            cached_decision: dict[str, Any] | None = None
            if not preview and allow_fallback:
                cache_status, cached_decision = coordinator.director_cache.check(
                    fingerprint, mono_now
                )
            decision: dict[str, Any] | None = None
            fallback = False
            fallback_reason: str | None = None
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
                    )
                    response_schema = build_response_schema(caps)
                    client = AiClient(
                        async_get_clientsession(hass),
                        base_url=str(settings["base_url"]),
                        model=str(settings["model"]),
                        api_key=str(settings["api_key"]),
                        timeout_seconds=int(settings["timeout_seconds"]),
                        system_prompt=system_prompt,
                        temperature=float(settings["temperature"]),
                        max_tokens=int(settings["max_tokens"]),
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
                            state_wire=caps_supports_state_wire(
                                caps, coordinator.capabilities_negotiated
                            ),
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
                    if not allow_fallback:
                        raise ServiceValidationError(
                            translation_domain=DOMAIN,
                            translation_key="ai_not_configured",
                        )
                    ai_error_code = "ai_not_configured"
                    validation_outcome = "ai_not_configured"
                if generated_decision is None:
                    generated_decision = deterministic_fallback(
                        facts, coordinator.personality, caps, entities
                    )
                    fallback = True
                    fallback_reason = ai_error_code or "ai_not_configured"
                decision = generated_decision
                if not preview:
                    coordinator.director_cache.store(fingerprint, decision, mono_now)
            if decision is None:
                raise HomeAssistantError("Missing director decision")
            if cache_status == "cooldown":
                state = decision.get("state")
                reaction = (
                    decision.get("legacy_reaction")
                    if decision.get("legacy_reaction") is not None
                    else state_to_reaction(state, caps)
                    if isinstance(state, Mapping) and not decision.get("no_reaction")
                    else None
                )
                result = {
                    "dispatched": False,
                    "reason": "cooldown",
                    "outcome": "suppressed",
                    "status": 200,
                    "protocol": protocol,
                    "received": False,
                    "accepted": None,
                    "played": None,
                    "reaction": reaction,
                    "state": state,
                    "cached": True,
                }
                state_wire = caps_supports_state_wire(caps, coordinator.capabilities_negotiated)
                if state_wire and isinstance(state, Mapping) and not decision.get("no_reaction"):
                    result["path"] = "/v2/state"
                    result["payload"] = compile_state_payload(state, caps)
                elif reaction is not None:
                    result["path"] = build_reaction_path(reaction)
            elif preview:
                if decision.get("no_reaction"):
                    result = {
                        "dispatched": False,
                        "reason": "no_reaction",
                        "outcome": "no_reaction",
                        "preview": True,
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
                else:
                    state = decision["state"]
                    reaction = decision.get("legacy_reaction") or state_to_reaction(state, caps)
                    result = {
                        "dispatched": False,
                        "reason": "preview",
                        "outcome": "preview",
                        "preview": True,
                        "status": 200,
                        "protocol": protocol,
                        "received": False,
                        "accepted": None,
                        "played": None,
                        "reaction": reaction,
                        "state": state,
                    }
                    if caps_supports_state_wire(caps, coordinator.capabilities_negotiated):
                        result["path"] = "/v2/state"
                        result["payload"] = compile_state_payload(state, caps)
                    else:
                        result["path"] = build_reaction_path(reaction)
            elif decision.get("no_reaction"):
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
            elif caps_supports_state_wire(caps, coordinator.capabilities_negotiated):
                result = await coordinator.async_dispatch_state(decision["state"])
            else:
                reaction = decision.get("legacy_reaction") or state_to_reaction(
                    decision["state"], caps
                )
                try:
                    result = await coordinator.async_dispatch_reaction(reaction)
                except ReactionValidationError as err:
                    raise HomeAssistantError(
                        translation_domain=DOMAIN,
                        translation_key="ai_invalid_reaction",
                        translation_placeholders={"error": str(err)},
                    ) from err
            if not preview and result.get("dispatched"):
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

        async_register_admin_service(
            hass,
            DOMAIN,
            SERVICE_REACT_AI,
            _handle_react_ai,
            schema=react_ai_schema,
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
                vol.Optional(ATTR_RESET, default=False): vol.Boolean(),
            }
        )

        async def _handle_personality(call: ServiceCall) -> dict[str, Any]:
            entry = _resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            values = {name: call.data[name] for name in METRIC_NAMES if name in call.data}
            snapshot = await coordinator.async_update_personality(
                values, reset=bool(call.data.get(ATTR_RESET, False))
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
    await coordinator.async_first_push()
    entry.async_on_unload(await replay.subscribe(hass, config, coordinator.visitor.play))
    coordinator.async_start()
    entry.runtime_data = coordinator
    await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
    entry.async_on_unload(entry.add_update_listener(_async_update_listener))
    return True


async def async_unload_entry(hass: HomeAssistant, entry: ESPCatConfigEntry) -> bool:
    unload_ok = await hass.config_entries.async_unload_platforms(entry, PLATFORMS)
    if unload_ok:
        await entry.runtime_data.async_stop()
    return unload_ok
