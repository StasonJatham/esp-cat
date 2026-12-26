from __future__ import annotations

import pytest

from custom_components.esp_cat.config_schema import (
    clean_entities,
    entities_schema,
    flatten_sections,
)
from custom_components.esp_cat.protocol import normalize_config
from custom_components.esp_cat.protocol.config import validate_entities_settings

from .integration_support import _nested_options


@pytest.mark.parametrize("speed", [60, 180, 600])
def test_reading_speed_round_trip(speed: int) -> None:
    supplied = _nested_options()
    supplied["advanced"]["reading_speed_wpm"] = speed
    result = entities_schema(normalize_config({}))(supplied)
    saved = clean_entities(flatten_sections(result))
    assert normalize_config(saved)["reading_speed_wpm"] == speed
    assert "reading_speed_wpm" not in validate_entities_settings(saved)


def test_reading_speed_invalid_and_legacy() -> None:
    config = normalize_config({})
    assert config["reading_speed_wpm"] == 180
    for value in (True, 59, 601, 180.5, "bad"):
        errors = validate_entities_settings({**config, "reading_speed_wpm": value})
        assert errors["reading_speed_wpm"] == "invalid_reading_speed_wpm"
