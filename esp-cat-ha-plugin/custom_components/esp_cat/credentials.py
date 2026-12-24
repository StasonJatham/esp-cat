from __future__ import annotations

import re
from pathlib import Path

from homeassistant.core import HomeAssistant
from homeassistant.util.yaml import Secrets


def _read(directory: Path, name: str) -> str:
    try:
        value = Secrets(directory).get(str(directory / "configuration.yaml"), name)
    except Exception:
        raise ValueError("ESP Cat secret unavailable") from None
    if not isinstance(value, str) or not value.strip():
        raise ValueError("Invalid ESP Cat secret")
    return value.strip()


async def resolve_key(hass: HomeAssistant, value: str, *, ai: bool = False) -> str:
    if value.startswith("!secret"):
        prefix = "esp_cat_ai_" if ai else "esp_cat_panel_"
        name = value.removeprefix("!secret ")
        if not re.fullmatch(prefix + r"[a-zA-Z0-9_]{1,96}", name):
            raise ValueError("Invalid ESP Cat secret reference")
        value = await hass.async_add_executor_job(_read, Path(hass.config.config_dir), name)
    if value and not value.isprintable():
        raise ValueError("Invalid credential")
    return value
