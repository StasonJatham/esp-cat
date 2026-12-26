from __future__ import annotations

from typing import Any, cast

from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant, ServiceCall, SupportsResponse
from homeassistant.exceptions import HomeAssistantError, ServiceValidationError
from homeassistant.helpers import config_validation as cv
from homeassistant.helpers.service import async_register_admin_service

from .ai_protocol import redact_context
from .api import (
    PanelAuthError,
    PanelConnectionError,
    PanelDebugDisabledError,
    PanelError,
    PanelResponseError,
)
from .const import (
    ATTR_ENTRY_ID,
    ATTR_LEVEL,
    ATTR_SECTION,
    DEBUG_SECTIONS,
    DOMAIN,
    LOG_LEVELS,
    SERVICE_FETCH_DEBUG,
    SERVICE_FETCH_LOGS,
)
from .coordinator import ESPCatConfigEntry
from .inbox import duration_seconds, message_text
from .validation import vol


def resolve_entry(hass: HomeAssistant, entry_id: str | None) -> ESPCatConfigEntry:
    entries = hass.config_entries.async_entries(DOMAIN)
    if entry_id:
        entry = hass.config_entries.async_get_entry(entry_id)
        if entry is None or entry.domain != DOMAIN:
            raise ServiceValidationError(
                translation_domain=DOMAIN,
                translation_key="unknown_entry",
            )
        return cast("ESPCatConfigEntry", entry)
    if len(entries) == 1:
        return cast("ESPCatConfigEntry", entries[0])
    if not entries:
        raise ServiceValidationError(
            translation_domain=DOMAIN,
            translation_key="not_loaded",
        )
    raise ServiceValidationError(
        translation_domain=DOMAIN,
        translation_key="multiple_entries",
    )


def panel_error(err: PanelError, host: str) -> HomeAssistantError:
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


def register_panel_services(hass: HomeAssistant) -> None:
    if not hass.services.has_service(DOMAIN, "notify"):

        async def notify(call: ServiceCall) -> None:
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            if entry.state is not ConfigEntryState.LOADED:
                raise ServiceValidationError(
                    translation_domain=DOMAIN, translation_key="not_loaded"
                )
            if "bubble_hex_v1" not in entry.runtime_data.capabilities.get("features", ()) and any(
                not (" " <= c <= "~" or c in "äöüÄÖÜß°€") for c in call.data["message"]
            ):
                raise ServiceValidationError("Update the panel for extended symbols")
            await entry.runtime_data.inbox.enqueue(
                call.data["message"],
                call.data["duration_seconds"],
                call.data["require_ack"],
                rich=False,
            )

        hass.services.async_register(
            DOMAIN,
            "notify",
            notify,
            schema=vol.Schema(
                {
                    vol.Optional(ATTR_ENTRY_ID): cv.string,
                    vol.Required("message"): message_text,
                    vol.Required("duration_seconds"): duration_seconds,
                    vol.Optional("require_ack", default=False): bool,
                }
            ),
        )

    if not hass.services.has_service(DOMAIN, "test_video"):

        async def test_video(call: ServiceCall) -> None:
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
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
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
            coordinator = entry.runtime_data
            level = str(call.data.get(ATTR_LEVEL, "debug"))
            try:
                body = await coordinator.async_fetch_logs(level)
            except PanelError as err:
                raise panel_error(err, coordinator.host_port) from err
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
            entry = resolve_entry(hass, call.data.get(ATTR_ENTRY_ID))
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
                raise panel_error(err, coordinator.host_port) from err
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
