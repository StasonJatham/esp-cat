from __future__ import annotations

from pathlib import Path

import pytest
from homeassistant.core import Context, HomeAssistant
from homeassistant.exceptions import Unauthorized

from custom_components.esp_cat.ai_protocol import redact_context
from custom_components.esp_cat.config_schema import ai_schema, panel_schema
from custom_components.esp_cat.const import CONF_AI_API_KEY, CONF_API_KEY, DOMAIN
from custom_components.esp_cat.credentials import resolve_key
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics

from .integration_support import VALID_DATA, _add_entry, _setup_with_push


@pytest.mark.asyncio
async def test_secret_references_stay_out_of_storage_and_diagnostics(
    hass: HomeAssistant, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(hass.config, "config_dir", str(tmp_path))
    await hass.async_add_executor_job(
        (tmp_path / "secrets.yaml").write_text,
        "esp_cat_panel_test: panel-canary\nesp_cat_ai_test: ai-canary\n",
    )
    panel = "!secret esp_cat_panel_test"
    ai = "!secret esp_cat_ai_test"
    entry = await _add_entry(
        hass, data={**VALID_DATA, CONF_API_KEY: panel}, options={CONF_AI_API_KEY: ai}
    )
    coordinator, _ = await _setup_with_push(hass, entry, monkeypatch)
    assert coordinator.config[CONF_API_KEY] == "panel-canary"
    assert coordinator.config[CONF_AI_API_KEY] == "ai-canary"
    assert entry.data[CONF_API_KEY] == panel
    assert entry.options[CONF_AI_API_KEY] == ai
    diag = await async_get_config_entry_diagnostics(hass, entry)
    assert "canary" not in repr(diag)
    for ref in (ai, "!secret unrelated", "!secret esp_cat_panel_missing", "bad\nheader"):
        with pytest.raises(ValueError, match=r"ESP Cat secret|Invalid credential"):
            await resolve_key(hass, ref)
    with pytest.raises(Unauthorized):
        await hass.services.async_call(
            DOMAIN, "react", {"input": {}}, context=Context(user_id="unknown"), blocking=True
        )


def test_password_fields_never_suggest_existing_values() -> None:
    for key, schema in [(CONF_API_KEY, panel_schema), (CONF_AI_API_KEY, ai_schema)]:
        field = next(k for k in schema({key: "canary"}).schema if k == key)
        assert not field.description
    assert "canary" not in str(redact_context({"X-Panel-Key": "canary", "Cookie": "canary"}))
