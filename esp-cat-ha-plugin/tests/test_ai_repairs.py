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
from custom_components.esp_cat.director import (
    DirectorError,
    build_response_schema,
    build_system_prompt,
    parse_ai_decision,
)

from .integration_support import _add_entry, _caps_payload, _flat_options, _setup_with_caps


def _reply(content: str) -> tuple[int, str]:
    return 200, json.dumps(
        {"choices": [{"message": {"content": content}}], "usage": {"total_tokens": 17}}
    )


async def _prepare(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch, *, widget: bool = False
) -> tuple[str, AsyncMock, AsyncMock]:
    hass.states.async_set("binary_sensor.meeting", "off")
    entry = await _add_entry(
        hass,
        options=_flat_options(
            ai_base_url="http://localhost:11434/v1",
            room_theme="berlin" if widget else "classic",
            ai_model="cat-model",
            ai_api_key="private-provider-key",
        ),
    )
    caps = _caps_payload()
    if widget:
        caps["features"].extend(["rooms_v1", "idle_v1", "text_widget_v1", "bubble_hex_v1"])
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


def test_story_requires_state_wire_and_validates_every_step() -> None:
    caps = normalize_capabilities(_caps_payload())
    sequence = [{"action": "look"}, {"action": "jump"}]
    assert "sequence" not in build_response_schema(caps, state_wire=False)["properties"]
    assert '"sequence"' not in build_system_prompt(caps, state_wire=False)
    with pytest.raises(DirectorError, match="unsupported_or_mixed_sequence"):
        parse_ai_decision({"sequence": sequence}, caps, state_wire=False)
    with pytest.raises(DirectorError, match="unsupported_or_mixed_sequence"):
        parse_ai_decision({"sequence": sequence, "action": "jump"}, caps)
    with pytest.raises(DirectorError, match="expected_integer"):
        parse_ai_decision({"sequence": [*sequence, {"action": "jump", "intensity": "80"}]}, caps)
    priced = {"sequence": [*sequence, {"action": "jump", "bubble": {"value": "24.50"}}]}
    with pytest.raises(DirectorError, match=r"bubble\.value"):
        parse_ai_decision(priced, caps, set())
    assert len(parse_ai_decision(priced, caps, {"24.50"})["state"]["sequence"]) == 3


@pytest.mark.asyncio
async def test_story_repair_previews_five_steps_without_dispatch(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, push, state = await _prepare(hass, monkeypatch)
    actions = ["wave", "dance", "wave", "dance", "wave"]
    steps = [{"action": action, "duration_ms": 1800} for action in actions]
    wrong = [*steps[:4], {"action": "teleport"}]
    post = AsyncMock(side_effect=[_reply(json.dumps({"sequence": s})) for s in (wrong, steps)])
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Tell a five beat story about waving and dancing.", "preview": True},
            blocking=True,
            return_response=True,
        )
    assert result is not None
    assert post.await_count == 2
    request = post.await_args_list[0].args[0]
    schema = request["response_format"]["json_schema"]["schema"]["properties"]["sequence"]
    assert (schema["minItems"], schema["maxItems"]) == (5, 5)
    assert "no_reaction" not in schema["items"]["properties"]["action"]["enum"]
    assert '"sequence"' in request["messages"][0]["content"]
    assert "sequence.4" in post.await_args_list[1].args[0]["messages"][-1]["content"]
    assert isinstance(result["state"], dict)
    sequence = result["state"]["sequence"]
    assert isinstance(sequence, list)
    for step, action in zip(sequence, actions, strict=True):
        assert isinstance(step, dict) and step["action"] == action
    assert result["preview"] and not result["dispatched"]
    push.assert_not_awaited()
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("model", "mode", "expected"),
    [
        ("deepseek-v4.1-flash", None, {"thinking": {"type": "disabled"}}),
        ("deepseek-v4.1-flash", "low", {"reasoning_effort": "low"}),
        ("deepseek-v4.1-flash", "provider", {}),
        ("other-model", "disabled", {}),
    ],
)
async def test_story_thinking_settings(
    hass: HomeAssistant,
    monkeypatch: pytest.MonkeyPatch,
    model: str,
    mode: str | None,
    expected: dict[str, object],
) -> None:
    options = _flat_options(ai_base_url="http://localhost:11434/v1", ai_model=model)
    if mode is not None:
        options["ai_thinking"] = mode
    entry = await _add_entry(hass, options=options)
    await _setup_with_caps(hass, entry, monkeypatch, _caps_payload())
    post = AsyncMock(return_value=_reply('{"action":"wave"}'))
    with patch.object(AiClient, "_post", post):
        await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Hello!", "preview": True},
            blocking=True,
            return_response=True,
        )
    assert post.await_args is not None
    payload = post.await_args.args[0]
    assert {k: payload[k] for k in ("thinking", "reasoning_effort") if k in payload} == expected
    assert "keep each step minimal" in payload["messages"][0]["content"]
    assert await hass.config_entries.async_unload(entry.entry_id)


@pytest.mark.asyncio
async def test_exact_length_repair_and_truncated_completion(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, push, state = await _prepare(hass, monkeypatch)
    steps = [{"action": "wave"}, {"action": "dance"}, {"action": "wave"}]
    valid = json.dumps({"sequence": steps})
    truncated = json.loads(_reply(valid)[1])
    truncated["choices"][0]["finish_reason"] = "length"
    post = AsyncMock(
        side_effect=[
            (200, json.dumps(truncated)),
            _reply(json.dumps({"sequence": steps[:2]})),
            _reply(valid),
        ]
    )
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Drei kurze Szenen", "preview": True},
            blocking=True,
            return_response=True,
        )
    assert result and isinstance(result["steps"], list) and len(result["steps"]) == 3
    assert "output_token_limit" in post.await_args_list[1].args[0]["messages"][-1]["content"]
    assert (
        "exactly 3 sequence items, received 2"
        in post.await_args_list[2].args[0]["messages"][-1]["content"]
    )
    push.assert_not_awaited()
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
@pytest.mark.expected_log("ai", "ERROR", "ESP Cat AI validation failed. No dispatch.", 1)
async def test_no_partial_story_on_wrong_length(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, push, state = await _prepare(hass, monkeypatch)
    post = AsyncMock(return_value=_reply('{"action":"wave"}'))
    with patch.object(AiClient, "_post", post), pytest.raises(HomeAssistantError):
        await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": "Zeig es in 4 Schritten"},
            blocking=True,
            return_response=True,
        )
    assert post.await_count == 3
    state.assert_not_awaited()
    push.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
async def test_sensor_focus_and_raw_events(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    entry_id, _, state = await _prepare(hass, monkeypatch)
    hass.states.async_set(
        "sensor.zz_quote", "34.79", {"symbol": "PAUL", "change_pct": 1.52, "traded_today": True}
    )
    post = AsyncMock(return_value=_reply('{"action":"dance","emotion":"happy"}'))
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {
                "input": "Die Aktie steigt seit fünf Tagen!",
                "context": [{"date": "Monday", "price": 3, "api_key": "secret"}],
                "entities": ["sensor.zz_quote"],
                "preview": True,
            },
            blocking=True,
            return_response=True,
        )
        assert result and "PAUL,34.79,+1.52%" in str(result["payload"])
        assert post.await_args is not None
        context = json.loads(post.await_args.args[0]["messages"][1]["content"])
        assert context["context"][0]["api_key"] == "**REDACTED**"
        assert context["focus_entities"] == ["sensor.zz_quote"]
        await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": [{"state": "cleaning", "step_count": 6250}], "preview": True},
            blocking=True,
            return_response=True,
        )
        context = json.loads(post.await_args.args[0]["messages"][1]["content"])
        assert context["input"][0]["state"] == "cleaning"
    state.assert_not_awaited()
    assert await hass.config_entries.async_unload(entry_id)


@pytest.mark.asyncio
async def test_widget_is_independent_and_ai_repairs_unknown_numbers(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    _, push, state = await _prepare(hass, monkeypatch, widget=True)
    push.reset_mock()
    await hass.services.async_call(
        DOMAIN,
        "react",
        {"widget": "# Bahn\nFährt wieder", "preview": True},
        blocking=True,
        return_response=True,
    )
    push.assert_not_awaited()
    await hass.services.async_call(
        DOMAIN, "react", {"widget": "# Bahn\nFährt wieder"}, blocking=True, return_response=True
    )
    assert ",Y1,4261686e0a46c3a468727420776965646572," in str(push.await_args)
    state.assert_not_awaited()
    post = AsyncMock(
        side_effect=[
            _reply(
                json.dumps(
                    {
                        "action": "wave",
                        "widget": f"**{n} W**",
                        "bubble": {"type": "speech", "text": "Gut, süß!"},
                    }
                )
            )
            for n in (99, 42)
        ]
    )
    with patch.object(AiClient, "_post", post):
        result = await hass.services.async_call(
            DOMAIN,
            "react",
            {"input": {"power": 42}, "fallback": False},
            blocking=True,
            return_response=True,
        )
    assert result and post.await_count == 2
    assert isinstance(result["state"], dict)
    bubble = result["state"]["bubble"]
    assert isinstance(bubble, dict) and bubble["text"] == "Gut, süß!"
    assert ",Y1,34322057," in str(push.await_args)
    state.assert_awaited_once()
