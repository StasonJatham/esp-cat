from __future__ import annotations

from typing import Any

from homeassistant.components.diagnostics import async_redact_data
from homeassistant.core import HomeAssistant

from .ai_protocol import redact_context
from .api import (
    PanelAuthError,
    PanelConnectionError,
    PanelDebugDisabledError,
    PanelError,
    PanelResponseError,
)
from .const import CONF_AI_API_KEY, CONF_API_KEY
from .coordinator import ESPCatConfigEntry, ESPCatCoordinator

TO_REDACT = {CONF_API_KEY, CONF_AI_API_KEY}


async def _debug_snapshot(coordinator: ESPCatCoordinator) -> dict[str, Any]:
    try:
        data = await coordinator.async_fetch_debug("all")
    except PanelDebugDisabledError:
        return {"available": False, "error": "debug_disabled"}
    except PanelAuthError:
        return {"available": False, "error": "panel_auth_failed"}
    except PanelConnectionError:
        return {"available": False, "error": "panel_unreachable"}
    except PanelResponseError:
        return {"available": False, "error": "panel_bad_response"}
    except PanelError:
        return {"available": False, "error": "panel_error"}
    except Exception:
        return {"available": False, "error": "debug_unavailable"}
    return {
        "available": True,
        "data": redact_context(async_redact_data(data, TO_REDACT)),
    }


async def async_get_config_entry_diagnostics(
    hass: HomeAssistant, entry: ESPCatConfigEntry
) -> dict[str, Any]:
    coordinator = entry.runtime_data
    return {
        "entry": {
            "version": entry.version,
            "data": redact_context(async_redact_data(dict(entry.data), TO_REDACT)),
            "options": redact_context(async_redact_data(dict(entry.options), TO_REDACT)),
        },
        "coordinator": {
            "connected": coordinator.connected,
            "last_error": coordinator.last_error,
            "last_error_kind": coordinator.last_error_kind,
            "config": redact_context(async_redact_data(dict(coordinator.config), TO_REDACT)),
            "timers": coordinator.timers.to_dict(),
        },
        "capabilities": redact_context(coordinator.capabilities_snapshot()),
        "personality": redact_context(coordinator.personality.snapshot()),
        "activity": coordinator.client.activity.snapshot(),
        "director": redact_context(coordinator.last_director),
        "panel_debug": await _debug_snapshot(coordinator),
    }
