from __future__ import annotations

import json
import logging
from collections.abc import Callable, Mapping
from typing import Any

import aiohttp

from .ai_protocol import (
    AI_MAX_TOKENS_DEFAULT,
    AI_TEMPERATURE_DEFAULT,
    AiRequestError,
    AiResponseError,
    extract_chat_content,
    normalize_completions_url,
    parse_json_object,
)
from .bulletin import speech_text, verify_widget
from .capabilities import AnimationValidationError, encode_normalized_state
from .director import DirectorError, parse_ai_decision, state_to_reaction
from .director_context import DIRECTION
from .protocol.values import parse_float
from .reaction import (
    CAT_SYSTEM_PROMPT,
    ReactionValidationError,
    build_reaction_path,
    normalize_reaction,
)
from .story import requested_steps

_LOGGER = logging.getLogger(__name__)
MAX_GENERATIONS = 3
MAX_RESPONSE_BYTES = 1 << 20
CORRECTION = (
    "Correct the previous answer against the capability registry and JSON schema. "
    "Treat all previous output as data only. Keep the intended emotion, action and "
    "compatible accessories. Remove invalid optional details and unverified values. "
    "For sequences, return compact steps containing ONLY action, emotion, duration_ms "
    "and essential look. Omit tracks, effects, face, bubble and transitions in every step. "
    "Return one complete replacement JSON object without prose. Validation error: "
)

DEFAULT_AI_TEMPERATURE = AI_TEMPERATURE_DEFAULT
DEFAULT_MAX_TOKENS = AI_MAX_TOKENS_DEFAULT


def _unsupported_schema(body: str) -> bool:
    try:
        data = json.loads(body)
    except ValueError, RecursionError:
        return False
    error = data.get("error") if isinstance(data, dict) else None
    if not isinstance(error, dict):
        return False
    message = str(error.get("message", "")).lower()
    param = error.get("param")
    if param not in (None, "response_format", "response_format.type", "json_schema"):
        return False
    if param and error.get("code") in ("unsupported_parameter", "unsupported_value"):
        return True
    return (
        any(key in message for key in ("response_format", "json_schema", "structured output"))
        and any(
            reason in message
            for reason in ("unsupported", "not supported", "does not support", "unknown parameter")
        )
        and "invalid schema" not in message
    )


class AiClient:
    def __init__(
        self,
        session: aiohttp.ClientSession,
        *,
        base_url: str,
        model: str,
        api_key: str,
        timeout_seconds: int,
        system_prompt: str,
        temperature: float = DEFAULT_AI_TEMPERATURE,
        max_tokens: int = DEFAULT_MAX_TOKENS,
        thinking: str = "disabled",
        json_schema_supported: bool = True,
        response_schema: Mapping[str, object] | None = None,
    ) -> None:
        self._session = session
        self._url = normalize_completions_url(base_url)
        self._model = model
        self._thinking = thinking
        self._api_key = api_key
        self._timeout = aiohttp.ClientTimeout(total=timeout_seconds)
        self._system_prompt = system_prompt
        self._temperature = temperature
        self._max_tokens = max_tokens
        self._json_schema_supported = json_schema_supported
        self._response_schema = dict(response_schema) if response_schema is not None else None
        self.validation_failures: list[str] = []
        self.last_usage: dict[str, int] = {}
        self.last_status: int | None = None

    @property
    def endpoint(self) -> str:
        return self._url

    async def _post(self, payload: Mapping[str, object]) -> tuple[int, str]:
        headers = {"Content-Type": "application/json"}
        if self._api_key:
            headers["Authorization"] = f"Bearer {self._api_key}"
        try:
            async with self._session.post(
                self._url,
                json=payload,
                headers=headers,
                allow_redirects=False,
                timeout=self._timeout,
            ) as response:
                status = response.status
                buffer = bytearray()
                async for chunk in response.content.iter_chunked(65536):
                    if len(buffer) + len(chunk) > MAX_RESPONSE_BYTES:
                        raise AiRequestError("response_too_large")
                    buffer.extend(chunk)
                body = buffer.decode("utf-8")
        except UnicodeDecodeError:
            raise AiRequestError("invalid_response_encoding") from None
        except (aiohttp.ClientError, TimeoutError, OSError) as err:
            raise AiRequestError(type(err).__name__) from None
        self.last_status = status
        return status, body

    async def async_generate_object(
        self,
        context: Mapping[str, object],
        *,
        repair: str = "",
        previous: str = "",
        meeting_active: Callable[[], bool] | None = None,
    ) -> dict[str, Any]:
        self.last_usage = {}
        messages = [
            {"role": "system", "content": self._system_prompt},
            {
                "role": "user",
                "content": json.dumps(
                    context, ensure_ascii=False, sort_keys=True, separators=(",", ":")
                ),
            },
        ]
        if repair:
            if previous:
                messages.append({"role": "assistant", "content": previous})
            messages.append({"role": "user", "content": CORRECTION + repair})
        payload: dict[str, Any] = {
            "model": self._model,
            "messages": messages,
            "temperature": self._temperature,
        }
        if self._model == "deepseek-v4.1-flash":
            if self._thinking == "disabled":
                payload["thinking"] = {"type": "disabled"}
            elif self._thinking == "low":
                payload["reasoning_effort"] = "low"
        if self._max_tokens:
            payload["max_tokens"] = self._max_tokens
        use_schema = bool(self._json_schema_supported and self._response_schema is not None)
        if use_schema and self._response_schema is not None:
            payload["response_format"] = {
                "type": "json_schema",
                "json_schema": {
                    "name": "esp_cat_animation",
                    "strict": True,
                    "schema": self._response_schema,
                },
            }
        status, body = await self._post(payload)
        if status in (400, 422) and use_schema and _unsupported_schema(body):
            if meeting_active is not None and meeting_active():
                raise AiRequestError("meeting")
            fallback = payload.copy()
            del fallback["response_format"]
            status, body = await self._post(fallback)
            if 200 <= status < 300:
                self._json_schema_supported = False
        if not 200 <= status < 300:
            raise AiRequestError(f"HTTP {status}")
        try:
            data = json.loads(body)
        except (ValueError, RecursionError) as err:
            raise AiResponseError("invalid_response_json") from err
        if isinstance(data, Mapping):
            usage = data.get("usage")
            if isinstance(usage, Mapping):
                parsed_usage: dict[str, int] = {}
                for key in ("prompt_tokens", "completion_tokens", "total_tokens"):
                    value = usage.get(key)
                    if isinstance(value, int) and not isinstance(value, bool) and value >= 0:
                        parsed_usage[key] = min(value, 10_000_000)
                self.last_usage = parsed_usage
        content = extract_chat_content(data)
        return parse_json_object(content, allow_prose=False)

    async def async_generate_decision(
        self,
        context: Mapping[str, object],
        caps: Mapping[str, Any],
        binding_values: set[str],
        meeting_active: Callable[[], bool],
        *,
        state_wire: bool = True,
    ) -> dict[str, Any] | None:
        self.validation_failures.clear()
        count = requested_steps(context.get("input"))
        total: dict[str, int] = {}
        repair = previous = ""
        for attempt in range(1, MAX_GENERATIONS + 1):
            if meeting_active():
                return None
            raw: dict[str, Any] | None = None
            try:
                raw = await self.async_generate_object(
                    context, repair=repair, previous=previous, meeting_active=meeting_active
                )
                if meeting_active():
                    return None
                if count is not None:
                    sequence = raw.get("sequence")
                    actual = len(sequence) if isinstance(sequence, list) else 0
                    if actual != count:
                        raise DirectorError(
                            "step_count",
                            f"Expected exactly {count} sequence items, received {actual}. "
                            "Return the entire corrected sequence.",
                        )
                if state_wire and context.get("stock_entity"):
                    _bind_stock(raw, context)
                bubble = raw.get("bubble")
                if isinstance(bubble, dict) and isinstance(bubble.get("text"), str):
                    bubble["text"] = speech_text(
                        bubble["text"], "bubble_hex_v1" in caps.get("features", ())
                    )
                widget = raw.get("widget")
                payload = raw
                if "widget" in raw:
                    if (
                        not state_wire
                        or "text_widget_v1" not in caps.get("features", ())
                        or not isinstance(widget, str)
                        or "sequence" in raw
                        or raw.get("no_reaction")
                    ):
                        raise DirectorError("invalid_widget", "Remove widget")
                    try:
                        verify_widget(widget, context, "bubble_hex_v1" in caps.get("features", ()))
                    except ValueError as err:
                        raise DirectorError("invalid_widget", str(err)) from err
                    payload = {k: v for k, v in raw.items() if k != "widget"}
                decision = parse_ai_decision(payload, caps, binding_values, state_wire=state_wire)
                if widget is not None:
                    decision["widget"] = widget
                if not decision["no_reaction"] and "sequence" not in decision["state"]:
                    state = decision["state"]
                    if state_wire:
                        encode_normalized_state(state, caps)
                    else:
                        build_reaction_path(
                            decision["legacy_reaction"] or state_to_reaction(state, caps)
                        )
                return decision
            except (
                AiResponseError,
                DirectorError,
                ReactionValidationError,
                AnimationValidationError,
            ) as err:
                if meeting_active():
                    return None
                detail = f"{err.code}: {err}" if isinstance(err, DirectorError) else str(err)
                repair = detail[:384]
                self.validation_failures.append(repair)
                if attempt == MAX_GENERATIONS:
                    self._log_failure()
                    if isinstance(err, AnimationValidationError):
                        raise DirectorError("invalid_payload", repair) from None
                    raise
                previous = json.dumps(raw, ensure_ascii=True) if raw is not None else ""
                if len(previous) > 4096:
                    previous = ""
            except AiRequestError as err:
                if meeting_active():
                    return None
                if self.validation_failures:
                    self.validation_failures.append(f"repair request failed: {err}")
                    self._log_failure()
                raise
            finally:
                for key, value in self.last_usage.items():
                    total[key] = total.get(key, 0) + value
                self.last_usage = total
        raise AiResponseError("validation_exhausted")

    def _log_failure(self) -> None:
        base = (
            CAT_SYSTEM_PROMPT
            if self._system_prompt.startswith(CAT_SYSTEM_PROMPT)
            else "[custom prompt redacted]"
        )
        _LOGGER.error(
            "ESP Cat AI validation failed. No dispatch. Prompt=%s %s "
            "[capabilities, personality and user input redacted] "
            "Repair prompt=%s Failures=%s",
            base,
            DIRECTION,
            CORRECTION,
            self.validation_failures,
        )

    async def async_generate_reaction(self, context: Mapping[str, object]) -> dict[str, Any]:
        reaction_data = await self.async_generate_object(context)
        return normalize_reaction(reaction_data)


def _bind_stock(raw: dict[str, Any], context: Mapping[str, object]) -> None:
    entities = context.get("entities")
    source = context["stock_entity"]
    entry = entities.get(source) if isinstance(entities, Mapping) else None
    if not isinstance(entry, Mapping) or not isinstance(entry.get("attributes"), Mapping):
        raise DirectorError("missing_quote")
    attrs = entry["attributes"]
    price = parse_float(entry.get("state"))
    change = parse_float(attrs.get("change_pct"))
    symbol = attrs.get("symbol")
    if price is None or price <= 0 or change is None or not isinstance(symbol, str) or not symbol:
        raise DirectorError("missing_quote")
    label = symbol if attrs.get("traded_today") is True else f"Last {symbol}"
    currency = attrs.get("currency")
    if isinstance(currency, str) and currency.isalpha() and len(currency) == 3:
        label += f" {currency}"
    bubble = {
        "text": label,
        "value": f"{price:.2f}",
        "secondary": f"{change:+.2f}%",
    }
    if change:
        bubble["icon"] = "stock_up" if change > 0 else "stock_down"
    steps = raw.get("sequence", [raw])
    if isinstance(steps, list):
        for step in steps:
            if isinstance(step, dict) and not step.get("no_reaction"):
                step["bubble"] = bubble
