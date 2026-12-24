from __future__ import annotations

import pytest

from custom_components.esp_cat.ai_context import _effective_ai_settings
from custom_components.esp_cat.ai_protocol import validate_ai_settings
from custom_components.esp_cat.config_schema import ai_schema, clean_entities
from custom_components.esp_cat.protocol import normalize_config


@pytest.mark.parametrize("tokens", [0, 512, 8192, 65536])
def test_ai_budget_round_trip(tokens: int) -> None:
    raw = {"ai_base_url": "https://example.com/v1", "ai_model": "cat", "ai_max_tokens": tokens}
    submitted = ai_schema(raw)(raw)
    assert not validate_ai_settings(submitted)
    saved = clean_entities(normalize_config(submitted))
    settings = _effective_ai_settings(saved, {})
    assert settings is not None
    assert settings["max_tokens"] == tokens


@pytest.mark.parametrize("tokens", [True, -1, 0.3, "lots"])
def test_ai_budget_rejects_invalid_input(tokens: object) -> None:
    assert (
        validate_ai_settings({"ai_max_tokens": tokens})["ai_max_tokens"] == "invalid_ai_max_tokens"
    )
