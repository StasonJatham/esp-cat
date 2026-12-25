from __future__ import annotations

import json
from unittest.mock import AsyncMock, patch

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError

from custom_components.esp_cat.ai import AiClient
from custom_components.esp_cat.ai_protocol import AiJsonError, parse_json_object
from custom_components.esp_cat.capabilities import normalize_capabilities
from custom_components.esp_cat.const import DOMAIN
from custom_components.esp_cat.director import DirectorError, parse_ai_decision

from .integration_support import _add_entry, _caps_payload, _flat_options, _setup_with_caps


def _reply(content: str) -> tuple[int, str]:
    return 200, json.dumps(
        {"choices": [{"message": {"content": content}}], "usage": {"total_tokens": 17}}
    )


async def _prepare(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> tuple[str, AsyncMock, AsyncMock]:
    hass.states.async_set("binary_sensor.meeting", "off")
    entry = await _add_entry(
        hass,
        options=_flat_options(
            ai_base_url="http://localhost:11434/v1",
            ai_model="cat-model",
            ai_api_key="private-provider-key",
        ),
    )
    caps = _caps_payload()
    caps.update(
        actions=["dance", "wave"],
        motions=[{"target": "body", "motion": "bounce"}, {"target": "tail", "motion": "wag"}],
    )
    _, push, state = await _setup_with_caps(hass, entry, monkeypatch, caps)
    return entry.entry_id, push, state


@pytest.mark.asyncio
async def test_two_repairs_then_one_validated_dispatch(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)
    outfit = {"hat": "crown", "glasses": "shades"}
    request = {"version": 2, "emotion": "happy", "action": "dance", "look": outfit}
    invalid = json.dumps({**request, "tracks": [{"target": "body", "motion": "wag"}]})
    valid = json.dumps({**request, "tracks": [{"target": "body", "motion": "bounce"}]})
    post = AsyncMock(side_effect=[_reply("bad json"), _reply(invalid), _reply(valid)])
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN, "react", {"input": "My team won!"}, blocking=True, return_response=True
        )
    assert result is not None
    assert post.await_count == 3
    assert "max_tokens" not in post.await_args_list[0].args[0]
    messages = post.await_args_list[2].args[0]["messages"]
    assert json.loads(messages[-2]["content"]) == json.loads(invalid)
    assert "unsupported_target_motion_pair" in messages[-1]["content"]
    assert isinstance(result["director"], dict)
    assert result["director"]["repairs"] == 2
    assert result["director"]["tokens"] == {"total_tokens": 51}
    assert isinstance(result["state"], dict)
    assert isinstance(result["state"]["look"], dict)
    assert result["state"]["look"]["hat"] == "crown"
    assert result["state"]["look"]["glasses"] == "shades"
    state.assert_awaited_once()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
@pytest.mark.expected_log("ai", "ERROR", "ESP Cat AI validation failed. No dispatch.", 1)
async def test_failed_repairs_log_redacted_prompt_and_never_dispatch(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, caplog: pytest.LogCaptureFixture
) -> None:
    entry_id, push, state = await _prepare(hass, monkeypatch)
    post = AsyncMock(
        side_effect=[
            _reply('{"private-output":true}'),
            _reply('{"no_reaction":true,"action":"dance"}'),
            _reply('{"version":2,"action":"private-action"}'),
        ]
    )
    with patch.object(AiClient, "_post", post), pytest.raises(HomeAssistantError):
        await hass.services.async_call(
            DOMAIN, "react", {"input": "private-input"}, blocking=True, return_response=True
        )
    assert post.await_count == 3
    logs = "\n".join(
        record.getMessage() for record in caplog.records if record.name.endswith(".esp_cat.ai")
    )
    for expected in (
        "Prompt=",
        "Correct the previous answer",
        "unknown_field",
        "conflicting_no_reaction",
        "unknown_action",
    ):
        assert expected in logs
    assert "private-" not in logs
    push.assert_not_awaited()
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
async def test_meeting_preempts_invalid_response_without_repair(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)

    async def meeting(_: object) -> tuple[int, str]:
        hass.states.async_set("binary_sensor.meeting", "on")
        return _reply("bad json")

    post = AsyncMock(side_effect=meeting)
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN, "react", {"input": "My team won!"}, blocking=True, return_response=True
        )
    assert result is not None
    assert result["reason"] == "meeting"
    post.assert_awaited_once()
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.parametrize(
    "content",
    ['{"action":"dance","action":"wave"}', '{"intensity":NaN}', 'Here: {"action":"dance"}'],
)
def test_ambiguous_or_invalid_json_rejected(content: str) -> None:
    with pytest.raises(AiJsonError):
        parse_json_object(content, allow_prose=False)


def test_typed_v2_and_duplicate_effects() -> None:
    caps = normalize_capabilities(_caps_payload())
    request = {"version": 2, "action": "dance"}
    with pytest.raises(DirectorError, match="expected_integer"):
        parse_ai_decision({**request, "intensity": "50"}, caps)
    with pytest.raises(DirectorError, match="duplicate_effect"):
        parse_ai_decision({**request, "effects": [{"type": "coin_rain"}] * 2}, caps)


@pytest.mark.asyncio
async def test_meeting_preempts_schema_retry(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)

    async def meeting(_: object) -> tuple[int, str]:
        hass.states.async_set("binary_sensor.meeting", "on")
        return 400, '{"error":{"param":"response_format","code":"unsupported_parameter"}}'

    post = AsyncMock(side_effect=meeting)
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "hello", "fallback": False},
            blocking=True,
            return_response=True,
        )
    assert result is not None
    assert result["reason"] == "meeting"
    post.assert_awaited_once()
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
async def test_api_key_override_isolated_from_saved_director_cache(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)
    post = AsyncMock(return_value=_reply('{"no_reaction":true}'))
    with patch.object(AiClient, "_post", post):
        for overrides, cached in (({}, False), ({"api_key": "temporary"}, False), ({}, True)):
            result = await hass.services.async_call(
                DOMAIN,
                "react",
                {"input": "hello", **overrides},
                blocking=True,
                return_response=True,
            )
            assert result is not None
            assert isinstance(result["director"], dict)
            assert result["director"]["cached"] is cached
    assert post.await_count == 2
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
async def test_binding_excludes_entities_outside_prompt_budget(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)
    entities = [f"sensor.sample_{index:02}" for index in range(25)]
    hass.states.async_set(entities[-1], "omitted")
    generate = AsyncMock(return_value={"no_reaction": True})
    with patch.object(AiClient, "async_generate_decision", generate):
        await hass.services.async_call(
            DOMAIN, "react", {"entities": entities}, blocking=True, return_response=True
        )
    assert generate.await_args is not None
    context, _, bindings, _ = generate.await_args.args
    assert entities[-1] not in context["entities"]
    assert "omitted" not in bindings
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)
