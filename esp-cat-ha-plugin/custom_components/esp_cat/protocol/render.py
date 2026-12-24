from __future__ import annotations

import unicodedata
from collections.abc import Callable, Mapping
from datetime import datetime
from typing import Any

from .config import normalize_config
from .schema import (
    COFFEE_SIGNAL_LETTERS,
    HOLIDAY_OUTFITS,
    MAX_TOTAL_MINUTES,
    MODE_OFF,
    MODE_ON,
    SIGNAL_ORDER,
    STATUS_DISABLED,
    STOCK_FIELDS,
)
from .timers import PanelTimers
from .values import (
    as_datetime,
    format_day,
    format_humidity,
    format_speed,
    format_temp,
    is_rain,
    local_date,
    parse_float,
    snapshot_attributes,
    snapshot_datetime,
    snapshot_state,
    truthy,
)

type SignalRule = Callable[[Mapping[str, Any], Mapping[str, object], datetime, PanelTimers], bool]
type MoodRule = Callable[
    [Mapping[str, Any], Mapping[str, object], datetime, PanelTimers | None], str | None
]


WEATHER_SIGNALS = {
    "snowy": "s",
    "snow": "s",
    "sunny": "u",
    "cloudy": "o",
    "partlycloudy": "o",
    "fog": "o",
    "windy-variant": "o",
    "warm": "w",
    "hot": "w",
    "cold": "f",
    "windy": "f",
}


def _rain_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> bool:
    state = snapshot_state(snapshot, cfg["rain_entity"])
    return truthy(state) or is_rain(state)


def _parcel_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> bool:
    return bool(truthy(snapshot_state(snapshot, cfg["parcel_entity"])))


def _coffee_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> bool:
    return coffee_kind(cfg, snapshot, now, timers) is not None


def coffee_kind(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str | None:
    if cfg.get("coffee_kind_entity"):
        kind = snapshot_state(snapshot, cfg["coffee_kind_entity"]).strip().lower()
        return kind if kind in COFFEE_SIGNAL_LETTERS else None
    return timers.active_coffee_kind(now.timestamp(), cfg["coffee_window_minutes"])


def _hot_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> bool:
    if cfg.get("hot_entity"):
        return truthy(snapshot_state(snapshot, cfg["hot_entity"]))
    hot = parse_float(snapshot_state(snapshot, cfg["temperature_entity"]))
    threshold = parse_float(cfg["hot_threshold"])
    return bool(hot is not None and threshold is not None and hot >= threshold)


SIGNAL_RULES: tuple[tuple[str, SignalRule], ...] = (
    ("r", _rain_signal),
    ("p", _parcel_signal),
    ("k", _coffee_signal),
    ("h", _hot_signal),
)


def stock_gains(
    config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime
) -> list[tuple[str, int]]:
    cfg = config if isinstance(config, Mapping) else {}
    if cfg.get("stock_slot_entity"):
        selected = snapshot_state(snapshot, cfg["stock_slot_entity"])
        price = parse_float(snapshot_state(snapshot, cfg.get("stock_price_entity")))
        change = parse_float(snapshot_state(snapshot, cfg.get("stock_change_entity")))
        if selected not in ("0", "1", "2", "3") or price is None or change is None:
            return []
        if not (0 < price < 10000 and 0 < change < 1000):
            return []
        cents, tenths = round(price * 100), round(change * 10)
        if not (1 <= cents <= 999999 and 1 <= tenths <= 9999):
            return []
        return [(f"q{selected}-{cents}-{tenths}", int(selected))]
    gains = []
    for slot, field in enumerate(STOCK_FIELDS):
        entity_id = str(cfg.get(field) or "").strip()
        if not entity_id:
            continue
        price = parse_float(snapshot_state(snapshot, entity_id))
        if price is None or not 0 < price < 10000:
            continue
        attrs = snapshot_attributes(snapshot, entity_id)
        change_pct = parse_float(attrs.get("change_pct"))
        if change_pct is None or change_pct <= 0:
            continue
        if not truthy(attrs.get("traded_today")):
            continue
        if attrs.get("currency") != "EUR":
            continue
        updated = snapshot_datetime(snapshot, entity_id, "last_updated", now)
        if updated is None or local_date(updated, now) != now.date():
            continue
        price_cents = round(price * 100)
        pct_tenths = round(change_pct * 10)
        if not 1 <= price_cents <= 999999 or not 1 <= pct_tenths <= 9999:
            continue
        gains.append((f"q{slot}-{price_cents}-{pct_tenths}", slot))
    return gains


def stock_mood(config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime) -> str:
    gains = stock_gains(config, snapshot, now)
    if not gains:
        return "n"
    return gains[now.minute % len(gains)][0]


def _holiday_key(value: str) -> str:
    return "".join(c for c in unicodedata.normalize("NFKD", value.casefold()) if c.isalnum())


_HOLIDAYS = {
    _holiday_key(name): code for code, names in HOLIDAY_OUTFITS.items() for name in names.split("|")
}


def _holiday_signal(entity: str | None, snapshot: Mapping[str, object]) -> str:
    if not entity:
        return ""
    name = snapshot_state(snapshot, entity)
    if entity.startswith("calendar."):
        if name != "on":
            return ""
        name = str(snapshot_attributes(snapshot, entity).get("message", ""))
    return _HOLIDAYS.get(_holiday_key(name), "") if len(name) <= 128 else ""


def build_signals(
    config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    cfg = normalize_config(config)
    active: dict[str, bool] = {}
    coffee_letter = ""
    for letter, evaluator in SIGNAL_RULES:
        if letter == "k":
            coffee_letter = COFFEE_SIGNAL_LETTERS.get(
                coffee_kind(cfg, snapshot, now, timers) or "", ""
            )
            active[letter] = bool(coffee_letter)
        else:
            active[letter] = evaluator(cfg, snapshot, now, timers)
    condition = str(snapshot_state(snapshot, cfg["rain_entity"])).strip().lower()
    return (
        _holiday_signal(cfg["holiday_entity"], snapshot)
        + WEATHER_SIGNALS.get(condition, "")
        + "".join(
            coffee_letter if letter == "k" else letter
            for letter in SIGNAL_ORDER
            if active.get(letter)
        )
    )


def _door_mood(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None,
) -> str | None:
    door_id = cfg["door_entity"]
    if not door_id or not truthy(snapshot_state(snapshot, door_id)):
        return None
    if cfg["door_delay_minutes"] == 0:
        return "d"
    changed = snapshot_datetime(snapshot, door_id, "last_changed", now)
    elapsed = 0.0 if changed is None else now.timestamp() - changed.timestamp()
    return "d" if elapsed >= cfg["door_delay_minutes"] * 60 else None


def _guard_mood(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None,
) -> str | None:
    if cfg["guard_entity"] and truthy(snapshot_state(snapshot, cfg["guard_entity"])):
        return "g"
    return None


def _cold_mood(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None,
) -> str | None:
    if cfg.get("cold_entity"):
        return "c" if truthy(snapshot_state(snapshot, cfg["cold_entity"])) else None
    cold_entity = cfg["cold_temperature_entity"] or cfg["temperature_entity"]
    cold = parse_float(snapshot_state(snapshot, cold_entity))
    if cold is not None and cold < cfg["cold_threshold"]:
        return "c"
    return None


def _stock_mood_rule(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None,
) -> str | None:
    mood = stock_mood(cfg, snapshot, now)
    return None if mood == "n" else mood


MOOD_RULES: tuple[MoodRule, ...] = (_door_mood, _guard_mood, _cold_mood, _stock_mood_rule)


def build_mood(
    config: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None = None,
) -> str:
    cfg = normalize_config(config)
    for rule in MOOD_RULES:
        mood = rule(cfg, snapshot, now, timers)
        if mood is not None:
            return mood
    return "n"


def sensor_meeting(cfg: Mapping[str, Any]) -> bool:
    return any(
        cfg.get(k)
        for k in (
            "meeting_elapsed_entity",
            "meeting_last_start_entity",
            "meeting_last_end_entity",
            "meeting_total_entity",
        )
    )


def meeting_fields(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers,
    active: bool,
) -> tuple[str, str]:
    if not sensor_meeting(cfg):
        timers.update_meeting(active, now)
        session, minutes = timers.meeting_fields(now)
        return session, str(minutes)

    def read(key: str) -> str:
        return snapshot_state(snapshot, cfg.get(key))

    total = parse_float(read("meeting_total_entity"))
    total_text = str(int(total)) if total is not None and 0 <= total <= MAX_TOTAL_MINUTES else "-"
    if active:
        elapsed = parse_float(read("meeting_elapsed_entity"))
        return (
            f"s{int(elapsed)}" if elapsed is not None and 0 <= elapsed <= 359999 else "-"
        ), total_text

    def instant(key: str) -> datetime | None:
        raw = read(key)
        stamp = parse_float(raw)
        value = as_datetime(stamp if stamp is not None else raw, now)
        return value.astimezone(now.tzinfo) if value and now.tzinfo else value

    start = instant("meeting_last_start_entity")
    end = instant("meeting_last_end_entity")
    if start and end and 0 < start.timestamp() < end.timestamp() <= now.timestamp():
        return start.strftime("%d%m%H%M") + end.strftime("%H%M"), total_text
    return "-", total_text


def build_panel_url(
    config: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers,
    *,
    widget_segment: str = "",
    seasonal_hats: bool = False,
    internet_status: bool = False,
) -> str:
    cfg = normalize_config(config)
    active = truthy(snapshot_state(snapshot, cfg["meeting_entity"]))
    session, total_minutes = meeting_fields(cfg, snapshot, now, timers, active)
    segments = [
        format_temp(snapshot_state(snapshot, cfg["temperature_entity"])),
        MODE_ON if active else MODE_OFF,
        format_humidity(snapshot_state(snapshot, cfg["humidity_entity"])),
        now.strftime("%H%M%d%m%Y"),
        format_day(snapshot_state(snapshot, cfg["sun_entity"])),
        format_speed(snapshot_state(snapshot, cfg["wan_down_entity"])),
        format_speed(snapshot_state(snapshot, cfg["wan_up_entity"])),
        STATUS_DISABLED,
        session,
        str(total_minutes),
        build_mood(cfg, snapshot, now, timers),
        (
            "!"
            if internet_status
            and cfg["internet_entity"]
            and snapshot_state(snapshot, cfg["internet_entity"]).lower()
            in {"off", "disconnected", "offline", "false", "0"}
            else ""
        )
        + ("Z" if seasonal_hats and cfg["holiday_entity"] else "")
        + build_signals(cfg, snapshot, now, timers),
        str(int(now.timestamp())),
    ]
    if cfg["bonus_seconds"] != 60:
        segments.append(f"b{cfg['bonus_seconds']}")
    if (
        widget_segment
        and widget_segment.isascii()
        and "/" not in widget_segment
        and not any(ch.isspace() for ch in widget_segment)
        and len(widget_segment.encode("ascii")) <= 512
    ):
        segments.append(widget_segment)
    return "/" + "/".join(segments)
