from __future__ import annotations

from homeassistant.const import Platform

from .protocol import (
    DEFAULTS,
    ENTITY_FIELDS,
    ENTITY_ROLES,
    ROLES_BY_SECTION,
    STOCK_FIELDS,
    normalize_config,
)

DOMAIN = "esp_cat"
NAME = "ESP Cat Panel"
VERSION = "2.25.2"
CONFIG_ENTRY_VERSION = 2

PLATFORMS: list[Platform] = [
    Platform.BINARY_SENSOR,
    Platform.BUTTON,
    Platform.NUMBER,
    Platform.SENSOR,
    Platform.UPDATE,
]
MANUFACTURER = "esp-cat"
MODEL = "ESP Cat Panel"

CONF_HOST = "host"
CONF_PORT = "port"
CONF_API_KEY = "api_key"
CONF_PUSH_INTERVAL = "push_interval"
CONF_MEETING_ENTITY = "meeting_entity"
CONF_COFFEE_ENTITY = "coffee_entity"
CONF_COFFEE_PROGRAM_ENTITY = "coffee_program_entity"
CONF_COFFEE_TRIGGER_STATE = "coffee_trigger_state"
CONF_BONUS_SECONDS = "bonus_seconds"
CONF_COFFEE_WINDOW_MINUTES = "coffee_window_minutes"
CONF_COFFEE_ESPRESSO_STATES = "coffee_espresso_states"
CONF_COFFEE_LATTE_STATES = "coffee_latte_states"
CONF_COFFEE_COFFEE_STATES = "coffee_coffee_states"
CONF_DOOR_ENTITY = "door_entity"
CONF_DOOR_DELAY_MINUTES = "door_delay_minutes"
CONF_GUARD_ENTITY = "guard_entity"
CONF_TEMPERATURE_ENTITY = "temperature_entity"
CONF_COLD_TEMPERATURE_ENTITY = "cold_temperature_entity"
CONF_HUMIDITY_ENTITY = "humidity_entity"
CONF_SUN_ENTITY = "sun_entity"
CONF_WAN_DOWN_ENTITY = "wan_down_entity"
CONF_WAN_UP_ENTITY = "wan_up_entity"
CONF_RAIN_ENTITY = "rain_entity"
CONF_PARCEL_ENTITY = "parcel_entity"
CONF_COLD_THRESHOLD = "cold_threshold"
CONF_HOT_THRESHOLD = "hot_threshold"
CONF_AI_BASE_URL = "ai_base_url"
CONF_AI_MODEL = "ai_model"
CONF_AI_API_KEY = "ai_api_key"
CONF_AI_TIMEOUT_SECONDS = "ai_timeout_seconds"
CONF_AI_SYSTEM_PROMPT = "ai_system_prompt"
CONF_AI_TEMPERATURE = "ai_temperature"
CONF_AI_MAX_TOKENS = "ai_max_tokens"
CONF_AI_JSON_SCHEMA = "ai_json_schema"
CONF_REACTION_RULES = "reaction_rules"
CONF_PANEL_WIDGETS = "panel_widgets"

PANEL_FIELDS = (CONF_HOST, CONF_PORT, CONF_API_KEY, CONF_PUSH_INTERVAL)
MIN_PUSH_INTERVAL = 2
MAX_PUSH_INTERVAL = 300
PANEL_TIMINGS = {
    CONF_PUSH_INTERVAL: (MIN_PUSH_INTERVAL, MAX_PUSH_INTERVAL, "s"),
    CONF_DOOR_DELAY_MINUTES: (0, 1440, "min"),
    CONF_BONUS_SECONDS: (1, 900, "s"),
}

THRESHOLD_FIELDS = (
    CONF_COLD_THRESHOLD,
    CONF_HOT_THRESHOLD,
    "stock_gain_threshold",
    "stock_loss_threshold",
)
AI_FIELDS = (
    CONF_AI_BASE_URL,
    CONF_AI_MODEL,
    CONF_AI_API_KEY,
    CONF_AI_TIMEOUT_SECONDS,
    CONF_AI_SYSTEM_PROMPT,
    CONF_AI_TEMPERATURE,
    CONF_AI_MAX_TOKENS,
    CONF_AI_JSON_SCHEMA,
)


LISTEN_ENTITY_KEYS = ENTITY_FIELDS

DEFAULT_HOST = DEFAULTS[CONF_HOST]
DEFAULT_PORT = DEFAULTS[CONF_PORT]
DEFAULT_PUSH_INTERVAL = DEFAULTS[CONF_PUSH_INTERVAL]

SERVICE_FETCH_LOGS = "fetch_logs"
SERVICE_FETCH_DEBUG = "fetch_debug"
SERVICE_REACT = "react"
SERVICE_PERSONALITY = "personality"
ATTR_LEVEL = "level"
ATTR_ENTRY_ID = "entry_id"
ATTR_REACTION = "reaction"
ATTR_EMOTION = "emotion"
ATTR_ACTION = "action"
ATTR_ANIMATION = "animation"
ATTR_INTENSITY = "intensity"
ATTR_HAT = "hat"
ATTR_GLASSES = "glasses"
ATTR_MOUTH_ITEM = "mouth_item"
ATTR_FUR = "fur"
ATTR_BUILD = "build"
ATTR_TAIL = "tail"
ATTR_PRIORITY = "priority"
ATTR_DURATION_MS = "duration_ms"
ATTR_COOLDOWN_MS = "cooldown_ms"
ATTR_ENTITIES = "entities"
ATTR_CONTEXT = "context"
ATTR_BASE_URL = "base_url"
ATTR_MODEL = "model"
ATTR_API_KEY = "api_key"
ATTR_PREVIEW = "preview"
ATTR_FALLBACK = "fallback"
ATTR_INPUT = "input"
ATTR_RESET = "reset"
ATTR_SECTION = "section"
LOG_LEVELS = ("debug", "info", "warn", "error")
DEBUG_SECTIONS = ("identity", "runtime", "display", "reactions", "network", "all")

TIMER_STORE_VERSION = 1
PUSH_TIMEOUT_SECONDS = 3
LOG_TIMEOUT_SECONDS = 5
RETRY_DELAYS: tuple[float, ...] = (0.35, 1.0)

__all__ = [
    "AI_FIELDS",
    "ATTR_ACTION",
    "ATTR_ANIMATION",
    "ATTR_API_KEY",
    "ATTR_BASE_URL",
    "ATTR_BUILD",
    "ATTR_CONTEXT",
    "ATTR_COOLDOWN_MS",
    "ATTR_DURATION_MS",
    "ATTR_EMOTION",
    "ATTR_ENTITIES",
    "ATTR_ENTRY_ID",
    "ATTR_FALLBACK",
    "ATTR_FUR",
    "ATTR_GLASSES",
    "ATTR_HAT",
    "ATTR_INPUT",
    "ATTR_INTENSITY",
    "ATTR_LEVEL",
    "ATTR_MODEL",
    "ATTR_MOUTH_ITEM",
    "ATTR_PREVIEW",
    "ATTR_PRIORITY",
    "ATTR_REACTION",
    "ATTR_RESET",
    "ATTR_SECTION",
    "ATTR_TAIL",
    "CONFIG_ENTRY_VERSION",
    "CONF_AI_API_KEY",
    "CONF_AI_BASE_URL",
    "CONF_AI_JSON_SCHEMA",
    "CONF_AI_MAX_TOKENS",
    "CONF_AI_MODEL",
    "CONF_AI_SYSTEM_PROMPT",
    "CONF_AI_TEMPERATURE",
    "CONF_AI_TIMEOUT_SECONDS",
    "CONF_API_KEY",
    "CONF_BONUS_SECONDS",
    "CONF_COFFEE_COFFEE_STATES",
    "CONF_COFFEE_ENTITY",
    "CONF_COFFEE_ESPRESSO_STATES",
    "CONF_COFFEE_LATTE_STATES",
    "CONF_COFFEE_PROGRAM_ENTITY",
    "CONF_COFFEE_TRIGGER_STATE",
    "CONF_COFFEE_WINDOW_MINUTES",
    "CONF_COLD_TEMPERATURE_ENTITY",
    "CONF_COLD_THRESHOLD",
    "CONF_DOOR_DELAY_MINUTES",
    "CONF_DOOR_ENTITY",
    "CONF_GUARD_ENTITY",
    "CONF_HOST",
    "CONF_HOT_THRESHOLD",
    "CONF_HUMIDITY_ENTITY",
    "CONF_MEETING_ENTITY",
    "CONF_PANEL_WIDGETS",
    "CONF_PARCEL_ENTITY",
    "CONF_PORT",
    "CONF_PUSH_INTERVAL",
    "CONF_RAIN_ENTITY",
    "CONF_REACTION_RULES",
    "CONF_SUN_ENTITY",
    "CONF_TEMPERATURE_ENTITY",
    "CONF_WAN_DOWN_ENTITY",
    "CONF_WAN_UP_ENTITY",
    "DEBUG_SECTIONS",
    "DEFAULTS",
    "DOMAIN",
    "ENTITY_FIELDS",
    "ENTITY_ROLES",
    "LISTEN_ENTITY_KEYS",
    "LOG_LEVELS",
    "LOG_TIMEOUT_SECONDS",
    "MANUFACTURER",
    "MAX_PUSH_INTERVAL",
    "MIN_PUSH_INTERVAL",
    "MODEL",
    "NAME",
    "PANEL_FIELDS",
    "PANEL_TIMINGS",
    "PLATFORMS",
    "PUSH_TIMEOUT_SECONDS",
    "RETRY_DELAYS",
    "ROLES_BY_SECTION",
    "SERVICE_FETCH_DEBUG",
    "SERVICE_FETCH_LOGS",
    "SERVICE_PERSONALITY",
    "SERVICE_REACT",
    "STOCK_FIELDS",
    "THRESHOLD_FIELDS",
    "TIMER_STORE_VERSION",
    "VERSION",
    "normalize_config",
]
