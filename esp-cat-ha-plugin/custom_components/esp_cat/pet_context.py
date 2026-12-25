from __future__ import annotations

from collections.abc import Mapping
from datetime import datetime
from typing import Any

from .protocol import DAY_STATES, PanelTimers, is_rain, parse_float, snapshot_state, truthy
from .protocol.render import coffee_kind as panel_coffee_kind
from .protocol.render import pick_stock
from .protocol.values import snapshot_attributes


def pet_facts(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], current: datetime, timers: PanelTimers
) -> dict[str, Any]:
    meeting = truthy(snapshot_state(snapshot, cfg.get("meeting_entity")))
    coffee_kind = panel_coffee_kind(cfg, snapshot, current, timers)
    temperature = parse_float(snapshot_state(snapshot, cfg["temperature_entity"]))
    cold = (
        truthy(snapshot_state(snapshot, cfg["cold_entity"]))
        if cfg["cold_entity"]
        else temperature is not None and temperature < float(cfg["cold_threshold"])
    )
    hot = (
        truthy(snapshot_state(snapshot, cfg["hot_entity"]))
        if cfg["hot_entity"]
        else temperature is not None and temperature >= float(cfg["hot_threshold"])
    )
    door_id = cfg.get("door_entity")
    door_open = bool(door_id and truthy(snapshot_state(snapshot, door_id)))
    parcel = bool(
        cfg.get("parcel_entity") and truthy(snapshot_state(snapshot, cfg["parcel_entity"]))
    )
    weather = snapshot_state(snapshot, cfg["rain_entity"])
    rain = truthy(weather) or is_rain(weather)
    guard = bool(cfg.get("guard_entity") and truthy(snapshot_state(snapshot, cfg["guard_entity"])))
    day_state = snapshot_state(snapshot, cfg["sun_entity"])
    night = not (isinstance(day_state, str) and day_state.strip().lower() in DAY_STATES)
    quote = pick_stock(cfg, snapshot, current)
    stock_up = quote is not None and quote.change > 0
    stock_name = stock_value = stock_change = ""
    if quote is not None:
        attrs = snapshot_attributes(snapshot, quote.entity)
        stock_name = str(attrs.get("symbol") or attrs.get("friendly_name") or "")[:24]
        stock_value = f"{quote.price:.2f}"
        stock_change = f"{quote.change:+.2f}%"
    return {
        "now_ts": current.timestamp(),
        "meeting": meeting,
        "coffee_active": coffee_kind is not None,
        "coffee_kind": coffee_kind or "coffee",
        "door_open": door_open,
        "parcel": parcel,
        "rain": rain,
        "guard": guard,
        "cold": cold,
        "hot": hot,
        "temperature": temperature,
        "night": night,
        "stock_up": stock_up,
        "stock_name": stock_name,
        "stock_value": stock_value,
        "stock_change": stock_change,
    }
