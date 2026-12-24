from __future__ import annotations

import json
from datetime import timedelta
from unittest.mock import AsyncMock, patch

import pytest
from freezegun.api import FrozenDateTimeFactory
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError, ServiceValidationError

from custom_components.esp_cat.const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_MODEL,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TIMEOUT_SECONDS,
    CONF_API_KEY,
    CONF_HOST,
    CONF_PORT,
    CONF_REACTION_RULES,
    DOMAIN,
)
from custom_components.esp_cat.diagnostics import async_get_config_entry_diagnostics

from .integration_support import (
    _add_entry,
    _FakeSession,
    _flat_options,
    _last_path,
    _setup_with_push,
)


@pytest.mark.asyncio
async def test_react_ai_service_context_mock_and_overrides(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    hass.states.async_set(
        "sensor.stock0",
        "123.45",
        {
            "change_pct": 2.4,
            "traded_today": True,
            "currency": "EUR",
            "huge": "x" * 500,
            "api_key": "attr-secret",
        },
    )
    hass.states.async_set("sensor.extra", "42", {"friendly_name": "Extra", "token": "attr-token"})
    options = _flat_options(
        stock_0_entity="sensor.stock0",
        **{
            CONF_AI_BASE_URL: "http://localhost:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret-key",
            CONF_AI_TIMEOUT_SECONDS: 15,
            CONF_AI_SYSTEM_PROMPT: "",
        },
    )
    entry = await _add_entry(hass, options=options)
    _, push = await _setup_with_push(hass, entry, monkeypatch)
    fake = _FakeSession(
        content=(
            "```json\n"
            '{"emotion":"joyful","action":"Waving","intensity":0.8,'
            '"look":{"hat":"party","glasses":"none","mouth_item":"none",'
            '"fur":"orange","build":"normal","tail":"classic"}}\n'
            "```"
        )
    )
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake):
        result = await hass.services.async_call(
            DOMAIN,
            "react_ai",
            {
                "entities": ["sensor.extra"],
                "context": {"note": "hello", "api_key": "should-redact"},
            },
            blocking=True,
            return_response=True,
        )
        assert result is not None
    path = "/react/happy/wave/80/0/party/none/none/orange/normal/classic"
    assert result["status"] == 204
    assert result["host"] == "10.0.0.5:8080"
    assert result["dispatched"] is True
    assert result["reason"] == "dispatched"
    assert result["path"] == path
    assert isinstance(result["reaction"], dict)
    assert result["reaction"]["emotion"] == "happy"
    assert result["reaction"]["action"] == "wave"
    assert result["reaction"]["intensity"] == 80
    assert isinstance(result["reaction"]["look"], dict)
    assert result["reaction"]["look"]["hat"] == "party"
    assert result["reaction"]["priority"] == 100
    assert result["reaction"]["duration_ms"] == 0
    assert result["reaction"]["cooldown_ms"] == 0
    assert result["ai"] == {
        "base_url": "http://localhost:11434/v1",
        "model": "cat-model",
    }
    assert "ai-secret-key" not in json.dumps(result)
    assert push.await_count == 1
    assert _last_path(push) == path
    assert len(fake.calls) == 1
    url, kwargs = fake.calls[0]
    assert url == "http://localhost:11434/v1/chat/completions"
    headers = kwargs["headers"]
    assert headers["Authorization"] == "Bearer ai-secret-key"
    assert headers["Content-Type"] == "application/json"
    body = kwargs["json"]
    assert body["model"] == "cat-model"
    assert body["temperature"] == 0.4
    messages = body["messages"]
    assert [message["role"] for message in messages] == ["system", "user"]
    assert "fluffy orange pixel-art cat" in messages[0]["content"]
    assert "Allowed emotions:" in messages[0]["content"]
    assert "Allowed animations:" in messages[0]["content"]
    assert "celebrate" in messages[0]["content"]
    assert "max_tokens" not in body
    assert body["response_format"]["json_schema"]["schema"]["properties"]["action"]["enum"]
    user_context = json.loads(messages[1]["content"])
    assert "time" in user_context
    assert "binary_sensor.meeting" in user_context["entities"]
    assert "sensor.stock0" in user_context["entities"]
    assert "sensor.extra" in user_context["entities"]
    stock_attrs = user_context["entities"]["sensor.stock0"]["attributes"]
    assert stock_attrs["change_pct"] == 2.4
    assert stock_attrs["traded_today"] is True
    assert stock_attrs["currency"] == "EUR"
    assert len(stock_attrs["huge"]) == 200
    assert stock_attrs["api_key"] == "**REDACTED**"
    extra_attrs = user_context["entities"]["sensor.extra"]["attributes"]
    assert extra_attrs["friendly_name"] == "Extra"
    redacted_value = extra_attrs["token"]
    assert redacted_value == "**REDACTED**"
    assert user_context["context"] == {"note": "hello", "api_key": "**REDACTED**"}
    assert "ai-secret-key" not in messages[1]["content"]
    assert "sekret-key" not in messages[1]["content"]
    assert "should-redact" not in messages[1]["content"]
    assert "attr-secret" not in messages[1]["content"]
    assert "attr-token" not in messages[1]["content"]

    fake2 = _FakeSession(content='{"emotion":"happy","action":"purr"}')
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake2):
        result2 = await hass.services.async_call(
            DOMAIN,
            "react_ai",
            {
                "base_url": "https://api.example.com/v1",
                "model": "other-model",
                "api_key": "call-key",
            },
            blocking=True,
            return_response=True,
        )
        assert result2 is not None
    assert result2["ai"] == {
        "base_url": "https://api.example.com/v1",
        "model": "other-model",
    }
    url2, kwargs2 = fake2.calls[0]
    assert url2 == "https://api.example.com/v1/chat/completions"
    assert kwargs2["json"]["model"] == "other-model"
    assert kwargs2["allow_redirects"] is False
    assert kwargs2["headers"]["Authorization"] == "Bearer call-key"

    fake3 = _FakeSession(content='{"emotion":"curious","action":"look"}')
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake3):
        await hass.services.async_call(
            DOMAIN,
            "react_ai",
            {
                "base_url": "http://192.168.1.9:11434/v1",
                "model": "local-model",
            },
            blocking=True,
            return_response=True,
        )
    _, kwargs3 = fake3.calls[0]
    assert "Authorization" not in kwargs3["headers"]
    assert kwargs3["json"]["model"] == "local-model"


@pytest.mark.asyncio
async def test_react_ai_failure_modes_and_no_dispatch(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry = await _add_entry(hass)
    _, push = await _setup_with_push(hass, entry, monkeypatch)
    fake = _FakeSession(content='{"emotion":"happy"}')
    with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake):
        result = await hass.services.async_call(
            DOMAIN, "react_ai", {}, blocking=True, return_response=True
        )
        assert result is not None
    assert result["dispatched"] is True
    assert isinstance(result["director"], dict)
    assert result["director"]["fallback"] is True
    assert result["director"]["fallback_reason"] == "ai_not_configured"
    assert result["ai"] == {"configured": False}
    assert fake.calls == []
    assert push.await_count == 1
    push.reset_mock()
    with (
        patch("custom_components.esp_cat.async_get_clientsession", return_value=fake),
        pytest.raises(ServiceValidationError) as ctx,
    ):
        await hass.services.async_call(
            DOMAIN,
            "react_ai",
            {"fallback": False},
            blocking=True,
            return_response=True,
        )
    assert ctx.value.translation_key == "ai_not_configured"
    assert push.await_count == 0

    ai_options = _flat_options(
        **{
            CONF_AI_BASE_URL: "http://localhost:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret-key",
        }
    )
    entry2 = await _add_entry(
        hass,
        data={CONF_HOST: "10.0.0.7", CONF_PORT: 8080, CONF_API_KEY: "other-key"},
        options=ai_options,
    )
    _, push2 = await _setup_with_push(hass, entry2, monkeypatch)
    fake = _FakeSession()
    with (
        patch("custom_components.esp_cat.async_get_clientsession", return_value=fake),
        pytest.raises(ServiceValidationError) as ctx,
    ):
        await hass.services.async_call(
            DOMAIN,
            "react_ai",
            {"entry_id": entry2.entry_id, "base_url": "http://api.example.com/v1"},
            blocking=True,
            return_response=True,
        )
    assert ctx.value.translation_key == "ai_invalid_base_url"
    assert fake.calls == []
    assert push2.await_count == 0

    cases: list[tuple[_FakeSession, str]] = [
        (_FakeSession(status=500, body="upstream error"), "ai_request_failed"),
        (_FakeSession(error=TimeoutError("timed out")), "ai_request_failed"),
        (_FakeSession(content="not json"), "ai_invalid_json"),
        (_FakeSession(body='{"choices":[]}'), "ai_bad_response"),
        (_FakeSession(content='{"emotion":"ecstatic"}'), "ai_invalid_reaction"),
        (_FakeSession(content='{"version":9,"emotion":"happy"}'), "ai_invalid_reaction"),
    ]
    for index, (fake_case, key) in enumerate(cases):
        push2.reset_mock()
        with (
            patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_case),
            pytest.raises(HomeAssistantError) as strict_error,
        ):
            await hass.services.async_call(
                DOMAIN,
                "react_ai",
                {"entry_id": entry2.entry_id, "fallback": False, "input": f"strict {index}"},
                blocking=True,
                return_response=True,
            )
        assert strict_error.value.translation_key == key
        assert len(fake_case.calls) == (1 if key == "ai_request_failed" else 3)
        assert "ai-secret-key" not in str(strict_error.value)
        assert push2.await_count == 0

    for index, (fake_case, expected_reason) in enumerate(cases):
        push2.reset_mock()
        if expected_reason != "ai_request_failed":
            with (
                patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_case),
                pytest.raises(HomeAssistantError) as failed,
            ):
                await hass.services.async_call(
                    DOMAIN,
                    "react_ai",
                    {"entry_id": entry2.entry_id, "input": f"fallback {index}"},
                    blocking=True,
                    return_response=True,
                )
            assert failed.value.translation_key == expected_reason
            assert len(fake_case.calls) == 6
            assert push2.await_count == 0
            continue
        with patch("custom_components.esp_cat.async_get_clientsession", return_value=fake_case):
            result = await hass.services.async_call(
                DOMAIN,
                "react_ai",
                {"entry_id": entry2.entry_id, "input": f"fallback {index}"},
                blocking=True,
                return_response=True,
            )
            assert result is not None
        assert result["dispatched"] is True
        assert isinstance(result["director"], dict)
        assert result["director"]["fallback"] is True
        assert result["director"]["fallback_reason"]
        assert isinstance(result["reaction"], dict)
        assert result["reaction"]["emotion"] in {
            "neutral",
            "happy",
            "excited",
            "curious",
            "loved",
            "surprised",
            "sad",
            "sleepy",
            "hungry",
            "cold",
            "angry",
            "scared",
        }
        assert "ai-secret-key" not in json.dumps(result)
        assert push2.await_count == 1
        assert expected_reason
    assert entry.entry_id != entry2.entry_id


@pytest.mark.asyncio
async def test_coffee_type_detection_signals_and_persistence(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, freezer: FrozenDateTimeFactory
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    hass.states.async_set("binary_sensor.coffee", "off")
    hass.states.async_set("sensor.program", "Ready")
    options = _flat_options(
        coffee_entity="binary_sensor.coffee",
        coffee_program_entity="sensor.program",
        coffee_trigger_state="on",
        coffee_window_minutes=10,
        coffee_espresso_states="Espresso",
        coffee_latte_states="Latte Macchiato, Latte",
        coffee_coffee_states="Coffee, Kaffee",
    )
    entry = await _add_entry(hass, options=options)
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)

    hass.states.async_set("sensor.program", "Espresso")
    await hass.async_block_till_done()
    hass.states.async_set("sensor.program", "Rinsing")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "espresso"
    assert coordinator.timers.coffee_made_at > 0
    assert coordinator._last_coffee_kind == "espresso"
    push.reset_mock()
    await coordinator.async_push()
    path = _last_path(push)
    signals = path.lstrip("/").split("/")[11]
    assert "e" in signals
    assert "k" not in signals and "l" not in signals
    assert coordinator.timers.to_dict()["coffee_kind"] == "espresso"

    hass.states.async_set("binary_sensor.coffee", "off")
    await hass.async_block_till_done()
    hass.states.async_set("sensor.program", "Latte")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "latte_macchiato"
    push.reset_mock()
    await coordinator.async_push()
    signals = _last_path(push).lstrip("/").split("/")[11]
    assert "l" in signals
    assert "k" not in signals and "e" not in signals

    hass.states.async_set("binary_sensor.coffee", "off")
    await hass.async_block_till_done()
    hass.states.async_set("sensor.program", "Rinsing")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "latte_macchiato"
    assert coordinator._last_coffee_kind == "latte_macchiato"

    hass.states.async_set("binary_sensor.coffee", "off")
    await hass.async_block_till_done()
    hass.states.async_set("sensor.program", "Kaffee")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "coffee"
    push.reset_mock()
    await coordinator.async_push()
    signals = _last_path(push).lstrip("/").split("/")[11]
    assert "k" in signals
    assert "e" not in signals and "l" not in signals

    freezer.move_to(freezer() + timedelta(minutes=10))
    push.reset_mock()
    await coordinator.async_push()
    expired_signals = _last_path(push).lstrip("/").split("/")[11]
    assert not any(letter in expired_signals for letter in "kel")

    freezer.move_to(freezer() - timedelta(minutes=10))
    hass.states.async_set("binary_sensor.coffee", "off")
    await hass.async_block_till_done()
    hass.states.async_set("sensor.program", "Espresso")
    await hass.async_block_till_done()
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "espresso"
    assert await hass.config_entries.async_unload(entry.entry_id)
    await hass.async_block_till_done()
    with patch(
        "custom_components.esp_cat.api.PanelClient.async_push", AsyncMock(return_value=None)
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
    assert entry.runtime_data.timers.coffee_kind == "espresso"
    assert entry.runtime_data.timers.coffee_made_at > 0


@pytest.mark.asyncio
async def test_coffee_detection_without_program_entity_defaults_to_coffee(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    hass.states.async_set("binary_sensor.meeting", "off")
    hass.states.async_set("binary_sensor.coffee", "off")
    options = _flat_options(
        coffee_entity="binary_sensor.coffee",
        coffee_program_entity="",
        coffee_trigger_state="on",
        coffee_window_minutes=10,
    )
    entry = await _add_entry(hass, options=options)
    coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
    hass.states.async_set("binary_sensor.coffee", "on")
    await hass.async_block_till_done()
    assert coordinator.timers.coffee_kind == "coffee"
    push.reset_mock()
    await coordinator.async_push()
    signals = _last_path(push).lstrip("/").split("/")[11]
    assert "k" in signals
    assert "e" not in signals and "l" not in signals


@pytest.mark.asyncio
async def test_diagnostics_redacts_ai_key_and_rule_secrets(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    options = _flat_options(
        **{
            CONF_AI_BASE_URL: "http://localhost:11434/v1",
            CONF_AI_MODEL: "cat-model",
            CONF_AI_API_KEY: "ai-secret-key",
            CONF_REACTION_RULES: [
                {
                    "id": "secret_rule",
                    "name": "Secret rule",
                    "trigger_type": "state",
                    "entity_id": "binary_sensor.motion",
                    "to_state": "on",
                    "event_data": {"token": "rule-secret"},
                    "emotion": "happy",
                    "action": "wave",
                }
            ],
        }
    )
    entry = await _add_entry(hass, options=options)
    await _setup_with_push(hass, entry, monkeypatch)
    result = await async_get_config_entry_diagnostics(hass, entry)
    assert result["entry"]["data"][CONF_API_KEY] == "**REDACTED**"
    assert result["entry"]["options"][CONF_AI_API_KEY] == "**REDACTED**"
    assert result["coordinator"]["config"][CONF_AI_API_KEY] == "**REDACTED**"
    text = json.dumps(result)
    assert "sekret-key" not in text
    assert "ai-secret-key" not in text
    assert "rule-secret" not in text
