from __future__ import annotations

import asyncio
from collections.abc import Callable, Mapping, Sequence
from datetime import timedelta

from homeassistant.components.recorder import history
from homeassistant.core import HomeAssistant, State
from homeassistant.helpers.recorder import get_instance
from homeassistant.util import dt as dt_util

from .protocol import PanelTimers, parse_float, truthy
from .protocol.schema import EXTRA_IDLE, selected_slides


def remember(timers: PanelTimers, key: str, source: str, states: Sequence[State]) -> None:
    for index in range(len(states) - 1, -1, -1):
        state = states[index]
        if not (truthy(state.state) or (key == "cat" and (parse_float(state.state) or 0) > 0)):
            continue
        start = state.last_changed.timestamp()
        end = start
        if key == "window":
            if index + 1 >= len(states) or states[index + 1].state not in ("off", "closed"):
                continue
            end = states[index + 1].last_changed.timestamp()
        prior = timers.idle_events.get(key)
        if not prior or prior[0] != source or end >= prior[2]:
            timers.idle_events[key] = (source, start, end)
        return


async def load_idle_history(
    hass: HomeAssistant, config: Mapping[str, object], timers: PanelTimers
) -> None:
    if "recorder" not in hass.config.components:
        return
    now = dt_util.utcnow()
    for mode in selected_slides(config):
        await load_office(hass, config, timers, mode)
    for key, field in (("cat", "hall_cat_entity"), ("window", "window_entity")):
        entity = config.get(field)
        if not isinstance(entity, str) or not entity:
            continue
        records = await get_instance(hass).async_add_executor_job(
            history.state_changes_during_period,
            hass,
            now - timedelta(days=10),
            now,
            entity,
            True,
            True,
            128,
            False,
        )
        remember(
            timers,
            key,
            entity,
            sorted(records.get(entity, []), key=lambda state: state.last_changed),
        )


def idle_features(config: Mapping[str, object]) -> str:
    return "office_v1" if any(mode in EXTRA_IDLE for mode in selected_slides(config)) else "idle_v1"


def watched(config: Mapping[str, object], field: str) -> bool:
    return (
        field in ("temperature_entity", "office_presence_entity")
        or field not in OFFICE_FIELDS
        or any(field in EXTRA_IDLE.get(m, ()) for m in selected_slides(config))
    )


OFFICE_FIELDS = frozenset(k for fields in EXTRA_IDLE.values() for k in fields)


def track_office(
    config: Mapping[str, object], timers: PanelTimers, entity: str, state: State | None
) -> None:
    for mode in selected_slides(config):
        if mode in ("office_time", "climate_trend") and entity == config[EXTRA_IDLE[mode][0]]:
            when = dt_util.as_local(state.last_changed) if state else dt_util.now()
            timers.office.record(mode, when, state.state if state else "unavailable")


async def load_office(
    hass: HomeAssistant, config: Mapping[str, object], timers: PanelTimers, mode: str
) -> None:
    if mode not in ("office_time", "climate_trend"):
        return
    entity = str(config[EXTRA_IDLE[mode][0]])
    now = dt_util.utcnow()
    start = (
        now - timedelta(hours=12, minutes=1)
        if mode == "climate_trend"
        else dt_util.as_utc(dt_util.start_of_local_day())
    )
    records = await get_instance(hass).async_add_executor_job(
        history.state_changes_during_period, hass, start, now, entity, True
    )
    for state in records.get(entity, []):
        timers.office.record(mode, dt_util.as_local(max(start, state.last_changed)), state.state)


class SlideTimer:
    def __init__(self) -> None:
        self.deadline = 0.0
        self.handle: asyncio.TimerHandle | None = None

    def cancel(self) -> None:
        if self.handle:
            self.handle.cancel()
        self.handle = None
        self.deadline = 0

    def schedule(self, deadline: float, push: Callable[[], None]) -> None:
        if deadline == self.deadline:
            return
        self.cancel()
        if deadline:
            self.deadline = deadline
            self.handle = asyncio.get_running_loop().call_later(
                max(0, deadline - dt_util.now().timestamp()), self._fire, push
            )

    def _fire(self, push: Callable[[], None]) -> None:
        self.handle = None
        self.deadline = 0
        push()
