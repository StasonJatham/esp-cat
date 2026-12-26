from __future__ import annotations

import copy
from collections.abc import Mapping, Sequence
from typing import Any, override

from homeassistant import data_entry_flow
from homeassistant.helpers import selector

from .ai_protocol import validate_ai_settings
from .const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_AI_JSON_SCHEMA,
    CONF_AI_MAX_TOKENS,
    CONF_AI_MODEL,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TEMPERATURE,
    CONF_AI_THINKING,
    CONF_AI_TIMEOUT_SECONDS,
    CONF_API_KEY,
    CONF_BONUS_SECONDS,
    CONF_COFFEE_COFFEE_STATES,
    CONF_COFFEE_ESPRESSO_STATES,
    CONF_COFFEE_LATTE_STATES,
    CONF_COFFEE_TRIGGER_STATE,
    CONF_COFFEE_WINDOW_MINUTES,
    CONF_COLD_THRESHOLD,
    CONF_DOOR_DELAY_MINUTES,
    CONF_HOST,
    CONF_HOT_THRESHOLD,
    CONF_PANEL_WIDGETS,
    CONF_PORT,
    CONF_PUSH_INTERVAL,
    CONF_REACTION_RULES,
    DEFAULT_HOST,
    DEFAULT_PORT,
    PANEL_TIMINGS,
    THRESHOLD_FIELDS,
)
from .protocol import (
    DEFAULTS,
    ENTITY_FIELDS,
    ROLES_BY_SECTION,
    parse_int,
)
from .protocol.schema import IDLE_WIDGETS, REPLAY_FIELDS, ROOM_THEMES, SLIDES
from .reaction import ACTIONS, EMOTIONS, LOOK_KEYS, LOOK_TOKENS
from .rules import (
    CONDITION_OPS,
    RULE_DEFAULTS,
    RULE_FIELDS,
    THRESHOLD_OPS,
    TRIGGER_TYPES,
    format_event_data,
)
from .validation import vol
from .widgets import (
    FALLBACK_ENTITIES,
    ICONS,
    LEGACY_SENSOR_OFFSET,
    clean_widgets_settings,
    slot_types,
)


def _select(
    options: Sequence[str],
    *,
    custom_value: bool = True,
    multiple: bool = False,
) -> selector.SelectSelector:
    return selector.SelectSelector(
        selector.SelectSelectorConfig(
            options=list(options),
            custom_value=custom_value,
            multiple=multiple,
            mode=selector.SelectSelectorMode.DROPDOWN,
        )
    )


def _text() -> selector.TextSelector:
    return selector.TextSelector()


def _number(
    minimum: float,
    maximum: float,
    *,
    step: float = 1,
    unit: str | None = None,
) -> selector.NumberSelector:
    return selector.NumberSelector(
        selector.NumberSelectorConfig(
            min=minimum,
            max=maximum,
            step=step,
            unit_of_measurement=unit or "",
            mode=selector.NumberSelectorMode.BOX,
        )
    )


class OptionalEntitySelector(selector.EntitySelector):
    @override
    def __call__(self, data: object) -> str:
        if data is None or data == "":
            return ""
        return str(super().__call__(data))


def suggested(value: object) -> dict[str, Any]:
    return {"suggested_value": value} if value not in (None, "") else {}


def panel_schema(values: Mapping[str, Any]) -> vol.Schema:
    host = str(values.get(CONF_HOST, DEFAULT_HOST))
    port = parse_int(values.get(CONF_PORT)) or DEFAULT_PORT
    return vol.Schema(
        {
            vol.Required(CONF_HOST, description=suggested(host)): selector.TextSelector(),
            vol.Required(CONF_PORT, default=port): selector.NumberSelector(
                selector.NumberSelectorConfig(
                    min=1,
                    max=65535,
                    step=1,
                    mode=selector.NumberSelectorMode.BOX,
                )
            ),
            vol.Required(CONF_API_KEY): selector.TextSelector(
                selector.TextSelectorConfig(type=selector.TextSelectorType.PASSWORD)
            ),
        }
    )


def _entity_selector() -> OptionalEntitySelector:
    return OptionalEntitySelector()


def widget_sources(values: Mapping[str, Any]) -> dict[str, str]:
    sources = {}
    for key, widget in clean_widgets_settings(values).items():
        if not widget["enabled"] or widget["type"] not in (
            "weather",
            "sensor",
            "entity_state",
            "room_status",
        ):
            continue
        if widget["type"] == "room_status" and (widget["text"] or widget["label"]):
            continue
        index = int(key) - LEGACY_SENSOR_OFFSET
        if (
            index >= 0
            and widget["type"] == "sensor"
            and widget["entity_id"] in ("", values.get(FALLBACK_ENTITIES[index]))
        ):
            continue
        sources[f"source_{key}"] = widget["entity_id"]
    return sources


def entities_schema(values: Mapping[str, Any]) -> vol.Schema:
    def entity_field(field: str) -> tuple[vol.Marker, Any]:
        return (
            vol.Optional(field, description=suggested(str(values.get(field, "")))),
            OptionalEntitySelector(selector.EntitySelectorConfig(domain="camera"))
            if field == "visitor_camera_entity"
            else OptionalEntitySelector(selector.EntitySelectorConfig(domain="sensor"))
            if field == "latency_entity"
            else OptionalEntitySelector(selector.EntitySelectorConfig(domain="weather"))
            if field == "room_weather_entity"
            else OptionalEntitySelector(selector.EntitySelectorConfig(domain="binary_sensor"))
            if field
            in (
                "visitor_entity",
                "visitor_property_entity",
                "gate_person_entity",
                "doorbell_entity",
            )
            else OptionalEntitySelector(selector.EntitySelectorConfig(domain="vacuum"))
            if field == "vacuum_entity"
            else _entity_selector(),
        )

    def num_field(
        field: str,
        default: float,
        minimum: float,
        maximum: float,
        unit: str,
        step: float = 1,
    ) -> tuple[vol.Marker, Any]:
        raw = values.get(field)
        parsed = parse_int(raw) if step == 1 else raw
        try:
            numeric = float(parsed) if parsed is not None else float(default)
        except TypeError, ValueError:
            numeric = float(default)
        default_value: int | float = int(numeric) if step == 1 else numeric
        return (
            vol.Required(field, default=default_value),
            selector.NumberSelector(
                selector.NumberSelectorConfig(
                    min=minimum,
                    max=maximum,
                    step=step,
                    unit_of_measurement=unit,
                    mode=selector.NumberSelectorMode.BOX,
                )
            ),
        )

    groups = {
        section: dict(entity_field(role.key) for role in ROLES_BY_SECTION.get(section, ()))
        for section in (
            "climate",
            "core",
            "events",
            "sources",
            "security",
            "weather",
            "idle",
            "coffee",
            "stocks",
            "advanced",
        )
    }
    for key, current in widget_sources(values).items():
        groups["sources"][vol.Optional(key, description=suggested(current))] = _entity_selector()
    groups["weather"][
        vol.Optional("room_theme", default=values.get("room_theme", DEFAULTS["room_theme"]))
    ] = selector.SelectSelector(
        selector.SelectSelectorConfig(
            options=list(ROOM_THEMES),
            translation_key="room_theme",
            mode=selector.SelectSelectorMode.DROPDOWN,
        )
    )
    groups["idle"] = {
        vol.Optional(
            "learn_habits", default=values.get("learn_habits", False)
        ): selector.BooleanSelector(),
        vol.Optional(
            "idle_widget", default=values.get("idle_widget", "default")
        ): selector.SelectSelector(
            selector.SelectSelectorConfig(
                options=list(IDLE_WIDGETS),
                translation_key="idle_widget",
                mode=selector.SelectSelectorMode.DROPDOWN,
            )
        ),
        vol.Optional("idle_slides", default=values.get("idle_slides", [])): selector.SelectSelector(
            selector.SelectSelectorConfig(
                options=list(SLIDES),
                multiple=True,
                translation_key="idle_widget",
                mode=selector.SelectSelectorMode.DROPDOWN,
            )
        ),
        **dict([num_field("slide_seconds", 60, 5, 3600, "s")]),
        **groups["idle"],
    }
    security = groups["security"]
    security[vol.Optional("visitor_framing", default=values.get("visitor_framing", "fit"))] = (
        _select(("fit", "left", "center", "right"), custom_value=False)
    )
    for field in REPLAY_FIELDS:
        security[vol.Optional(field, description=suggested(values.get(field, DEFAULTS[field])))] = (
            _text()
        )
    for field in (
        CONF_COFFEE_TRIGGER_STATE,
        CONF_COFFEE_ESPRESSO_STATES,
        CONF_COFFEE_LATTE_STATES,
        CONF_COFFEE_COFFEE_STATES,
    ):
        groups["coffee"][vol.Required(field, default=str(values.get(field, DEFAULTS[field])))] = (
            selector.TextSelector()
        )
    groups["advanced"][
        vol.Optional("firmware_auto_update", default=values.get("firmware_auto_update") is True)
    ] = selector.BooleanSelector()
    for section, field, minimum, maximum, unit, step in (
        ("security", CONF_DOOR_DELAY_MINUTES, *PANEL_TIMINGS[CONF_DOOR_DELAY_MINUTES], 1),
        ("stocks", "stock_gain_threshold", 0, 100, "%", 0.1),
        ("stocks", "stock_loss_threshold", 0, 100, "%", 0.1),
        ("weather", CONF_COLD_THRESHOLD, -50, 50, "°C", 0.1),
        ("weather", CONF_HOT_THRESHOLD, -50, 80, "°C", 0.1),
        ("coffee", CONF_COFFEE_WINDOW_MINUTES, 1, 1440, "min", 1),
        ("advanced", "reading_speed_wpm", 60, 600, "WPM", 1),
        ("advanced", CONF_BONUS_SECONDS, *PANEL_TIMINGS[CONF_BONUS_SECONDS], 1),
        ("advanced", CONF_PUSH_INTERVAL, *PANEL_TIMINGS[CONF_PUSH_INTERVAL], 1),
    ):
        marker, control = num_field(field, DEFAULTS[field], minimum, maximum, unit, step)
        groups[section][marker] = control
    return vol.Schema(
        {
            (
                vol.Optional(section) if section == "sources" else vol.Required(section)
            ): data_entry_flow.section(vol.Schema(controls), {"collapsed": section != "climate"})
            for section, controls in groups.items()
            if controls
        }
    )


def ai_schema(values: Mapping[str, Any]) -> vol.Schema:
    timeout = parse_int(values.get(CONF_AI_TIMEOUT_SECONDS)) or DEFAULTS[CONF_AI_TIMEOUT_SECONDS]
    max_tokens = parse_int(values.get(CONF_AI_MAX_TOKENS)) or DEFAULTS[CONF_AI_MAX_TOKENS]
    try:
        temperature = float(values.get(CONF_AI_TEMPERATURE, DEFAULTS[CONF_AI_TEMPERATURE]))
    except TypeError, ValueError:
        temperature = float(DEFAULTS[CONF_AI_TEMPERATURE])
    json_schema = values.get(CONF_AI_JSON_SCHEMA, DEFAULTS[CONF_AI_JSON_SCHEMA])
    return vol.Schema(
        {
            vol.Optional(
                CONF_AI_BASE_URL, description=suggested(str(values.get(CONF_AI_BASE_URL, "")))
            ): _text(),
            vol.Optional(
                CONF_AI_MODEL, description=suggested(str(values.get(CONF_AI_MODEL, "")))
            ): _text(),
            vol.Optional(CONF_AI_API_KEY): selector.TextSelector(
                selector.TextSelectorConfig(type=selector.TextSelectorType.PASSWORD)
            ),
            vol.Optional(CONF_AI_TIMEOUT_SECONDS, description=suggested(timeout)): _number(
                5, 60, step=1, unit="s"
            ),
            vol.Optional(CONF_AI_TEMPERATURE, description=suggested(temperature)): _number(
                0, 2, step=0.1
            ),
            vol.Optional(
                CONF_AI_MAX_TOKENS, description=suggested(max_tokens)
            ): selector.NumberSelector(
                selector.NumberSelectorConfig(min=0, step=1, mode=selector.NumberSelectorMode.BOX)
            ),
            vol.Optional(
                CONF_AI_THINKING,
                description=suggested(values.get(CONF_AI_THINKING, DEFAULTS[CONF_AI_THINKING])),
            ): selector.SelectSelector(
                selector.SelectSelectorConfig(
                    options=["disabled", "low", "provider"],
                    translation_key="ai_thinking",
                    mode=selector.SelectSelectorMode.DROPDOWN,
                )
            ),
            vol.Optional(
                CONF_AI_JSON_SCHEMA, description=suggested(bool(json_schema))
            ): selector.BooleanSelector(),
            vol.Optional(
                CONF_AI_SYSTEM_PROMPT,
                description=suggested(str(values.get(CONF_AI_SYSTEM_PROMPT, ""))),
            ): selector.TextSelector(selector.TextSelectorConfig(multiline=True)),
        }
    )


def validate_ai_config(values: Mapping[str, Any]) -> dict[str, str]:
    return validate_ai_settings(values)


def rule_schema(values: Mapping[str, Any]) -> vol.Schema:
    merged = dict(RULE_DEFAULTS)
    merged.update(values)
    look_fields: dict[vol.Marker, Any] = {}
    for key in LOOK_KEYS:
        look_fields[vol.Optional(key, description=suggested(merged.get(key)))] = _select(
            LOOK_TOKENS[key]
        )
    return vol.Schema(
        {
            vol.Optional(
                "trigger_type", description=suggested(merged.get("trigger_type", "state"))
            ): _select(TRIGGER_TYPES, custom_value=False),
            vol.Optional("name", description=suggested(merged.get("name", ""))): _text(),
            vol.Optional(
                "enabled", description=suggested(bool(merged.get("enabled", True)))
            ): selector.BooleanSelector(),
            vol.Optional(
                "entity_id", description=suggested(merged.get("entity_id", ""))
            ): _entity_selector(),
            vol.Optional(
                "from_state", description=suggested(merged.get("from_state", ""))
            ): _text(),
            vol.Optional("to_state", description=suggested(merged.get("to_state", ""))): _text(),
            vol.Optional(
                "threshold_op", description=suggested(merged.get("threshold_op", "none"))
            ): _select(THRESHOLD_OPS, custom_value=False),
            vol.Optional(
                "threshold_value", description=suggested(merged.get("threshold_value", ""))
            ): _text(),
            vol.Optional(
                "event_type", description=suggested(merged.get("event_type", ""))
            ): _text(),
            vol.Optional(
                "event_data",
                description=suggested(format_event_data(merged.get("event_data"))),
            ): _text(),
            vol.Optional(
                "condition_entity", description=suggested(merged.get("condition_entity", ""))
            ): _entity_selector(),
            vol.Optional(
                "condition_op", description=suggested(merged.get("condition_op", "none"))
            ): _select(CONDITION_OPS, custom_value=False),
            vol.Optional(
                "condition_value", description=suggested(merged.get("condition_value", ""))
            ): _text(),
            vol.Optional(
                "emotion", description=suggested(merged.get("emotion", "neutral"))
            ): _select(EMOTIONS),
            vol.Optional("action", description=suggested(merged.get("action", "auto"))): _select(
                ACTIONS
            ),
            vol.Optional("animation", description=suggested(merged.get("animation", ""))): _select(
                ACTIONS
            ),
            vol.Optional("intensity", description=suggested(merged.get("intensity", 50))): _number(
                0, 100, step=1
            ),
            **look_fields,
            vol.Optional("priority", description=suggested(merged.get("priority", 100))): _number(
                0, 1000, step=1
            ),
            vol.Optional(
                "duration_ms", description=suggested(merged.get("duration_ms", 0))
            ): _number(0, 600000, step=1, unit="ms"),
            vol.Optional(
                "cooldown_ms", description=suggested(merged.get("cooldown_ms", 0))
            ): _number(0, 600000, step=1, unit="ms"),
        }
    )


def rule_select_schema(rules: Sequence[Mapping[str, Any]]) -> vol.Schema:
    options: list[selector.SelectOptionDict] = [
        {
            "value": str(rule.get("id", "")),
            "label": f"{rule.get('name') or rule.get('id')} ({rule.get('id')})",
        }
        for rule in rules
    ]
    return vol.Schema(
        {
            vol.Required("rule_id"): selector.SelectSelector(
                selector.SelectSelectorConfig(
                    options=options,
                    mode=selector.SelectSelectorMode.DROPDOWN,
                )
            )
        }
    )


def rule_input_defaults() -> dict[str, Any]:
    return {field: copy.deepcopy(RULE_DEFAULTS[field]) for field in RULE_FIELDS}


def widget_slot_schema(values: Mapping[str, Any], slot: int) -> vol.Schema:
    fields: dict[vol.Marker, Any] = {}
    for prefix in ("", "second_") if slot in (5, 7) else ("",):
        enabled = prefix + "enabled"
        fields[vol.Optional(enabled, description=suggested(bool(values.get(enabled, True))))] = (
            selector.BooleanSelector()
        )
        if not prefix:
            fields[
                vol.Optional("type", description=suggested(str(values.get("type", "sensor"))))
            ] = selector.SelectSelector(
                selector.SelectSelectorConfig(
                    options=list(slot_types(slot)),
                    translation_key="widget_type",
                    mode=selector.SelectSelectorMode.DROPDOWN,
                )
            )
        for key, control in (
            ("entity_id", _entity_selector()),
            ("label", _text()),
            ("unit", _text()),
            ("icon", _select(ICONS, custom_value=True)),
            ("alert_entity", _entity_selector()),
            ("text", _text()),
        ):
            if prefix and key == "text":
                continue
            name = prefix + key
            fields[vol.Optional(name, description=suggested(str(values.get(name, ""))))] = control
    return vol.Schema(fields)


def flatten_sections(user_input: Mapping[str, Any]) -> dict[str, Any]:
    flat: dict[str, Any] = {}
    for key, value in user_input.items():
        if isinstance(value, Mapping):
            flat.update({role.key: "" for role in ROLES_BY_SECTION.get(key, ())})
            flat.update(value)
        else:
            flat[key] = value
    return flat


def clean_panel(user_input: Mapping[str, Any]) -> dict[str, Any]:
    return {
        CONF_HOST: str(user_input.get(CONF_HOST, "")).strip().lower(),
        CONF_PORT: int(parse_int(user_input.get(CONF_PORT)) or 0),
        CONF_API_KEY: str(user_input.get(CONF_API_KEY, "")).strip(),
    }


def clean_entities(user_input: Mapping[str, Any]) -> dict[str, Any]:
    cleaned: dict[str, Any] = {}
    for field in ENTITY_FIELDS:
        cleaned[field] = str(user_input.get(field) or "").strip()
    for field in REPLAY_FIELDS:
        cleaned[field] = str(user_input.get(field) or DEFAULTS[field]).strip()
    cleaned["firmware_auto_update"] = user_input.get("firmware_auto_update") is True
    cleaned["learn_habits"] = user_input.get("learn_habits") is True
    cleaned["idle_widget"] = user_input.get("idle_widget", "default")
    cleaned["idle_slides"] = user_input.get("idle_slides", [])
    cleaned["slide_seconds"] = parse_int(user_input.get("slide_seconds")) or 60
    cleaned["room_theme"] = user_input.get("room_theme", DEFAULTS["room_theme"])
    cleaned["visitor_framing"] = user_input.get("visitor_framing", "fit")
    cleaned[CONF_COFFEE_TRIGGER_STATE] = (
        str(
            user_input.get(CONF_COFFEE_TRIGGER_STATE) or DEFAULTS[CONF_COFFEE_TRIGGER_STATE]
        ).strip()
        or "on"
    )
    for field in (
        CONF_COFFEE_ESPRESSO_STATES,
        CONF_COFFEE_LATTE_STATES,
        CONF_COFFEE_COFFEE_STATES,
    ):
        cleaned[field] = str(user_input.get(field) or DEFAULTS[field]).strip() or DEFAULTS[field]
    for field in (
        "reading_speed_wpm",
        CONF_BONUS_SECONDS,
        CONF_COFFEE_WINDOW_MINUTES,
        CONF_DOOR_DELAY_MINUTES,
        CONF_PUSH_INTERVAL,
    ):
        cleaned[field] = parse_int(user_input.get(field))
        if cleaned[field] is None:
            cleaned[field] = DEFAULTS[field]
    for field in THRESHOLD_FIELDS:
        raw = user_input.get(field, DEFAULTS[field])
        try:
            cleaned[field] = float(raw)
        except TypeError, ValueError:
            cleaned[field] = DEFAULTS[field]
    for field in (CONF_AI_BASE_URL, CONF_AI_MODEL, CONF_AI_API_KEY):
        cleaned[field] = str(user_input.get(field) or "").strip()
    cleaned[CONF_AI_SYSTEM_PROMPT] = str(user_input.get(CONF_AI_SYSTEM_PROMPT) or "").strip()
    timeout = parse_int(user_input.get(CONF_AI_TIMEOUT_SECONDS))
    cleaned[CONF_AI_TIMEOUT_SECONDS] = (
        timeout if timeout is not None else DEFAULTS[CONF_AI_TIMEOUT_SECONDS]
    )
    raw_temperature = user_input.get(CONF_AI_TEMPERATURE)
    try:
        temperature = (
            float(raw_temperature)
            if raw_temperature is not None and not isinstance(raw_temperature, bool)
            else float(DEFAULTS[CONF_AI_TEMPERATURE])
        )
    except TypeError, ValueError:
        temperature = float(DEFAULTS[CONF_AI_TEMPERATURE])
    if not 0.0 <= temperature <= 2.0:
        temperature = float(DEFAULTS[CONF_AI_TEMPERATURE])
    cleaned[CONF_AI_TEMPERATURE] = temperature
    max_tokens = parse_int(user_input.get(CONF_AI_MAX_TOKENS))
    cleaned[CONF_AI_MAX_TOKENS] = (
        max_tokens if max_tokens is not None and max_tokens >= 0 else DEFAULTS[CONF_AI_MAX_TOKENS]
    )
    cleaned[CONF_AI_THINKING] = user_input.get(CONF_AI_THINKING, DEFAULTS[CONF_AI_THINKING])
    raw_json_schema = user_input.get(CONF_AI_JSON_SCHEMA)
    cleaned[CONF_AI_JSON_SCHEMA] = (
        raw_json_schema
        if isinstance(raw_json_schema, bool)
        else bool(DEFAULTS[CONF_AI_JSON_SCHEMA])
    )
    raw_rules = user_input.get(CONF_REACTION_RULES)
    cleaned[CONF_REACTION_RULES] = (
        [copy.deepcopy(rule) for rule in raw_rules if isinstance(rule, Mapping)]
        if isinstance(raw_rules, list)
        else []
    )
    cleaned[CONF_PANEL_WIDGETS] = clean_widgets_settings(user_input)
    return cleaned
