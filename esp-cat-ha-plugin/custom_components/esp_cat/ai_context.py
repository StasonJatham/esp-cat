from __future__ import annotations

from collections.abc import Mapping
from typing import Any

from homeassistant.core import HomeAssistant
from homeassistant.exceptions import ServiceValidationError

from .ai_protocol import (
    AI_MAX_TOKENS_DEFAULT,
    AiConfigError,
    normalize_completions_url,
)
from .capabilities import caps_supports_state_wire
from .const import (
    ATTR_API_KEY,
    ATTR_BASE_URL,
    ATTR_MODEL,
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_JSON_SCHEMA,
    CONF_AI_MAX_TOKENS,
    CONF_AI_MODEL,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TEMPERATURE,
    CONF_AI_THINKING,
    CONF_AI_TIMEOUT_SECONDS,
    DOMAIN,
    ENTITY_FIELDS,
)
from .coordinator import ESPCatCoordinator


def _effective_ai_settings(
    config: Mapping[str, Any], call_data: Mapping[str, Any]
) -> dict[str, Any] | None:
    base_url = str(call_data.get(ATTR_BASE_URL) or "").strip()
    configured = str(config.get(CONF_AI_BASE_URL) or "").strip()
    base_url = base_url or configured
    model = str(call_data.get(ATTR_MODEL) or "").strip()
    if not model:
        model = str(config.get(CONF_AI_MODEL) or "").strip()
    if ATTR_API_KEY in call_data:
        api_key = str(call_data.get(ATTR_API_KEY) or "").strip()
    elif base_url == configured:
        api_key = str(config.get(CONF_AI_API_KEY) or "").strip()
    else:
        api_key = ""
    if not base_url or not model:
        return None
    try:
        normalize_completions_url(base_url)
    except AiConfigError as err:
        raise ServiceValidationError(
            translation_domain=DOMAIN,
            translation_key="ai_invalid_base_url",
        ) from err
    timeout_raw = config.get(CONF_AI_TIMEOUT_SECONDS, 15)
    timeout_seconds = timeout_raw if isinstance(timeout_raw, int) else 15
    temperature_raw = config.get(CONF_AI_TEMPERATURE, 0.4)
    try:
        temperature = float(temperature_raw)
    except TypeError, ValueError:
        temperature = 0.4
    max_tokens_raw = config.get(CONF_AI_MAX_TOKENS, AI_MAX_TOKENS_DEFAULT)
    max_tokens = max_tokens_raw if isinstance(max_tokens_raw, int) else AI_MAX_TOKENS_DEFAULT
    json_schema = config.get(CONF_AI_JSON_SCHEMA, True)
    return {
        "base_url": base_url,
        "model": model,
        "api_key": api_key,
        "timeout_seconds": timeout_seconds,
        "temperature": max(0.0, min(2.0, temperature)),
        "max_tokens": max(0, max_tokens),
        "thinking": str(config.get(CONF_AI_THINKING, "disabled")),
        "json_schema": json_schema if isinstance(json_schema, bool) else True,
        "system_prompt": str(config.get(CONF_AI_SYSTEM_PROMPT) or "").strip(),
    }


def _context_entity_ids(config: Mapping[str, Any], requested: list[str] | None) -> list[str]:
    ids: list[str] = []
    for field in ENTITY_FIELDS:
        if field in (
            "visitor_camera_entity",
            "visitor_entity",
            "visitor_property_entity",
            "gate_person_entity",
            "doorbell_entity",
        ):
            continue
        value = str(config.get(field) or "").strip()
        if value and value not in ids:
            ids.append(value)
    if requested:
        for entity_id in requested:
            value = str(entity_id).strip()
            if value and value not in ids:
                ids.append(value)
    return ids


def _collect_context_entities(
    hass: HomeAssistant,
    config: Mapping[str, Any],
    requested: list[str] | None,
) -> dict[str, dict[str, Any]]:
    entities: dict[str, dict[str, Any]] = {}
    for entity_id in _context_entity_ids(config, requested):
        state = hass.states.get(entity_id)
        if state is None:
            entities[entity_id] = {"state": "unknown", "attributes": {}}
            continue
        entities[entity_id] = {
            "state": state.state,
            "attributes": dict(state.attributes),
            "last_changed": state.last_changed.isoformat(),
        }
    return entities


def _director_environment(facts: Mapping[str, Any]) -> dict[str, Any]:
    keys = (
        "meeting",
        "coffee_active",
        "coffee_kind",
        "door_open",
        "parcel",
        "rain",
        "guard",
        "cold",
        "hot",
        "night",
        "stock_up",
    )
    environment: dict[str, Any] = {
        key: bool(facts.get(key)) for key in keys if key != "coffee_kind"
    }
    environment["coffee_kind"] = str(facts.get("coffee_kind") or "coffee")
    temperature = facts.get("temperature")
    if isinstance(temperature, (int, float)) and temperature > -100:
        environment["temperature"] = round(float(temperature), 1)
    return environment


def _director_protocol(coordinator: ESPCatCoordinator) -> str:
    if caps_supports_state_wire(coordinator.capabilities, coordinator.capabilities_negotiated):
        return "v2-state"
    return "v1"
