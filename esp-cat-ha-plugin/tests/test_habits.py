from __future__ import annotations

from datetime import UTC, datetime, timedelta
from unittest.mock import patch

import pytest
from homeassistant.core import Context, HomeAssistant
from homeassistant.util import dt as dt_util

from custom_components.esp_cat.const import DOMAIN
from custom_components.esp_cat.coordinator import entry_stores
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics
from custom_components.esp_cat.personality import (
    DEFAULT_PREFERENCES,
    HABIT_CAP,
    PersonalityState,
)
from custom_components.esp_cat.protocol import normalize_config

from .integration_support import _ack, _add_entry, _caps_payload, _flat_options, _setup_with_caps


def test_ninety_days_without_feedback_loops() -> None:
    start = datetime(2026, 1, 5, 19, tzinfo=UTC)
    state = PersonalityState()
    state.learn("sleep", start)
    assert not state.habits
    baseline = state.idle_needs()
    for day in range(90):
        now = start + timedelta(days=day)
        state = PersonalityState.from_dict(state.to_dict())
        state.learning = True
        state.advance_habits(now)
        state.observe_interaction("jump", "happy", now.timestamp(), social=False)
        if 21 <= day < 42:
            state.learn("sleep", now, 3)
        if day < 21 or day >= 77:
            assert state.idle_needs() == baseline
            assert not state.habits
        if day == 41:
            assert state.habits == {"evening_rest": HABIT_CAP}
            assert state.idle_needs()[1] == baseline[1] + HABIT_CAP
            state.advance_habits(now + timedelta(hours=12))
            assert state.idle_needs() == baseline
        if day == 42:
            assert state.habits == {"evening_rest": HABIT_CAP - 1}
        assert state.preferences == DEFAULT_PREFERENCES
        assert "habits" not in state.prompt_summary()


def test_reject_bad_scores_and_consent() -> None:
    assert normalize_config()["learn_habits"] is False
    assert normalize_config({"learn_habits": "true"})["learn_habits"] is False
    state = PersonalityState.from_dict(
        {"habits": {"unknown": 1, "night_play": True, "evening_rest": 999, "morning_food": -1}}
    )
    assert not state.habits


async def test_manual_playback_only(hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch) -> None:
    entry = await _add_entry(hass, options=_flat_options(learn_habits=True))
    coordinator, _, post = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    state = coordinator.personality
    user = Context(user_id="user")
    for context, played in (
        (Context(), True),
        (Context(user_id="user", parent_id="parent"), True),
        (user, None),
        (user, False),
    ):
        await coordinator.async_learn_manual(context, {"played": played}, "wave")
    assert not state.habits
    post.return_value = _ack(200, True, True, "started")
    await hass.services.async_call(
        DOMAIN,
        "react",
        {"reaction": {"action": "dance", "emotion": "happy"}},
        context=user,
        blocking=True,
    )
    assert list(state.habits.values()) == [1]
    assert next(iter(state.habits)).endswith("_play")
    assert state.preferences == DEFAULT_PREFERENCES
    assert await hass.config_entries.async_unload(entry.entry_id)


async def test_touch_export_reset_and_removal(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options(learn_habits=True))
    caps = _caps_payload()
    caps["features"].append("pet_needs_v1")
    coordinator, _, _ = await _setup_with_caps(hass, entry, monkeypatch, caps)
    store = coordinator._personality_store
    coordinator.client._read_pet_events("0" * 24)
    coordinator.client._read_pet_events("000000020000000100000001")
    await coordinator.async_push()
    await coordinator.async_push()
    diagnostics = await async_get_config_entry_diagnostics(hass, entry)
    habits = diagnostics["personality"]["habits"]
    assert list(habits.values()) == [2]
    assert next(iter(habits)).endswith("_affection")
    assert (await store.async_load())["habits"] == habits
    result = await hass.services.async_call(
        DOMAIN, "personality", {"reset_habits": True}, blocking=True, return_response=True
    )
    assert result is not None
    data = result["personality"]
    assert isinstance(data, dict)
    assert not data["habits"]
    assert data["recent_actions"] == ["purr", "purr"]
    assert "habits" not in await store.async_load()
    coordinator.personality.learn("sleep", dt_util.now())
    assert await hass.config_entries.async_unload(entry.entry_id)
    assert "habits" in await store.async_load()
    await hass.config_entries.async_remove(entry.entry_id)
    assert await entry_stores(hass, entry.entry_id)[1].async_load() is None


async def test_opt_out_erases_persisted_learning(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass, options=_flat_options(learn_habits=True))
    coordinator, push, _ = await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    coordinator.personality.learn("sleep", dt_util.now())
    with patch("custom_components.esp_cat.api.PanelClient.async_push", push):
        hass.config_entries.async_update_entry(entry, options=_flat_options(learn_habits=False))
        await hass.async_block_till_done()
    assert not entry.runtime_data.personality.learning
    assert not entry.runtime_data.personality.habits
    assert "habits" not in await coordinator._personality_store.async_load()
    assert await hass.config_entries.async_unload(entry.entry_id)
