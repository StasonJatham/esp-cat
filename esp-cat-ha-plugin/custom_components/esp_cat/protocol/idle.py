from __future__ import annotations

from collections.abc import Mapping
from datetime import datetime
from math import sqrt
from typing import Any

from .office import office_segment
from .schema import EXTRA_IDLE, selected_slides
from .timers import PanelTimers
from .values import (
    as_datetime,
    parse_float,
    snapshot_attributes,
    snapshot_datetime,
    snapshot_state,
    truthy,
)


def _wire(kind: str, main: str, detail: str, level: int = 0) -> str:
    return (
        f",{kind}{level},{main},{detail},".replace(" ", "_")
        .replace("%", "!")
        .replace("ü", "~")
        .replace("ä", "@")
    )


def _duration(minutes: int) -> str:
    hours, rest = divmod(minutes, 60)
    if hours > 99:
        return f"{min(999, hours // 24)} Tage"
    return f"{hours}h {rest:02} Min." if hours else f"{rest} Min."


def idle_segment(
    cfg: Mapping[str, Any], snapshot: Mapping[str, object], now: datetime, timers: PanelTimers
) -> str:
    if timers.bulletin_until > now.timestamp():
        return timers.bulletin
    timers.bulletin_until = 0.0
    timers.bulletin = ""
    if cfg["idle_widget"] != "slideshow":
        return _card(cfg["idle_widget"], cfg, snapshot, now, timers)
    slides = selected_slides(cfg)
    stamp = now.timestamp()
    if timers.slide_until and stamp >= timers.slide_until:
        timers.slide_index += 1
        timers.slide_until = 0
    for _ in slides:
        timers.slide_index %= len(slides)
        mode = slides[timers.slide_index]
        card = _card(mode, cfg, snapshot, now, timers)
        if card:
            if not timers.slide_until:
                timers.slide_until = stamp + cfg["slide_seconds"]
            timers.slide_name = mode
            return card
        timers.slide_until = 0
        timers.slide_index += 1
    timers.slide_name = ""
    return ""


def _card(
    mode: str,
    cfg: Mapping[str, Any],
    snapshot: Mapping[str, object],
    now: datetime,
    timers: PanelTimers,
) -> str:

    if mode in EXTRA_IDLE:
        return office_segment(mode, cfg, snapshot, now, timers.office)

    def local(value: object) -> datetime | None:
        dt = as_datetime(value, now)
        return dt.astimezone(now.tzinfo) if dt and now.tzinfo else dt

    if mode == "daylight":
        sun = cfg["sun_entity"]
        attrs = snapshot_attributes(snapshot, sun)
        day = snapshot_state(snapshot, sun) == "above_horizon"
        kind = "S" if day else "N"
        end = local(attrs.get("next_setting" if day else "next_rising"))
        if (
            not end
            or end.timestamp() <= now.timestamp()
            or snapshot_state(snapshot, sun) not in ("above_horizon", "below_horizon")
        ):
            return ""
        detail = end.strftime("%H:%M")
        dusk = local(attrs.get("next_dusk"))
        if day and dusk and 0 < dusk.timestamp() - end.timestamp() < 21600:
            detail += dusk.strftime(" Dämmerung %H:%M")
        minutes = int((end.timestamp() - now.timestamp()) // 60)
        elevation = parse_float(attrs.get("elevation"))
        level = min(9, minutes // 5) if day else 0
        if day and elevation is not None:
            level = min(level, int(2 * sqrt(max(0.0, elevation))))
        return _wire(kind, _duration(minutes), detail, level)
    if mode == "printer":
        if cfg["idle_widget"] == "slideshow":
            status = snapshot_state(snapshot, cfg["print_status_entity"]).lower()
            if status not in ("running", "printing", "on", "active"):
                return ""
        source = cfg["print_progress_entity"]
        progress = parse_float(snapshot_state(snapshot, source))
        if progress is None or not 0 <= progress <= 100:
            return ""
        eta = local(snapshot_state(snapshot, cfg["print_end_entity"]))
        if progress == 100 and cfg["idle_widget"] == "slideshow":
            return ""
        if progress == 100:
            return _wire("P", "100 %", "Druck beendet", 9)
        if not eta:
            return ""
        detail = eta.strftime("Fertig ca. %H:%M")
        return _wire("P", f"{int(progress)} %", detail, min(9, int(progress // 10)))
    if mode == "waste":
        source = cfg["waste_entity"]
        attrs = snapshot_attributes(snapshot, source)
        state = snapshot_state(snapshot, source)
        upcoming = min(
            (
                k
                for k in attrs
                if len(k) == 10 and k >= now.date().isoformat() and k[4] == "-" and local(k)
            ),
            default=None,
        )
        date = local(upcoming or attrs.get("start_time") or attrs.get("date") or state)
        days = (date.date() - now.date()).days if date else -1
        if not date or days < 0:
            return ""
        label = str(
            attrs[upcoming]
            if upcoming
            else attrs.get("message") or attrs.get("type") or attrs.get("friendly_name") or state
        ).lower()
        name, level = next(
            (
                (name, n)
                for token, name, n in (
                    ("papier", "Papier", 1),
                    ("pappe", "Papier", 1),
                    ("bio", "Bio", 2),
                    ("gelb", "Gelbe Tonne", 3),
                    ("wertstoff", "Wertstoff", 3),
                    ("rest", "Restmüll", 0),
                    ("haus", "Hausmüll", 0),
                    ("glas", "Glas", 4),
                    ("weihnachtsbaum", "Tannenbaum", 2),
                )
                if token in label
            ),
            ("Abfall", 0),
        )
        when = "Heute" if days == 0 else "Morgen" if days == 1 else f"in {days} Tagen"
        return _wire("B", name, f"{date:%d.%m.}  {when}", level)
    if mode not in ("window", "cat"):
        return ""
    window = mode == "window"
    source = cfg["window_entity" if window else "hall_cat_entity"]
    state = snapshot_state(snapshot, source)
    active = truthy(state) or (not window and (parse_float(state) or 0) > 0)
    changed = snapshot_datetime(snapshot, source, "last_changed", now)
    prior = timers.idle_events.get(mode)
    start = local(prior[1]) if prior and source == prior[0] else None
    if active and changed:
        start = local(changed)
    elif not window:
        start = local(state) or start
    if not start or start.timestamp() > now.timestamp():
        return ""
    if not window:
        return _wire(
            "C",
            start.strftime("%H:%M Uhr"),
            "Jetzt erkannt" if active else start.strftime("Zuletzt am %d.%m."),
            int(active),
        )
    end = now if active else local(prior[2]) if prior and source == prior[0] else None
    if not end or end.timestamp() < start.timestamp():
        return ""
    detail = start.strftime("Seit %H:%M") if active else f"{start:%d.%m. %H:%M}-{end:%H:%M}"
    return _wire(
        "W", _duration(int((end.timestamp() - start.timestamp()) // 60)), detail, int(active)
    )
