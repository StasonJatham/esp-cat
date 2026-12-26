from __future__ import annotations

import copy
import re
from collections.abc import Mapping
from typing import Any, Final

from .schema import (
    COFFEE_KIND_COFFEE,
    COFFEE_KIND_FIELDS,
    DEFAULTS,
    ENTITY_FIELDS,
    EXTRA_IDLE,
    IDLE_WIDGETS,
    ROOM_THEMES,
    selected_slides,
)
from .values import parse_float, parse_int


def normalize_config(*mappings: Mapping[str, object] | object) -> dict[str, Any]:
    merged = copy.deepcopy(dict(DEFAULTS))
    for mapping in mappings:
        if isinstance(mapping, Mapping):
            for key in DEFAULTS:
                if key in mapping:
                    merged[key] = mapping[key]
            for key, value in mapping.items():
                if isinstance(key, str) and key.startswith("widget_"):
                    merged[key] = value
    for key in ENTITY_FIELDS:
        value = merged.get(key)
        merged[key] = str(value).strip() if value is not None else ""
    merged["learn_habits"] = merged["learn_habits"] is True
    if merged["room_theme"] not in ROOM_THEMES:
        merged["room_theme"] = DEFAULTS["room_theme"]
    if merged["idle_widget"] not in IDLE_WIDGETS:
        merged["idle_widget"] = "default"
    merged["reading_speed_wpm"] = _cfg_int(
        merged["reading_speed_wpm"], DEFAULTS["reading_speed_wpm"], 60, 600
    )
    duration = parse_int(merged["slide_seconds"])
    merged["slide_seconds"] = duration if duration is not None and 5 <= duration <= 3600 else 60
    host = merged.get("host")
    merged["host"] = str(host).strip() if host is not None else DEFAULTS["host"]
    api_key = merged.get("api_key")
    merged["api_key"] = str(api_key).strip() if api_key is not None else ""
    for field in ("ai_base_url", "ai_model", "ai_api_key", "ai_system_prompt"):
        value = merged.get(field)
        merged[field] = str(value).strip() if value is not None else ""
    rules = merged.get("reaction_rules")
    merged["reaction_rules"] = (
        [copy.deepcopy(rule) for rule in rules if isinstance(rule, Mapping)]
        if isinstance(rules, list)
        else []
    )
    widgets = merged.get("panel_widgets")
    merged["panel_widgets"] = copy.deepcopy(dict(widgets)) if isinstance(widgets, Mapping) else {}
    trigger = merged.get("coffee_trigger_state")
    merged["coffee_trigger_state"] = (
        str(trigger).strip() if trigger is not None and str(trigger).strip() else "on"
    )
    for field in (
        "coffee_espresso_states",
        "coffee_latte_states",
        "coffee_coffee_states",
    ):
        value = merged.get(field)
        merged[field] = (
            str(value).strip() if value is not None and str(value).strip() else DEFAULTS[field]
        )
    merged["port"] = _cfg_int(merged.get("port"), DEFAULTS["port"], 1, 65535)
    merged["push_interval"] = _cfg_int(
        merged.get("push_interval"), DEFAULTS["push_interval"], 2, 300
    )
    merged["bonus_seconds"] = _cfg_int(
        merged.get("bonus_seconds"), DEFAULTS["bonus_seconds"], 1, 900
    )
    merged["coffee_window_minutes"] = _cfg_int(
        merged.get("coffee_window_minutes"), DEFAULTS["coffee_window_minutes"], 1, 1440
    )
    merged["door_delay_minutes"] = _cfg_int(
        merged.get("door_delay_minutes"), DEFAULTS["door_delay_minutes"], 0, 1440
    )
    merged["ai_timeout_seconds"] = _cfg_int(
        merged.get("ai_timeout_seconds"), DEFAULTS["ai_timeout_seconds"], 5, 60
    )
    merged["ai_temperature"] = max(
        0.0,
        min(
            2.0,
            _cfg_float(merged.get("ai_temperature"), DEFAULTS["ai_temperature"]),
        ),
    )
    tokens = parse_int(merged.get("ai_max_tokens"))
    merged["ai_max_tokens"] = (
        tokens if tokens is not None and tokens >= 0 else DEFAULTS["ai_max_tokens"]
    )
    merged["ai_json_schema"] = (
        merged["ai_json_schema"]
        if isinstance(merged.get("ai_json_schema"), bool)
        else DEFAULTS["ai_json_schema"]
    )
    merged["cold_threshold"] = _cfg_float(merged.get("cold_threshold"), DEFAULTS["cold_threshold"])
    for field in ("stock_gain_threshold", "stock_loss_threshold"):
        merged[field] = _cfg_float(merged.get(field), DEFAULTS[field])
    merged["hot_threshold"] = _cfg_float(merged.get("hot_threshold"), DEFAULTS["hot_threshold"])
    return merged


def _cfg_int(value: object, default: int, low: int, high: int) -> int:
    number = parse_int(value)
    if number is None:
        return default
    return max(low, min(high, number))


def _cfg_float(value: object, default: float) -> float:
    number = parse_float(value)
    if number is None:
        return default
    return number


def validate_host(host: object) -> bool:
    if not isinstance(host, str):
        return False
    host = host.strip()
    if not host or len(host) > 253:
        return False
    if any(ch.isspace() for ch in host):
        return False
    return not any(token in host for token in ("://", "@", "%", "/", "\\", "?", "#", ":"))


def validate_panel_settings(
    host: object, port: object, api_key: object, push_interval: object
) -> dict[str, str]:
    errors: dict[str, str] = {}
    if not validate_host(host):
        errors["host"] = "invalid_host"
    port_value = parse_int(port)
    if port_value is None or not 1 <= port_value <= 65535:
        errors["port"] = "invalid_port"
    interval = parse_int(push_interval)
    if interval is None or not 2 <= interval <= 300:
        errors["push_interval"] = "invalid_interval"
    if not isinstance(api_key, str) or not api_key.strip():
        errors["api_key"] = "invalid_key"
    return errors


ENTITY_ID_RE: Final = re.compile(r"^[a-z_]+\.[a-z0-9_]+$")


def validate_entity_id(value: object) -> bool:
    return isinstance(value, str) and bool(ENTITY_ID_RE.fullmatch(value.strip()))


def trigger_states(value: object) -> tuple[str, ...]:
    if not isinstance(value, str):
        return ("on",)
    states = tuple(part.strip().lower() for part in value.split(",") if part.strip())
    return states or ("on",)


def _state_list(value: object) -> tuple[str, ...]:
    if not isinstance(value, str):
        return ()
    return tuple(part.strip().lower() for part in value.split(",") if part.strip())


def match_coffee_kind(config: Mapping[str, object], state: object) -> str | None:
    value = str(state or "").strip().lower()
    if not value:
        return None
    for kind, field in COFFEE_KIND_FIELDS:
        if value in _state_list(config.get(field)):
            return kind
    return None


def coffee_kind_for_state(config: Mapping[str, object], state: object) -> str:
    return match_coffee_kind(config, state) or COFFEE_KIND_COFFEE


def gate_rect(value: object) -> tuple[int, int, int, int] | None:
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]{1,3}(?:,[0-9]{1,3}){3}", value):
        return None
    x, y, r, b = map(int, value.split(","))
    if (
        0 <= x < r <= 100
        and 0 <= y < b <= 100
        and r - x >= 4
        and b - y >= 4
        and (r - x) * (b - y) <= 2000
    ):
        return x, y, r, b
    return None


def replay_errors(config: Mapping[str, object]) -> dict[str, str]:
    if (config.get("gate_person_entity") or config.get("replay_gate")) and not (
        config.get("gate_person_entity")
        and config.get("replay_camera")
        and gate_rect(config.get("replay_gate"))
    ):
        return {"replay_gate": "invalid_replay"}
    if not config.get("replay_camera"):
        return {}
    errors: dict[str, str] = {}
    for key in ("replay_camera", "replay_zone"):
        if not re.fullmatch(r"[a-zA-Z0-9_-]{1,128}", str(config.get(key) or "")):
            errors[key] = "invalid_replay"
    topic = str(config.get("replay_topic") or DEFAULTS["replay_topic"])
    if not re.fullmatch(r"[a-zA-Z0-9_./-]{1,256}", topic):
        errors["replay_topic"] = "invalid_replay"
    return errors


def validate_entities_settings(config: Mapping[str, object]) -> dict[str, str]:
    errors = replay_errors(config)
    required = {
        **EXTRA_IDLE,
        "printer": ("print_progress_entity", "print_end_entity"),
        "cat": ("hall_cat_entity",),
        "window": ("window_entity",),
        "waste": ("waste_entity",),
        "daylight": ("sun_entity",),
    }
    selected = selected_slides(config)
    if config.get("idle_widget") == "slideshow":
        required["printer"] += ("print_status_entity",)
        if not selected:
            errors["base"] = "slides_required"
    if any(not config.get(k) for mode in selected for k in required.get(mode, ())):
        errors["base"] = "idle_source_required"
    for field in ENTITY_FIELDS:
        value = str(config.get(field) or "").strip()
        if value and not validate_entity_id(value):
            errors[field] = "invalid_entity"
    for key, domain in (
        ("visitor_entity", "binary_sensor."),
        ("visitor_property_entity", "binary_sensor."),
        ("gate_person_entity", "binary_sensor."),
        ("doorbell_entity", "binary_sensor."),
        ("visitor_camera_entity", "camera."),
        ("room_weather_entity", "weather."),
    ):
        if config.get(key) and not str(config[key]).startswith(domain):
            errors[key] = "invalid_entity"
    trigger = config.get("coffee_trigger_state")
    if not isinstance(trigger, str) or not trigger.strip():
        errors["coffee_trigger_state"] = "invalid_trigger"
    for field in ("coffee_espresso_states", "coffee_latte_states", "coffee_coffee_states"):
        states = config.get(field, DEFAULTS[field])
        if not isinstance(states, str) or not states.strip():
            errors[field] = "invalid_coffee_states"
    duration = parse_int(config.get("bonus_seconds", DEFAULTS["bonus_seconds"]))
    if duration is None or not 1 <= duration <= 900:
        errors["bonus_seconds"] = "invalid_bonus_seconds"
    speed = parse_int(config.get("reading_speed_wpm", DEFAULTS["reading_speed_wpm"]))
    if speed is None or not 60 <= speed <= 600:
        errors["reading_speed_wpm"] = "invalid_reading_speed_wpm"
    window = parse_int(config.get("coffee_window_minutes"))
    if window is None or not 1 <= window <= 1440:
        errors["coffee_window_minutes"] = "invalid_window"
    delay = parse_int(config.get("door_delay_minutes"))
    if delay is None or not 0 <= delay <= 1440:
        errors["door_delay_minutes"] = "invalid_door_delay"
    for field in ("stock_gain_threshold", "stock_loss_threshold"):
        threshold = parse_float(config.get(field, DEFAULTS[field]))
        if threshold is None or not 0 <= threshold <= 100:
            errors[field] = "invalid_threshold"
    cold = parse_float(config.get("cold_threshold"))
    if cold is None or not -50 <= cold <= 50:
        errors["cold_threshold"] = "invalid_threshold"
    hot = parse_float(config.get("hot_threshold"))
    if hot is None or not -50 <= hot <= 80:
        errors["hot_threshold"] = "invalid_threshold"
    return errors


def migrate_entry(
    version: int, data: Mapping[str, object], options: Mapping[str, object]
) -> tuple[dict[str, Any], dict[str, Any]]:
    new_data = dict(data)
    new_options = dict(options)
    if version < 2 and "push_interval" in new_data:
        old_interval = new_data.pop("push_interval")
        new_options.setdefault("push_interval", old_interval)
    return new_data, new_options
