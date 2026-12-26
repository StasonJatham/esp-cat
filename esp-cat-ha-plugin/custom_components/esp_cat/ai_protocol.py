from __future__ import annotations

import ipaddress
import json
import math
import re
from collections.abc import Mapping
from typing import Any
from urllib.parse import urlsplit, urlunsplit

SECRET_KEY_PARTS: tuple[str, ...] = (
    "api_key",
    "apikey",
    "panel_key",
    "cookie",
    "private_key",
    "token",
    "password",
    "passwd",
    "secret",
    "authorization",
    "credential",
    "access_code",
    "passcode",
    "access_key",
    "auth_token",
)
MAX_ATTRIBUTE_STRING = 200
AI_TIMEOUT_MIN = 5
AI_TIMEOUT_MAX = 60
AI_TIMEOUT_DEFAULT = 15
AI_TEMPERATURE_MIN = 0.0
AI_TEMPERATURE_MAX = 2.0
AI_TEMPERATURE_DEFAULT = 0.4
AI_MAX_TOKENS_DEFAULT = 0


class AiError(Exception):
    pass


class AiConfigError(AiError):
    pass


class AiRequestError(AiError):
    pass


class AiResponseError(AiError):
    pass


class AiJsonError(AiResponseError):
    pass


def _is_local_host(hostname: str) -> bool:
    host = hostname.strip().lower().rstrip(".")
    if not host:
        return False
    try:
        address = ipaddress.ip_address(host)
    except ValueError:
        return host.endswith(".local") or (
            re.fullmatch(r"[a-z0-9_-]+", host) is not None
            and not re.fullmatch(r"0x[0-9a-f]+|[0-9]+", host)
        )
    return bool(address.is_private or address.is_loopback or address.is_link_local)


def validate_ai_base_url(base_url: object) -> bool:
    if not isinstance(base_url, str):
        return False
    text = base_url.strip()
    if not text:
        return False
    try:
        parts = urlsplit(text)
        if parts.port == 0 or any(char.isspace() for char in parts.netloc):
            return False
    except ValueError:
        return False
    if parts.scheme not in ("http", "https") or not parts.hostname:
        return False
    if parts.username is not None or parts.password is not None:
        return False
    if parts.query or parts.fragment:
        return False
    return not (parts.scheme == "http" and not _is_local_host(parts.hostname))


def normalize_completions_url(base_url: str) -> str:
    text = base_url.strip()
    if not validate_ai_base_url(text):
        raise AiConfigError("invalid_base_url")
    parts = urlsplit(text)
    path = parts.path.rstrip("/")
    if path.endswith("/chat/completions"):
        new_path = path
    elif path.endswith("/v1"):
        new_path = f"{path}/chat/completions"
    else:
        new_path = f"{path}/v1/chat/completions"
    return urlunsplit((parts.scheme, parts.netloc, new_path, "", ""))


def is_secret_key(key: str) -> bool:
    lowered = key.strip().lower().replace("-", "_")
    return any(part in lowered for part in SECRET_KEY_PARTS)


def redact_context(value: object, key: str | None = None) -> object:
    if key is not None and is_secret_key(key):
        return "**REDACTED**"
    if isinstance(value, Mapping):
        return {str(k): redact_context(v, str(k)) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [redact_context(item) for item in value]
    return value


def _compact_value(value: object) -> str | int | float | None:
    if value is None or isinstance(value, (bool, int)):
        return value
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, str):
        return value if len(value) <= MAX_ATTRIBUTE_STRING else value[:MAX_ATTRIBUTE_STRING]
    return None


def compact_attributes(attributes: Mapping[str, object] | None) -> dict[str, Any]:
    if not isinstance(attributes, Mapping):
        return {}
    compact: dict[str, Any] = {}
    for raw_key in sorted(attributes, key=str):
        key = str(raw_key)
        if is_secret_key(key):
            compact[key] = "**REDACTED**"
            continue
        value = _compact_value(attributes[raw_key])
        if value is not None:
            compact[key] = value
    return compact


def build_context(
    now_iso: str,
    entities: Mapping[str, Mapping[str, object]],
    extra: object = None,
) -> dict[str, Any]:
    context_entities: dict[str, dict[str, Any]] = {}
    for entity_id in sorted(entities):
        entry = entities[entity_id]
        attributes = entry.get("attributes")
        item: dict[str, Any] = {
            "state": str(entry.get("state", "unknown")),
            "attributes": compact_attributes(
                attributes if isinstance(attributes, Mapping) else None
            ),
        }
        last_changed = entry.get("last_changed")
        if last_changed:
            item["last_changed"] = str(last_changed)
        context_entities[entity_id] = item
    context: dict[str, Any] = {"time": now_iso, "entities": context_entities}
    if extra is not None and extra != "":
        context["context"] = redact_context(extra)
    return context


def extract_chat_content(payload: object) -> str:
    if not isinstance(payload, Mapping):
        raise AiResponseError("invalid_response")
    choices = payload.get("choices")
    if not isinstance(choices, list) or not choices:
        raise AiResponseError("missing_choices")
    first = choices[0]
    if not isinstance(first, Mapping):
        raise AiResponseError("invalid_choice")
    if first.get("finish_reason") == "length":
        raise AiResponseError("output_token_limit: shorten JSON, omit optional fields")
    message = first.get("message")
    if not isinstance(message, Mapping):
        raise AiResponseError("missing_message")
    content = message.get("content")
    if isinstance(content, str):
        if not content.strip():
            raise AiResponseError("empty_content")
        return content
    if isinstance(content, list):
        texts: list[str] = []
        for part in content:
            if isinstance(part, str):
                texts.append(part)
            elif isinstance(part, Mapping) and isinstance(part.get("text"), str):
                texts.append(str(part["text"]))
        joined = "".join(texts)
        if not joined.strip():
            raise AiResponseError("empty_content")
        return joined
    raise AiResponseError("missing_content")


def strip_markdown_fences(text: str) -> str:
    stripped = text.strip()
    if not stripped.startswith("```"):
        return stripped
    lines = stripped.splitlines()
    if not lines:
        return stripped
    lines = lines[1:-1] if lines[-1].strip() == "```" else lines[1:]
    return "\n".join(lines).strip()


def _unique_fields(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result = dict(pairs)
    if len(result) != len(pairs):
        raise AiJsonError("duplicate_json_key")
    return result


def _invalid_constant(_: str) -> None:
    raise AiJsonError("invalid_json_number")


def parse_json_object(content: str, *, allow_prose: bool = True) -> dict[str, Any]:
    text = strip_markdown_fences(content)
    candidates = [text]
    first = text.find("{")
    last = text.rfind("}")
    if allow_prose and first != -1 and last > first:
        candidates.append(text[first : last + 1])
    for candidate in candidates:
        try:
            parsed = json.loads(
                candidate, object_pairs_hook=_unique_fields, parse_constant=_invalid_constant
            )
        except ValueError, RecursionError:
            continue
        if isinstance(parsed, dict):
            return parsed
        raise AiJsonError("expected_json_object")
    raise AiJsonError("invalid_json")


def validate_ai_settings(config: Mapping[str, object]) -> dict[str, str]:
    errors: dict[str, str] = {}
    base_url = str(config.get("ai_base_url") or "").strip()
    if base_url and not validate_ai_base_url(base_url):
        errors["ai_base_url"] = "invalid_ai_base_url"
    timeout = config.get("ai_timeout_seconds")
    if timeout is not None:
        timeout_number: int | None = None
        if isinstance(timeout, bool):
            timeout_number = None
        elif isinstance(timeout, int):
            timeout_number = timeout
        elif isinstance(timeout, float) and timeout.is_integer():
            timeout_number = int(timeout)
        elif isinstance(timeout, str):
            text = timeout.strip()
            if text.isdigit():
                timeout_number = int(text)
        if timeout_number is None or not AI_TIMEOUT_MIN <= timeout_number <= AI_TIMEOUT_MAX:
            errors["ai_timeout_seconds"] = "invalid_ai_timeout"
    temperature = config.get("ai_temperature")
    if temperature is not None:
        number: float | None = None
        if isinstance(temperature, bool):
            number = None
        elif isinstance(temperature, (int, float)):
            number = float(temperature)
        elif isinstance(temperature, str):
            try:
                number = float(temperature.strip())
            except ValueError:
                number = None
        if (
            number is None
            or not math.isfinite(number)
            or not AI_TEMPERATURE_MIN <= number <= AI_TEMPERATURE_MAX
        ):
            errors["ai_temperature"] = "invalid_ai_temperature"
    max_tokens = config.get("ai_max_tokens")
    if max_tokens is not None:
        token_number: int | None = None
        if isinstance(max_tokens, bool):
            token_number = None
        elif isinstance(max_tokens, int):
            token_number = max_tokens
        elif isinstance(max_tokens, float) and max_tokens.is_integer():
            token_number = int(max_tokens)
        elif isinstance(max_tokens, str):
            text = max_tokens.strip()
            if text.isdigit():
                token_number = int(text)
        if token_number is None or token_number < 0:
            errors["ai_max_tokens"] = "invalid_ai_max_tokens"
    if config.get("ai_thinking", "disabled") not in ("disabled", "low", "provider"):
        errors["ai_thinking"] = "invalid_ai_thinking"
    json_schema = config.get("ai_json_schema")
    if json_schema is not None and not isinstance(json_schema, bool):
        errors["ai_json_schema"] = "invalid_ai_json_schema"
    return errors
