from __future__ import annotations

import re
from collections.abc import Mapping, Sequence
from datetime import UTC, datetime
from typing import TYPE_CHECKING, Any, Final

if TYPE_CHECKING or __package__:
    from .protocol import TRUTHY_STATES, parse_float, truthy
else:
    from protocol import TRUTHY_STATES, parse_float, truthy

SLOT_COUNT: Final = 9
LEGACY_SLOT_COUNT: Final = 4
LEGACY_SENSOR_OFFSET: Final = 5
MAX_LABEL_LEN: Final = 8
MAX_ROOM_TEXT_LEN: Final = 12
MAX_UNIT_LEN: Final = 12
MAX_VALUE: Final = 99999.99
MAX_SEGMENT_BYTES: Final = 512
WIDGET_TYPES: Final = ("clock", "calendar", "room_status", "pet", "meeting", "sensor")
DEFAULT_SLOT_TYPES: Final = WIDGET_TYPES + ("sensor",) * 3
SLOT_REGIONS: Final = ("top", "top", "top", "main", "main", "bottom", "bottom", "bottom", "bottom")
SLOT_POSITIONS: Final = (
    "top-left",
    "top-center",
    "top-right",
    "main-left",
    "main-right",
    *("bottom-left",) * 2,
    *("bottom-right",) * 2,
)
ROOM_STATUS_ONLINE: Final = "ONLINE"
ROOM_STATUS_OFFLINE: Final = "OFFLINE"
ICONS: Final = (
    "thermo",
    "drop",
    "down",
    "up",
    "power",
    "co2",
    "window",
    "wind",
    "sun",
    "bolt",
    "generic",
)
UNITS: Final = (
    "C",
    "pct",
    "ppm",
    "W",
    "kW",
    "mbit",
    "kmh",
    "hpa",
    "lux",
    "generic",
    "none",
)
DEFAULT_ICONS: Final = ("thermo", "drop", "down", "up")
DEFAULT_UNITS: Final = ("C", "pct", "mbit", "mbit")
FALLBACK_ENTITIES: Final = (
    "temperature_entity",
    "humidity_entity",
    "wan_down_entity",
    "wan_up_entity",
)
SENSOR_FIELDS: Final = ("entity_id", "label", "unit", "icon", "alert_entity")
SLOT_FIELDS: Final = (
    "enabled",
    "type",
    "entity_id",
    "label",
    "unit",
    "icon",
    "alert_entity",
    "text",
)
WIDGET_FIELDS: Final = tuple(
    f"widget_{slot}_{field}" for slot in range(LEGACY_SLOT_COUNT) for field in SENSOR_FIELDS
)
DEFAULT_WIDGETS: Final[tuple[dict[str, str], ...]] = tuple(
    {
        "entity_id": "",
        "label": "",
        "unit": "",
        "icon": icon,
        "alert_entity": "",
    }
    for icon in DEFAULT_ICONS
)
UNIT_ALIASES: Final[dict[str, str]] = {
    "c": "C",
    "°c": "C",
    "℃": "C",
    "degc": "C",
    "celsius": "C",
    "pct": "pct",
    "%": "pct",
    "percent": "pct",
    "ppm": "ppm",
    "w": "W",
    "watt": "W",
    "watts": "W",
    "kw": "kW",
    "kilowatt": "kW",
    "kilowatts": "kW",
    "mbit": "mbit",
    "mbit/s": "mbit",
    "mbps": "mbit",
    "kmh": "kmh",
    "km/h": "kmh",
    "hpa": "hpa",
    "lux": "lux",
    "lx": "lux",
    "generic": "generic",
    "none": "none",
}
ICON_ALIASES: Final[dict[str, str]] = {
    "thermo": "thermo",
    "thermometer": "thermo",
    "temperature": "thermo",
    "temp": "thermo",
    "drop": "drop",
    "droplet": "drop",
    "humidity": "drop",
    "water": "drop",
    "down": "down",
    "arrow_down": "down",
    "download": "down",
    "wan_down": "down",
    "up": "up",
    "arrow_up": "up",
    "upload": "up",
    "wan_up": "up",
    "power": "power",
    "plug": "power",
    "energy": "power",
    "electric": "power",
    "co2": "co2",
    "co₂": "co2",
    "carbon": "co2",
    "carbon_dioxide": "co2",
    "window": "window",
    "window_open": "window",
    "open_window": "window",
    "wind": "wind",
    "air": "wind",
    "fan": "wind",
    "sun": "sun",
    "solar": "sun",
    "light": "sun",
    "bolt": "bolt",
    "lightning": "bolt",
    "generic": "generic",
    "default": "generic",
}
ENTITY_ID_RE: Final = re.compile(r"^[a-z_]+\.[a-z0-9_]+$")
LABEL_RE: Final = re.compile(r"[A-Z0-9_]{1,8}")
UNIT_SAFE_RE: Final = re.compile(r"[A-Za-z0-9._-]{1,12}")
ROOM_TEXT_RE: Final = re.compile(r"[A-Z0-9_.-]{1,12}")
SEGMENT_CHARS_RE: Final = re.compile(r"[A-Za-z0-9=:,._+-]+")
_UNIT_STRIP_RE: Final = re.compile(r"[^A-Za-z0-9._-]+")
_LABEL_STRIP_RE: Final = re.compile(r"[^A-Z0-9]+")
_ROOM_STRIP_RE: Final = re.compile(r"[^A-Z0-9_.-]+")


def widget_key(slot: int, field: str) -> str:
    return f"widget_{slot}_{field}"


def panel_widget_key(slot: int, field: str) -> str:
    return f"panel_widget_{slot}_{field}"


AREAS: Final = (0, 1, 2, 3, 4, 5, 7)
AREA_DEFAULTS: Final = (
    "clock",
    "weather",
    "wifi_rssi",
    "pet",
    "meeting",
    "climate",
    "",
    "internet",
)
SECOND_FIELDS: Final = ("enabled", "entity_id", "label", "unit", "icon", "alert_entity")


def slot_types(slot: int) -> tuple[str, ...]:
    if slot not in AREAS:
        return WIDGET_TYPES
    default = AREA_DEFAULTS[slot]
    choices = (*WIDGET_TYPES, "weather", "wifi_rssi", "entity_state", "climate", "internet")
    return (default, *(item for item in choices if item != default))


def default_profile() -> dict[str, dict[str, Any]]:
    profile: dict[str, dict[str, Any]] = {}
    for slot in range(SLOT_COUNT):
        slot_type = DEFAULT_SLOT_TYPES[slot]
        if slot >= LEGACY_SENSOR_OFFSET:
            icon = DEFAULT_ICONS[slot - LEGACY_SENSOR_OFFSET]
        elif slot_type == "sensor":
            icon = "generic"
        else:
            icon = ""
        profile[str(slot)] = {
            "enabled": True,
            "type": slot_type,
            "entity_id": "",
            "label": "",
            "unit": "",
            "icon": icon,
            "alert_entity": "",
            "text": "",
        }
    return profile


def default_widget_config() -> dict[str, dict[str, Any]]:
    return default_profile()


def normalize_icon(value: object) -> str:
    text = str(value or "").strip().lower()
    if not text:
        return ""
    return ICON_ALIASES.get(text, text)


def normalize_unit(value: object) -> str:
    text = str(value or "").strip()
    if not text:
        return ""
    alias = UNIT_ALIASES.get(text.lower())
    if alias is not None:
        return alias
    if "°" in text:
        text = text.replace("°", "")
    safe = _UNIT_STRIP_RE.sub("", text)
    if not safe:
        return "generic"
    return safe[:MAX_UNIT_LEN]


def clean_label(value: object) -> str:
    text = _LABEL_STRIP_RE.sub("_", str(value or "").strip().upper()).strip("_")
    return text[:MAX_LABEL_LEN].strip("_")


def clean_room_status_text(value: object) -> str:
    text = _ROOM_STRIP_RE.sub("_", str(value or "").strip().upper()).strip("_")
    return text[:MAX_ROOM_TEXT_LEN].strip("_")


def _bool(value: object, default: bool) -> bool:
    if isinstance(value, bool):
        return value
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return value == 1
    if isinstance(value, str):
        text = value.strip().lower()
        if text in ("1", "true", "yes", "on", "enabled"):
            return True
        if text in ("0", "false", "no", "off", "disabled"):
            return False
    return default


def _valid_bool(value: object) -> bool:
    if isinstance(value, bool):
        return True
    if isinstance(value, str):
        return value.strip().lower() in {
            "1",
            "0",
            "true",
            "false",
            "yes",
            "no",
            "on",
            "off",
            "enabled",
            "disabled",
        }
    return False


def _nested_widgets(config: Mapping[str, object]) -> dict[int, Mapping[str, object]]:
    source = config.get("panel_widgets")
    slots: dict[int, Mapping[str, object]] = {}
    if isinstance(source, Mapping):
        for raw_key, value in source.items():
            key = str(raw_key).strip()
            if isinstance(value, Mapping) and len(key) == 1 and key.isdecimal():
                slot = int(key)
                if 0 <= slot < SLOT_COUNT:
                    slots[slot] = value
    elif isinstance(source, Sequence) and not isinstance(source, (str, bytes, bytearray)):
        for slot, value in enumerate(source):
            if slot >= SLOT_COUNT:
                break
            if isinstance(value, Mapping):
                slots[slot] = value
    return slots


def _slot_input(
    config: Mapping[str, object],
    nested: Mapping[int, Mapping[str, object]],
    slot: int,
) -> dict[str, Any]:
    raw = dict(nested.get(slot, {}))
    if slot >= LEGACY_SENSOR_OFFSET:
        legacy_slot = slot - LEGACY_SENSOR_OFFSET
        if legacy_slot < LEGACY_SLOT_COUNT:
            for field in SENSOR_FIELDS:
                if field not in raw:
                    legacy_key = widget_key(legacy_slot, field)
                    if legacy_key in config:
                        raw[field] = config.get(legacy_key)
    return raw


def clean_widgets_settings(config: Mapping[str, object]) -> dict[str, dict[str, Any]]:
    nested = _nested_widgets(config)
    base_profile = default_profile()
    cleaned: dict[str, dict[str, Any]] = {}
    for slot in range(SLOT_COUNT):
        raw = _slot_input(config, nested, slot)
        base = base_profile[str(slot)]
        raw_type = str(raw.get("type") or "").strip().lower()
        slot_type = raw_type if raw_type in slot_types(slot) else str(base["type"])
        if slot >= LEGACY_SENSOR_OFFSET:
            default_icon = DEFAULT_ICONS[slot - LEGACY_SENSOR_OFFSET]
        else:
            default_icon = "generic" if slot_type == "sensor" else ""
        icon = normalize_icon(raw.get("icon"))
        if icon not in ICONS:
            icon = default_icon
        entity_id = str(raw.get("entity_id") or "").strip()
        if entity_id and not ENTITY_ID_RE.fullmatch(entity_id):
            entity_id = ""
        alert_entity = str(raw.get("alert_entity") or "").strip()
        if alert_entity and not ENTITY_ID_RE.fullmatch(alert_entity):
            alert_entity = ""
        cleaned[str(slot)] = {
            "enabled": _bool(raw.get("enabled"), True),
            "type": slot_type,
            "entity_id": entity_id,
            "label": clean_label(raw.get("label")),
            "unit": normalize_unit(raw.get("unit")),
            "icon": icon,
            "alert_entity": alert_entity,
            "text": clean_room_status_text(raw.get("text")),
        }
    return cleaned


def validate_widget_slot(values: Mapping[str, object], slot: int) -> dict[str, str]:
    errors: dict[str, str] = {}
    raw_enabled = values.get("enabled")
    if raw_enabled is not None and not _valid_bool(raw_enabled):
        errors["enabled"] = "invalid_widget_enabled"
    raw_type = values.get("type")
    if raw_type is not None and (
        not isinstance(raw_type, str) or raw_type.strip().lower() not in slot_types(slot)
    ):
        errors["type"] = "invalid_widget_type"
    for field in ("entity_id", "alert_entity"):
        raw = values.get(field)
        if raw is None:
            continue
        if not isinstance(raw, str):
            errors[field] = "invalid_entity"
            continue
        text = raw.strip()
        if text and not ENTITY_ID_RE.fullmatch(text):
            errors[field] = "invalid_entity"
    raw_label = values.get("label")
    if raw_label is not None:
        if not isinstance(raw_label, str):
            errors["label"] = "invalid_label"
        else:
            text = raw_label.strip()
            if text and not LABEL_RE.fullmatch(text):
                errors["label"] = "invalid_label"
    raw_unit = values.get("unit")
    if raw_unit is not None:
        if not isinstance(raw_unit, str):
            errors["unit"] = "invalid_unit"
        else:
            text = raw_unit.strip()
            if text and text.lower() not in UNIT_ALIASES and not UNIT_SAFE_RE.fullmatch(text):
                errors["unit"] = "invalid_unit"
    raw_icon = values.get("icon")
    if raw_icon is not None:
        if not isinstance(raw_icon, str):
            errors["icon"] = "invalid_icon"
        else:
            text = raw_icon.strip()
            if text and normalize_icon(text) not in ICONS:
                errors["icon"] = "invalid_icon"
    raw_text = values.get("text")
    if raw_text is not None:
        if not isinstance(raw_text, str):
            errors["text"] = "invalid_widget_text"
        else:
            text = raw_text.strip()
            if raw_type == "weather":
                text = text.upper().replace(" ", "_")
            if text and not ROOM_TEXT_RE.fullmatch(text):
                errors["text"] = "invalid_widget_text"
    return errors


def validate_widgets_settings(config: Mapping[str, object]) -> dict[str, str]:
    errors: dict[str, str] = {}
    nested = _nested_widgets(config)
    uses_nested = "panel_widgets" in config
    for slot in range(SLOT_COUNT):
        raw = _slot_input(config, nested, slot)
        for field, error in validate_widget_slot(raw, slot).items():
            if uses_nested:
                key = panel_widget_key(slot, field)
            else:
                legacy_slot = slot - LEGACY_SENSOR_OFFSET
                if (
                    0 <= legacy_slot < LEGACY_SLOT_COUNT
                    and field in SENSOR_FIELDS
                    and widget_key(legacy_slot, field) in config
                ):
                    key = widget_key(legacy_slot, field)
                else:
                    key = panel_widget_key(slot, field)
            errors[key] = error
    return errors


def _entry(snapshot: Mapping[str, object], entity_id: str) -> object:
    if not entity_id:
        return None
    return snapshot.get(entity_id)


def _state(entry: object) -> object:
    if isinstance(entry, Mapping):
        return entry.get("state", entry.get("value"))
    return entry


def _attributes(entry: object) -> Mapping[str, object]:
    if isinstance(entry, Mapping):
        attrs = entry.get("attributes")
        if isinstance(attrs, Mapping):
            return attrs
    return {}


def format_value(state: object) -> str:
    number = parse_float(state)
    if number is None:
        return "-"
    text = f"{number:.2f}".rstrip("0").rstrip(".")
    if text in ("", "-0"):
        text = "0"
    if abs(float(text)) > MAX_VALUE:
        return "-"
    return text


def _sensor_payload(
    slot: int,
    item: Mapping[str, object],
    config: Mapping[str, object],
    snapshot: Mapping[str, object],
) -> str:
    entity = str(item.get("entity_id") or "")
    if not entity and slot >= LEGACY_SENSOR_OFFSET:
        entity = str(config.get(FALLBACK_ENTITIES[slot - LEGACY_SENSOR_OFFSET]) or "").strip()
    entry = _entry(snapshot, entity)
    value = format_value(_state(entry))
    unit = str(item.get("unit") or "")
    if not unit:
        attr_unit = _attributes(entry).get("unit_of_measurement")
        unit = normalize_unit(attr_unit) if attr_unit is not None else ""
        if not unit:
            unit = (
                DEFAULT_UNITS[slot - LEGACY_SENSOR_OFFSET]
                if slot >= LEGACY_SENSOR_OFFSET
                else "generic"
            )
    icon = str(item.get("icon") or "")
    if icon not in ICONS:
        icon = (
            DEFAULT_ICONS[slot - LEGACY_SENSOR_OFFSET]
            if slot >= LEGACY_SENSOR_OFFSET
            else "generic"
        )
    label = clean_label(item.get("label"))
    alert_entity = str(item.get("alert_entity") or "")
    alert = "1" if alert_entity and truthy(_state(_entry(snapshot, alert_entity))) else "0"
    return f"{value}:{unit}:{icon}:{label}:{alert}"


def _weather_payload(
    item: Mapping[str, object], snapshot: Mapping[str, object], weather: str
) -> str:
    entry = _entry(snapshot, str(item["entity_id"] or weather))
    attrs = _attributes(entry)
    state = _state(entry)
    temperature = parse_float(state)
    condition = state
    if temperature is None:
        if str(state).lower() not in {"unavailable", "unknown", "none"}:
            temperature = parse_float(attrs.get("temperature"))
    else:
        condition = _state(_entry(snapshot, weather))
    unit = attrs.get("temperature_unit", attrs.get("unit_of_measurement"))
    if temperature is not None and unit == "°F":
        temperature = (temperature - 32) / 1.8
    value = (
        str(round(temperature)) if temperature is not None and -99 <= temperature <= 99 else "--"
    )
    icon = {
        "sunny": "S",
        "clear-night": "M",
        "partlycloudy": "P",
        "cloudy": "C",
        "rainy": "R",
        "pouring": "R",
        "snowy": "N",
        "snowy-rainy": "N",
        "fog": "F",
        "lightning": "L",
        "lightning-rainy": "L",
    }.get(str(condition).strip().lower(), "T")
    city = clean_room_status_text(item["text"])[:9].rstrip("_")
    return f"WX{icon}{value}_{city}".rstrip("_")


def _room_status_payload(item: Mapping[str, object], snapshot: Mapping[str, object]) -> str:
    token = str(item.get("text") or "") or clean_room_status_text(item.get("label"))
    if not token:
        entity = str(item.get("entity_id") or "")
        entry = _entry(snapshot, entity)
        state = _state(entry)
        if entry is not None and state is not None:
            raw = str(state).strip().lower()
            if raw and raw not in ("unknown", "unavailable"):
                token = ROOM_STATUS_ONLINE if truthy(state) else ROOM_STATUS_OFFLINE
    cleaned = clean_room_status_text(token)
    return cleaned or "-"


def _caps_limits(
    caps: Mapping[str, object] | None,
) -> tuple[set[int] | None, set[str] | None, int]:
    if not isinstance(caps, Mapping):
        return None, None, MAX_SEGMENT_BYTES
    allowed_slots: set[int] | None = None
    raw_slots = caps.get("widget_slots")
    if isinstance(raw_slots, (list, tuple)) and raw_slots:
        parsed_slots = {
            value
            for value in raw_slots
            if isinstance(value, int) and not isinstance(value, bool) and 0 <= value < SLOT_COUNT
        }
        if parsed_slots:
            allowed_slots = parsed_slots
    allowed_types: set[str] | None = None
    raw_types = caps.get("widget_types")
    if isinstance(raw_types, (list, tuple)) and raw_types:
        parsed_types = {
            str(value).strip().lower()
            for value in raw_types
            if str(value).strip().lower() in WIDGET_TYPES
        }
        if parsed_types:
            allowed_types = parsed_types
    raw_max = caps.get("max_widget_bytes", MAX_SEGMENT_BYTES)
    if isinstance(raw_max, int) and not isinstance(raw_max, bool):
        max_bytes = max(1, min(MAX_SEGMENT_BYTES, raw_max))
    else:
        max_bytes = MAX_SEGMENT_BYTES
    return allowed_slots, allowed_types, max_bytes


def _bounded_segment(segment: str, max_bytes: int) -> str:
    if not segment or not segment.isascii():
        return ""
    encoded = segment.encode("ascii")
    if len(encoded) > min(max_bytes, MAX_SEGMENT_BYTES):
        return ""
    if not SEGMENT_CHARS_RE.fullmatch(segment):
        return ""
    seen: set[int] = set()
    for part in segment.split(","):
        if "=" not in part:
            return ""
        raw_slot, entry = part.split("=", 1)
        if not raw_slot.isdigit() or ":" not in entry:
            return ""
        slot = int(raw_slot)
        if not 0 <= slot < SLOT_COUNT or slot in seen:
            return ""
        seen.add(slot)
        raw_type, payload = entry.split(":", 1)
        if raw_type not in WIDGET_TYPES or not payload:
            return ""
        if raw_type == "sensor" and payload.count(":") != 4:
            return ""
    return segment


def format_widget_segment(
    config: Mapping[str, object],
    snapshot: Mapping[str, object],
    now: datetime | None = None,
    caps: Mapping[str, object] | None = None,
    *,
    rooms: bool = False,
    profile: Mapping[str, Mapping[str, object]] | None = None,
) -> str:
    cfg = clean_widgets_settings(config) if profile is None else profile
    current = now if now is not None else datetime.now(UTC).astimezone()
    allowed_slots, allowed_types, max_bytes = _caps_limits(caps)
    parts: list[str] = []
    latency = config.get("latency_entity")
    combine_wan = (
        latency
        and all(
            item["enabled"]
            and item["type"] == "sensor"
            and item["icon"] == icon
            and item["unit"] in ("", "mbit")
            and item["label"] in ("", label)
            and not item["alert_entity"]
            for item, icon, label in ((cfg["7"], "down", "WAN_DOWN"), (cfg["8"], "up", "WAN_UP"))
        )
        and (allowed_types is None or "calendar" in allowed_types)
        and (allowed_slots is None or {7, 8} <= allowed_slots)
    )
    for slot in range(SLOT_COUNT):
        if allowed_slots is not None and slot not in allowed_slots:
            continue
        item = cfg[str(slot)]
        if not item["enabled"] or (combine_wan and slot == 8):
            marker = "WIDE" if slot in (6, 8) else "BLANK"
            if allowed_types is None or "calendar" in allowed_types:
                parts.append(f"{slot}=calendar:{marker}")
            continue
        slot_type = "internet" if combine_wan and slot == 7 else str(item["type"])
        source = slot_type
        if source in {"weather", "climate", "internet", "entity_state"}:
            slot_type = "calendar"
        if slot_type == "wifi_rssi":
            slot_type = "room_status"
        if allowed_types is not None and slot_type not in allowed_types:
            fallback_type = DEFAULT_SLOT_TYPES[slot]
            if fallback_type in allowed_types:
                slot_type = fallback_type
            else:
                continue
        if slot_type == "clock":
            payload = current.strftime("%H%M")
        elif slot_type == "calendar":
            if source == "weather":
                source_id = config.get("room_weather_entity") if rooms else ""
                payload = _weather_payload(
                    item, snapshot, str(source_id or config.get("rain_entity", ""))
                )
            elif source == "entity_state":
                state = _state(_entry(snapshot, str(item["entity_id"])))
                payload = "TXT_" + (clean_room_status_text(state) or "-")
            elif source == "internet" and latency:
                values = []
                for key in (
                    (cfg["7"]["entity_id"] if combine_wan and slot == 7 else "")
                    or config.get("wan_down_entity"),
                    (cfg["8"]["entity_id"] if combine_wan and slot == 7 else "")
                    or config.get("wan_up_entity"),
                    latency,
                ):
                    entry = _entry(snapshot, str(key))
                    n = parse_float(_state(entry))
                    if (
                        key == latency
                        and _attributes(entry).get("unit_of_measurement", "ms") != "ms"
                    ):
                        n = None
                    values.append(str(int(n + 0.5)) if n is not None and 0 <= n <= 9999 else "--")
                payload = "N_" + "_".join(values)
            elif source in {"climate", "internet"}:
                payload = source.upper()
            else:
                payload = "-"
        elif slot_type == "room_status":
            payload = "WIFI_RSSI" if source == "wifi_rssi" else _room_status_payload(item, snapshot)
        elif slot_type == "sensor":
            payload = _sensor_payload(slot, item, config, snapshot)
        else:
            payload = "-"
        parts.append(f"{slot}={slot_type}:{payload}")
    return _bounded_segment(",".join(parts), max_bytes)


compile_widget_segment = format_widget_segment


def widget_entity_ids(config: Mapping[str, object]) -> list[str]:
    cfg = clean_widgets_settings(config)
    entities: set[str] = set()
    for item in cfg.values():
        if not item["enabled"] or item["type"] == "wifi_rssi":
            continue
        for field in ("entity_id", "alert_entity"):
            value = str(item.get(field) or "")
            if value and ENTITY_ID_RE.fullmatch(value):
                entities.add(value)
    return sorted(entities)


__all__ = [
    "DEFAULT_ICONS",
    "DEFAULT_SLOT_TYPES",
    "DEFAULT_UNITS",
    "DEFAULT_WIDGETS",
    "FALLBACK_ENTITIES",
    "ICONS",
    "ICON_ALIASES",
    "LEGACY_SENSOR_OFFSET",
    "LEGACY_SLOT_COUNT",
    "MAX_LABEL_LEN",
    "MAX_ROOM_TEXT_LEN",
    "MAX_SEGMENT_BYTES",
    "MAX_UNIT_LEN",
    "MAX_VALUE",
    "ROOM_STATUS_OFFLINE",
    "ROOM_STATUS_ONLINE",
    "SENSOR_FIELDS",
    "SLOT_COUNT",
    "SLOT_FIELDS",
    "SLOT_POSITIONS",
    "SLOT_REGIONS",
    "TRUTHY_STATES",
    "UNITS",
    "UNIT_ALIASES",
    "WIDGET_FIELDS",
    "WIDGET_TYPES",
    "clean_label",
    "clean_room_status_text",
    "clean_widgets_settings",
    "compile_widget_segment",
    "default_profile",
    "default_widget_config",
    "format_value",
    "format_widget_segment",
    "normalize_icon",
    "normalize_unit",
    "panel_widget_key",
    "parse_float",
    "slot_types",
    "truthy",
    "validate_widget_slot",
    "validate_widgets_settings",
    "widget_entity_ids",
    "widget_key",
]
