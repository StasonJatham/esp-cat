from datetime import UTC, datetime

import pytest

from .protocol_support import PanelTimers, base_config, build_signals, snap


@pytest.mark.parametrize(
    ("month", "condition", "degrees", "unit", "indoor", "expected"),
    [
        (12, "sunny", 6.7, "°C", 29, "f"),
        (1, "sunny", 25, "°C", 29, ""),
        (7, "sunny", 17, "°C", 29, ""),
        (7, "sunny", 77, "°F", 22, "u"),
        (7, "sunny", 29, "°C", 28, "h"),
        (7, "sunny", None, "°C", 30, ""),
        (7, "rainy", 27, "°C", 27, "r"),
        (1, "snowy", -2, "°C", 28, "s"),
        (7, "unavailable", 30, "°C", 30, ""),
    ],
)
def test_outfits_follow_the_selected_weather(
    month: int, condition: str, degrees: float | None, unit: str, indoor: int, expected: str
) -> None:
    config = base_config(room_weather_entity="weather.room")
    snapshot = {
        "weather.room": snap(condition, {"temperature": degrees, "temperature_unit": unit}),
        "binary_sensor.rain": snap("on"),
        "sensor.temp": snap(str(indoor)),
    }
    now = datetime(2026, month, 8, 14, tzinfo=UTC)
    assert build_signals(config, snapshot, now, PanelTimers()) == expected
