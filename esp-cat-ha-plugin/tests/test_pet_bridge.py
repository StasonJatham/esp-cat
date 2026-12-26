from __future__ import annotations

from unittest.mock import patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.util import dt as dt_util

from custom_components.esp_cat.api import PanelClient
from custom_components.esp_cat.protocol import PanelTimers, build_panel_url

from .integration_support import (
    _add_entry,
    _FakeRequestResponse,
    _FakeRequestSession,
    _flat_options,
    _setup_with_caps,
    _widget_caps_payload,
)


@pytest.mark.real_panel_api
async def test_counters_ignore_duplicates_missing_and_reboots() -> None:
    client = PanelClient(_FakeRequestSession(204, ""), "panel", 8080, "test")
    for raw, expected in [
        ("000000010000000100000001", None),
        ("broken", None),
        ("000000030000000100000002", (2, 0, 1)),
        ("000000030000000100000002", None),
        ("0" * 24, None),
        ("000000000000000100000000", (0, 1, 0)),
    ]:
        with patch.object(_FakeRequestResponse, "headers", {"X-Paul-Events": raw}, create=True):
            await client.async_push("/21/off")
        assert client.take_pet_events() == expected
        assert client.take_pet_events() is None


def test_bounded_wire_extension_preserves_legacy() -> None:
    now = dt_util.now()
    cfg = _flat_options(bonus_seconds=90)
    legacy = build_panel_url(cfg, {}, now, PanelTimers())
    assert legacy.endswith("/b90")
    assert (
        build_panel_url(cfg, {}, now, PanelTimers(), needs=(0, 100, 53, 47, 67))
        == legacy + "~0f87a"
    )


@pytest.mark.parametrize("negotiated", [True, False])
async def test_needs_are_opt_in_and_taps_feed_the_next_update(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, negotiated: bool
) -> None:
    entry = await _add_entry(hass)
    caps = _widget_caps_payload()
    if negotiated:
        caps["features"].append("pet_needs_v1")
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    await coordinator.async_push()
    assert ("/b60~" in push.call_args.args[0]) is negotiated
    if negotiated:
        coordinator.client._read_pet_events("0" * 24)
        coordinator.client._read_pet_events("000000010000000100000001")
        initial = coordinator.personality.metrics.copy()
        await coordinator.async_push()
        assert coordinator.personality.metrics["hunger"] < initial["hunger"]
        assert coordinator.personality.metrics["energy"] > initial["energy"]
        assert coordinator.personality.metrics["social_engagement"] > initial["social_engagement"]
        await coordinator.async_push()
        assert coordinator.personality.recent_actions.count("purr") == 1


@pytest.mark.parametrize("value", ["present", "on", "unclear", "empty", "unknown", "unavailable"])
def test_office_presence_requires_confirmed_sensor_and_capability(value: str) -> None:
    from custom_components.esp_cat.idle_history import watched

    cfg = _flat_options(office_presence_entity="sensor.office")
    assert watched(cfg, "office_presence_entity")
    now = dt_util.now()
    snapshot = {"sensor.office": value}
    legacy = build_panel_url(cfg, snapshot, now, PanelTimers())
    current = build_panel_url(cfg, snapshot, now, PanelTimers(), office_presence=True)
    assert current == (legacy.replace("//", "/i/") if value in ("present", "on") else legacy)


@pytest.mark.real_panel_api
async def test_multiple_heartbeats_pending_before_observation() -> None:
    client = PanelClient(_FakeRequestSession(204, ""), "panel", 8080, "test")
    for raw in ("0" * 24, "000000010000000100000000", "000000030000000100000001"):
        with patch.object(_FakeRequestResponse, "headers", {"X-Paul-Events": raw}, create=True):
            await client.async_push("/21/off")
    assert client.take_pet_events() == (3, 1, 1)
    assert client.take_pet_events() is None


@pytest.mark.parametrize(
    "value",
    ["cleaning", "paused", "returning", "docked", "idle", "error", "unknown", "unavailable"],
)
def test_vacuum_requires_active_cleaning_and_capability(value: str) -> None:
    from custom_components.esp_cat.idle_history import watched

    cfg = _flat_options(vacuum_entity="vacuum.robot")
    assert watched(cfg, "vacuum_entity")
    now = dt_util.now()
    snapshot = {"vacuum.robot": value}
    legacy = build_panel_url(cfg, snapshot, now, PanelTimers())
    current = build_panel_url(cfg, snapshot, now, PanelTimers(), vacuum=True)
    assert current == (legacy.replace("//", "/v/") if value == "cleaning" else legacy)


@pytest.mark.real_panel_api
async def test_page_counts_are_scoped_to_navigation_and_do_not_replay() -> None:
    client = PanelClient(_FakeRequestSession(204, ""), "panel", 8080, "test")
    for raw, expected in [
        ("00000001000000010000000200000003", (0, 0)),
        ("00000001000000030000000300000003", (2, -1)),
        ("00000001000000030000000300000003", (0, 0)),
        ("0" * 32, (0, 0)),
        ("00000001000000000000000000000001", (-1, 1)),
        ("f" * 32, (0, 0)),
        ("broken", (0, 0)),
        ("00000011000000000000000000000005", (0, 0)),
        (None, (0, 0)),
        ("00000021000000000000000000000006", (0, 0)),
    ]:
        headers = {"X-Paul-Events": "0" * 24}
        if raw is not None:
            headers["X-Paul-Pages"] = raw
        with patch.object(_FakeRequestResponse, "headers", headers, create=True):
            await client.async_push("/21/off")
        assert client.take_page_events() == expected
        assert client.take_page_events() == (0, 0)
