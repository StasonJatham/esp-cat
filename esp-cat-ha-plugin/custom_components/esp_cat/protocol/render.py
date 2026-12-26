from __future__ import annotations

import hashlib
import re
import textwrap
import unicodedata
from collections.abc import Callable, Mapping
from datetime import datetime
from typing import Any, NamedTuple

from .config import normalize_config
from .idle import idle_segment
from .office import present
from .schema import (
    COFFEE_SIGNAL_LETTERS,
    DEFAULTS,
    HOLIDAY_OUTFITS,
    MAX_TOTAL_MINUTES,
    MODE_OFF,
    MODE_ON,
    ROOM_PREFIXES,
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

type SignalRule = Callable[[Mapping[str, Any], Mapping[str, object], datetime, PanelTimers], str]
type MoodRule = Callable[
    [Mapping[str, Any], Mapping[str, object], datetime, PanelTimers | None], str | StockQuote | None
]


def _weather_outfit(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    entity = cfg["room_weather_entity"] or cfg["rain_entity"]
    condition = snapshot_state(snapshot, entity).strip().lower()
    if is_rain(condition) or truthy(condition):
        return "r"
    if condition in {"snowy", "snow"}:
        return "s"
    if condition in {"", "unknown", "unavailable", "off", "none"}:
        return ""
    attrs = snapshot_attributes(snapshot, entity)
    temperature = parse_float(attrs.get("temperature"))
    if temperature is not None and attrs.get("temperature_unit") == "°F":
        temperature = (temperature - 32) / 1.8
    if condition == "cold" or (temperature is not None and temperature <= 8):
        return "f"
    winter = (6, 7, 8) if cfg.get("southern_hemisphere") else (12, 1, 2)
    if now.month not in winter and temperature is not None and 24 <= temperature <= 60:
        if _hot_signal(cfg, snapshot, now, timers):
            return "h"
        if condition in {"sunny", "warm", "hot"} and 6 <= now.hour < 21:
            return "u" if condition == "sunny" else "w"
    return "o" if condition in {"cloudy", "partlycloudy", "fog", "windy-variant", "windy"} else ""


def _parcel_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    return "p" if truthy(snapshot_state(snapshot, cfg["parcel_entity"])) else ""


def _coffee_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    return COFFEE_SIGNAL_LETTERS.get(coffee_kind(cfg, snapshot, now, timers) or "", "")


def coffee_kind(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str | None:
    if cfg.get("coffee_kind_entity"):
        kind = snapshot_state(snapshot, cfg["coffee_kind_entity"]).strip().lower()
        return kind if kind in COFFEE_SIGNAL_LETTERS else None
    return timers.active_coffee_kind(now.timestamp(), cfg["coffee_window_minutes"])


def _hot_signal(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    if cfg.get("hot_entity"):
        return "h" if truthy(snapshot_state(snapshot, cfg["hot_entity"])) else ""
    hot = parse_float(snapshot_state(snapshot, cfg["temperature_entity"]))
    threshold = parse_float(cfg["hot_threshold"])
    return "h" if hot is not None and threshold is not None and hot >= threshold else ""


SIGNAL_RULES: tuple[SignalRule, ...] = (
    _weather_outfit,
    _parcel_signal,
    _coffee_signal,
)


class StockQuote(NamedTuple):
    slot: int
    entity: str
    price: float
    change: float

    def wire(self, *, precise: bool = False) -> str:
        prefix = "q" if self.change > 0 else "l"
        amount = round(abs(self.change) * (100 if precise else 10))
        if amount == 0 or (not precise and amount > 9999):
            return "n"
        return (
            f"{prefix.upper() if precise else prefix}{self.slot}-{round(self.price * 100)}-{amount}"
        )


def _fresh(snapshot: Mapping[str, object], entity: str, now: datetime) -> bool:
    updated = snapshot_datetime(snapshot, entity, "last_updated", now)
    traded = snapshot_attributes(snapshot, entity).get("traded_today", True)
    return updated is not None and local_date(updated, now) == now.date() and truthy(traded)


def _quotes(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime
) -> list[StockQuote]:
    gain = float(cfg.get("stock_gain_threshold", DEFAULTS["stock_gain_threshold"]))
    loss = float(cfg.get("stock_loss_threshold", DEFAULTS["stock_loss_threshold"]))
    selected = cfg.get("stock_slot_entity")
    if selected:
        slot_id = snapshot_state(snapshot, selected)
        if slot_id not in ("0", "1", "2", "3"):
            return []
        sources = [(int(slot_id), str(cfg.get("stock_price_entity") or ""))]
    else:
        sources = [(i, str(cfg.get(key) or "")) for i, key in enumerate(STOCK_FIELDS)]
    quotes = []
    for slot, entity in sources:
        if not entity or not _fresh(snapshot, entity, now):
            continue
        price = parse_float(snapshot_state(snapshot, entity))
        if price is None or not 0 < price < 10000 or not 1 <= round(price * 100) <= 999999:
            continue
        if selected:
            source = str(cfg.get("stock_change_entity") or "")
            if not source or not _fresh(snapshot, source, now):
                continue
            change = parse_float(snapshot_state(snapshot, source))
        else:
            attrs = snapshot_attributes(snapshot, entity)
            if not truthy(attrs.get("traded_today")) or attrs.get("currency") != "EUR":
                continue
            change = parse_float(attrs.get("change_pct"))
        if change is None:
            continue
        change = round(change, 2)
        if not 0 < abs(change) < 1000:
            continue
        if change > gain or change <= -loss:
            quotes.append(StockQuote(slot, entity, price, change))
    return quotes


def stock_gains(
    config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime
) -> list[tuple[str, int]]:
    return [
        (wire, quote.slot)
        for quote in _quotes(config, snapshot, now)
        if quote.change > 0 and (wire := quote.wire()) != "n"
    ]


def pick_stock(
    config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime
) -> StockQuote | None:
    quotes = _quotes(config, snapshot, now)
    if len(quotes) < 2:
        return quotes[0] if quotes else None
    period = str(int(now.timestamp()) // 900).encode("ascii")
    draw = int.from_bytes(hashlib.blake2s(period, digest_size=8).digest())
    weights = [round(abs(q.change) * 10000) for q in quotes]
    ticket = draw % sum(weights)
    for quote, weight in zip(quotes, weights, strict=True):
        if ticket < weight:
            return quote
        ticket -= weight
    raise AssertionError("Invalid stock weight")


def stock_mood(config: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime) -> str:
    quote = pick_stock(config, snapshot, now)
    return quote.wire() if quote else "n"


def _quote_label(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], quote: StockQuote, now: datetime
) -> str:
    attrs = snapshot_attributes(snapshot, quote.entity)

    def clean(value: object) -> str:
        text = unicodedata.normalize("NFKD", str(value or "")[:255].upper())
        return re.sub(
            "[^A-Z0-9.&-]+", " ", "".join(c for c in text if not unicodedata.combining(c))
        ).strip()

    ticker = clean(attrs.get("symbol")).replace(" ", "")
    if len(ticker) > 12:
        ticker = ticker[:11] + "!"
    raw = str(attrs.get("friendly_name") or "")
    name = clean(raw)
    if len(raw) > 255:
        name += "!"
    if not name or name == ticker:
        return ticker or "STOCK"
    width = 18 - len(ticker)
    if len(name) > width:
        pages = textwrap.wrap(name, width=width - 1, break_on_hyphens=False)
        page = int(now.timestamp()) // max(5, cfg["push_interval"]) % len(pages)
        name = (pages[page] + "!" if page + 1 < len(pages) else "!" + pages[page]).center(width)
    title = name.replace(" ", "_")
    return f"{title}~{ticker}" if ticker else title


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
    return _signals(normalize_config(config), snapshot, now, timers)


def _signals(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    return _holiday_signal(cfg["holiday_entity"], snapshot) + "".join(
        rule(cfg, snapshot, now, timers) for rule in SIGNAL_RULES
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
) -> StockQuote | None:
    return pick_stock(cfg, snapshot, now)


MOOD_RULES: tuple[MoodRule, ...] = (_door_mood, _guard_mood, _cold_mood, _stock_mood_rule)


def build_mood(
    config: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None = None,
) -> str:
    return _mood(normalize_config(config), snapshot, now, timers)


def _mood(
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers | None,
    *,
    precise: bool = False,
    labels: bool = False,
) -> str:
    for rule in MOOD_RULES:
        mood = rule(cfg, snapshot, now, timers)
        if isinstance(mood, StockQuote):
            wire = mood.wire(precise=precise)
            if labels and wire != "n":
                wire += "~" + _quote_label(cfg, snapshot, mood, now)
            return wire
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


ROOM_WEATHER = {
    "sunny": "S",
    "clear-night": "S",
    "partlycloudy": "P",
    "cloudy": "C",
    "snowy": "N",
    "snow": "N",
    "snowy-rainy": "N",
    "fog": "F",
    "lightning": "L",
    "lightning-rainy": "L",
    "windy": "W",
    "windy-variant": "W",
}


def _room_phase(now: datetime, sun: Mapping[str, object]) -> int:
    elevation = parse_float(sun.get("elevation"))
    if elevation is None or not -90 <= elevation <= 90:
        if not 6 <= now.hour < 22:
            return 4
    elif elevation < -6:
        return 4
    if now.hour < 11:
        return 0
    if now.hour < 14:
        return 1
    if now.hour >= 18 or (elevation is not None and -6 <= elevation <= 6):
        return 3
    return 2


ROOM_EFFECTS = {
    "snowy-rainy": "M",
    "hail": "H",
    "pouring": "D",
    "lightning": "B",
    "windy-variant": "V",
    "exceptional": "E",
}


def _pollen_level(value: str) -> int:
    index = parse_float(value)
    if index is not None:
        return int(index + 0.5) if 0 < index <= 3 else 0
    return {
        "low": 1,
        "gering": 1,
        "niedrig": 1,
        "moderate": 2,
        "medium": 2,
        "mittel": 2,
        "high": 3,
        "hoch": 3,
        "very high": 3,
        "sehr hoch": 3,
    }.get(value.strip().lower(), 0)


def _room_prefix(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, effects: bool
) -> str:
    prefix = ROOM_PREFIXES.get(cfg["room_theme"])
    if not prefix:
        return ""
    phase = _room_phase(now, snapshot_attributes(snapshot, cfg["sun_entity"]))
    weather = (
        snapshot_state(snapshot, cfg["room_weather_entity"] or cfg["rain_entity"]).strip().lower()
    )
    code = ROOM_WEATHER.get(weather, "R" if is_rain(weather) or truthy(weather) else "T")
    suffix = ""
    if effects:
        code = ROOM_EFFECTS.get(weather, code)
        source = cfg.get("weather_warning_entity")
        if source:
            level = parse_float(snapshot_state(snapshot, str(source)))
            if level == 0 and code == "E":
                code = "T"
            if level in (1, 2, 3, 4):
                suffix = f"~{min(3, int(level))}"
        if pollen_source := cfg.get("pollen_entity"):
            pollen = _pollen_level(snapshot_state(snapshot, str(pollen_source)))
            if pollen:
                suffix += f".{pollen}"
    return f"{prefix}{phase}{code}{suffix}"


def build_panel_url(
    config: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers,
    *,
    widget_segment: str = "",
    seasonal_hats: bool = False,
    internet_status: bool = False,
    rooms: bool = False,
    weather_effects: bool = False,
    idle_widgets: bool = False,
    quote_labels: bool = False,
    quote_precision: bool = False,
    office_presence: bool = False,
    vacuum: bool = False,
    needs: tuple[int, int, int, int, int] | None = None,
    normalized: bool = False,
) -> str:
    cfg = config if normalized else normalize_config(config)
    active = truthy(snapshot_state(snapshot, cfg["meeting_entity"]))
    if active or not idle_widgets or not rooms:
        timers.bulletin_until = 0.0
        timers.bulletin = ""
        timers.slide_until = 0
        timers.slide_name = ""
    session, total_minutes = meeting_fields(cfg, snapshot, now, timers, active)
    mood = _mood(cfg, snapshot, now, timers, precise=quote_precision, labels=quote_labels)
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
        mood,
        (_room_prefix(cfg, snapshot, now, weather_effects) if rooms else "")
        + (
            idle_segment(cfg, snapshot, now, timers)
            if rooms
            and idle_widgets
            and not active
            and cfg["room_theme"] in ("berlin", "mountains")
            else ""
        )
        + (timers.speech if not active else "")
        + (
            "!"
            if internet_status
            and cfg["internet_entity"]
            and snapshot_state(snapshot, cfg["internet_entity"]).lower()
            in {"off", "disconnected", "offline", "false", "0"}
            else ""
        )
        + ("Z" if seasonal_hats and cfg["holiday_entity"] else "")
        + (
            "i"
            if office_presence
            and not active
            and present(snapshot_state(snapshot, cfg["office_presence_entity"]))
            else ""
        )
        + (
            "v"
            if vacuum
            and not active
            and (
                timers.vacuum
                or (
                    cfg["vacuum_entity"]
                    and snapshot_state(snapshot, cfg["vacuum_entity"]) == "cleaning"
                )
            )
            else ""
        )
        + _signals(cfg, snapshot, now, timers),
        str(int(now.timestamp())),
    ]
    if needs is not None:
        levels = "".join(f"{(max(0, min(100, v)) * 15 + 50) // 100:x}" for v in needs)
        segments.append(f"b{cfg['bonus_seconds']}~{levels}")
    elif cfg["bonus_seconds"] != 60:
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
