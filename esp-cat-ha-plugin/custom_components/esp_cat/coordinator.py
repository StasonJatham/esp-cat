from __future__ import annotations

import asyncio
import contextlib
import logging
import time
from collections.abc import Callable, Mapping
from datetime import datetime, timedelta
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import Event, EventStateChangedData, HomeAssistant, State, callback
from homeassistant.exceptions import ConfigEntryAuthFailed, ConfigEntryNotReady
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.event import (
    async_track_state_change_event,
    async_track_time_interval,
)
from homeassistant.helpers.storage import Store
from homeassistant.util import dt as dt_util

from . import dispatch, idle_history
from .api import (
    PanelAuthError,
    PanelClient,
    PanelConnectionError,
    PanelError,
    PanelResponseError,
)
from .capabilities import (
    CapabilityError,
    caps_supports_state_wire,
    caps_supports_widgets,
    fallback_capabilities,
    normalize_capabilities,
)
from .const import (
    CONF_REACTION_RULES,
    DOMAIN,
    ENTITY_FIELDS,
    RETRY_DELAYS,
    TIMER_STORE_VERSION,
)
from .director import DirectorCache
from .inbox import Inbox
from .personality import METRIC_NAMES, PersonalityState
from .protocol import (
    COFFEE_KIND_COFFEE,
    DAY_STATES,
    LAST_SESSION_MAX_AGE,
    PanelTimers,
    build_panel_url,
    is_rain,
    match_coffee_kind,
    normalize_config,
    parse_float,
    snapshot_state,
    trigger_states,
    truthy,
)
from .protocol.render import coffee_kind as panel_coffee_kind
from .protocol.render import pick_stock, sensor_meeting
from .protocol.schema import room_supported
from .protocol.values import snapshot_attributes
from .reaction import ReactionValidationError
from .rules import (
    RuleCooldowns,
    condition_matches,
    event_trigger_matches,
    normalize_rule,
    rule_to_reaction,
    state_trigger_matches,
)
from .visitor import VisitorStream
from .widgets import clean_widgets_settings, format_widget_segment, widget_entity_ids

_LOGGER = logging.getLogger(__name__)
CAPABILITY_RECHECK_SECONDS = 30
MAX_HEARTBEAT_SECONDS = 20

PERSONALITY_STORE_VERSION = 1


def entry_stores(
    hass: HomeAssistant, entry_id: str
) -> tuple[Store[dict[str, object]], Store[dict[str, object]]]:
    return (
        Store(hass, TIMER_STORE_VERSION, f"{DOMAIN}.{entry_id}"),
        Store(hass, PERSONALITY_STORE_VERSION, f"{DOMAIN}.personality.{entry_id}"),
    )


class ESPCatCoordinator:
    def __init__(
        self, hass: HomeAssistant, entry: ESPCatConfigEntry, *, config: dict[str, Any] | None = None
    ) -> None:
        self.hass = hass
        self.entry = entry
        self.config = config if config is not None else normalize_config(entry.data, entry.options)
        self.config["panel_widgets"] = clean_widgets_settings(self.config)
        self.config["southern_hemisphere"] = hass.config.latitude < 0
        entity_ids = {
            str(self.config.get(field) or "").strip()
            for field in ENTITY_FIELDS
            if idle_history.watched(self.config, field)
        }
        entity_ids.update(widget_entity_ids(self.config))
        entity_ids.discard("")
        self._entity_ids = sorted(entity_ids)
        self.timers = PanelTimers()
        self.client = PanelClient(
            async_get_clientsession(hass),
            self.config["host"],
            self.config["port"],
            self.config["api_key"],
        )
        self.inbox = Inbox(hass, entry.entry_id, self.client)
        self.visitor = VisitorStream(hass, self.client, self.config, self.meeting_active)
        self._store, self._personality_store = entry_stores(hass, entry.entry_id)
        self.capabilities = fallback_capabilities()
        self.capabilities_negotiated = False
        self.capabilities_error: str | None = None
        self._caps_retry_at: float | None = None
        self.personality = PersonalityState()
        self.director_cache = DirectorCache()
        self.last_director: dict[str, Any] = {}
        self._last_personality_saved: dict[str, object] | None = None
        self._lock = asyncio.Lock()
        self._last_dashboard: str | None = None
        self.sent_slide = ""
        self._slide_timer = idle_history.SlideTimer()
        self._unsubs: list[Callable[[], None]] = []
        self._listeners: set[Callable[[], None]] = set()
        self._connected = False
        self._failure_logged = False
        self._stopped = False
        self._push_requested = False
        self._push_task: asyncio.Task[None] | None = None
        self._reauth_started = False
        self._last_saved: dict[str, object] | None = None
        self.last_error: str | None = None
        self.last_error_kind: str | None = None
        self.rules: list[dict[str, Any]] = []
        self._rule_cooldowns = RuleCooldowns()
        self._last_coffee_kind = COFFEE_KIND_COFFEE
        self._active_priority: int | None = None
        self._active_until: float | None = None
        self._reaction_timer: asyncio.TimerHandle | None = None
        self._reaction_cooldowns: dict[str, float] = {}

    @property
    def transfer_lock(self) -> asyncio.Lock:
        return self._lock

    @property
    def connected(self) -> bool:
        return self._connected

    @property
    def host_port(self) -> str:
        return self.client.host_port

    @callback
    def async_add_listener(self, update_callback: Callable[[], None]) -> Callable[[], None]:
        self._listeners.add(update_callback)

        @callback
        def remove_listener() -> None:
            self._listeners.discard(update_callback)

        return remove_listener

    @callback
    def _notify_listeners(self) -> None:
        for update_callback in list(self._listeners):
            try:
                update_callback()
            except Exception:
                _LOGGER.exception("ESP Cat connection listener failed")

    @callback
    def _set_connected(self, value: bool) -> None:
        if self._connected == value:
            return
        self._connected = value
        self._notify_listeners()

    def _load_rules(self) -> None:
        self.rules = []
        raw_rules = self.config.get(CONF_REACTION_RULES)
        if not isinstance(raw_rules, list):
            return
        for index, raw in enumerate(raw_rules):
            if not isinstance(raw, Mapping):
                _LOGGER.warning("Skipping invalid ESP Cat reaction rule at index %s", index)
                continue
            rule, errors = normalize_rule(raw)
            if errors:
                _LOGGER.warning(
                    "Skipping invalid ESP Cat reaction rule at index %s: %s", index, errors
                )
                continue
            self.rules.append(rule)

    async def async_load(self) -> None:
        try:
            data = await self._store.async_load()
        except (OSError, ValueError, TypeError) as err:
            _LOGGER.warning("Could not load ESP Cat panel timers: %s", err)
            data = None
        if (
            isinstance(data, dict)
            and data.get("version", TIMER_STORE_VERSION) == TIMER_STORE_VERSION
        ):
            self.timers = PanelTimers.from_dict(data)
        else:
            self.timers = PanelTimers()
        self._last_saved = self.timers.to_dict()
        await idle_history.load_idle_history(self.hass, self.config, self.timers)
        try:
            personality_data = await self._personality_store.async_load()
        except (OSError, ValueError, TypeError) as err:
            _LOGGER.warning("Could not load ESP Cat personality: %s", err)
            personality_data = None
        self.personality = PersonalityState.from_dict(personality_data)
        self._last_personality_saved = self.personality.to_dict()
        self._load_rules()

    async def async_refresh_capabilities(self) -> None:
        retry = self._caps_retry_at is None
        self._caps_retry_at = None
        try:
            raw = await self.client.async_negotiate(retry=retry)
            capabilities = normalize_capabilities(raw)
        except (PanelError, CapabilityError) as err:
            self.capabilities = fallback_capabilities()
            self.capabilities_negotiated = False
            self.capabilities_error = str(err)
            if isinstance(err, PanelConnectionError):
                self._caps_retry_at = time.monotonic() + CAPABILITY_RECHECK_SECONDS
            _LOGGER.debug("ESP Cat v2 capability negotiation failed: %s", err)
            return
        self.capabilities = capabilities
        self.capabilities_negotiated = True
        self.capabilities_error = None
        self._notify_listeners()

    async def async_first_push(self) -> None:
        await self.async_refresh_capabilities()
        await self.async_push(raise_errors=True)

    def capabilities_snapshot(self) -> dict[str, Any]:
        caps = self.capabilities
        return {
            "negotiated": self.capabilities_negotiated,
            "error": self.capabilities_error,
            "schema_version": caps.get("schema_version"),
            "wire_version": caps.get("wire_version"),
            "no_reaction": caps.get("no_reaction"),
            "animations": list(caps.get("animations", ()))[:64],
            "max_tracks": caps.get("max_tracks"),
            "max_effects": caps.get("max_effects"),
            "max_text_length": caps.get("max_text_length"),
            "max_value_length": caps.get("max_value_length"),
            "max_payload_bytes": caps.get("max_payload_bytes"),
            "state_wire_enabled": caps_supports_state_wire(caps, self.capabilities_negotiated),
            "widgets_supported": caps_supports_widgets(caps, self.capabilities_negotiated),
            "widget_types": list(caps.get("widget_types", ()))[:16],
            "widget_slots": list(caps.get("widget_slots", ()))[:16],
            "max_widget_bytes": caps.get("max_widget_bytes"),
            "features": list(caps.get("features", ()))[:32],
        }

    def meeting_active(self) -> bool:
        entity_id = self.config.get("meeting_entity")
        if not entity_id:
            return False
        state = self.hass.states.get(entity_id)
        return bool(state is not None and truthy(state.state))

    def personality_facts(self, now: datetime | None = None) -> dict[str, Any]:
        current = now or dt_util.now()
        snapshot = self._build_snapshot()
        cfg = self.config
        meeting = truthy(snapshot_state(snapshot, cfg.get("meeting_entity")))
        coffee_kind = panel_coffee_kind(cfg, snapshot, current, self.timers)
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
        guard = bool(
            cfg.get("guard_entity") and truthy(snapshot_state(snapshot, cfg["guard_entity"]))
        )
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

    async def async_evolve_personality(
        self, now_ts: float | None = None, facts: Mapping[str, object] | None = None
    ) -> None:
        current = dt_util.now() if now_ts is None else None
        timestamp = now_ts if now_ts is not None else current.timestamp() if current else 0.0
        data = dict(facts) if facts is not None else self.personality_facts(current)
        changed = self.personality.evolve(timestamp, data)
        if changed:
            await self._save_personality_if_changed()

    async def _save_personality_if_changed(self) -> None:
        self._notify_listeners()
        payload = self.personality.to_dict()
        if payload == self._last_personality_saved:
            return
        try:
            await self._personality_store.async_save(payload)
            self._last_personality_saved = payload
        except (OSError, ValueError, TypeError) as err:
            _LOGGER.warning("Could not save ESP Cat personality: %s", err)

    async def async_update_personality(
        self, values: Mapping[str, object], *, reset: bool = False
    ) -> dict[str, Any]:
        now_ts = dt_util.now().timestamp()
        if reset:
            self.personality.reset(now_ts)
        if values:
            filtered = {name: values[name] for name in METRIC_NAMES if name in values}
            self.personality.override(filtered, now_ts)
        self.director_cache.clear()
        await self._save_personality_if_changed()
        return self.personality.snapshot()

    async def async_record_director(self, diagnostics: Mapping[str, object]) -> None:
        self.last_director = dict(diagnostics)
        await self._save_personality_if_changed()

    @callback
    def async_start(self) -> None:
        self._stopped = False
        self._slide_timer.schedule(self.timers.slide_until, self._request_push)
        self.visitor.refresh()
        entity_ids = self._entity_ids
        if entity_ids:
            self._unsubs.append(
                async_track_state_change_event(self.hass, entity_ids, self._handle_state_event)
            )
        program_entity = str(self.config.get("coffee_program_entity") or "").strip()
        if program_entity:
            self._unsubs.append(
                async_track_state_change_event(
                    self.hass, [program_entity], self._handle_coffee_program_event
                )
            )
            program_state = self.hass.states.get(program_entity)
            if program_state is not None:
                self._update_last_coffee_kind(program_state.state)
        rule_state_entities: set[str] = set()
        rule_event_types: set[str] = set()
        for rule in self.rules:
            if not rule.get("enabled", True):
                continue
            if rule.get("trigger_type") == "state":
                entity_id = str(rule.get("entity_id") or "")
                if entity_id:
                    rule_state_entities.add(entity_id)
            elif rule.get("trigger_type") == "event":
                event_type = str(rule.get("event_type") or "")
                if event_type:
                    rule_event_types.add(event_type)
        if rule_state_entities:
            self._unsubs.append(
                async_track_state_change_event(
                    self.hass, sorted(rule_state_entities), self._handle_rule_state_event
                )
            )
        for event_type in sorted(rule_event_types):
            self._unsubs.append(self.hass.bus.async_listen(event_type, self._handle_rule_event))
        self._unsubs.append(
            async_track_time_interval(
                self.hass,
                self._handle_interval,
                timedelta(seconds=min(self.config["push_interval"], MAX_HEARTBEAT_SECONDS)),
            )
        )

    @callback
    def _coffee_state_matches(self, state: State | None) -> bool:
        if state is None:
            return False
        value = str(state.state).strip().lower()
        return value in trigger_states(self.config.get("coffee_trigger_state"))

    def _update_last_coffee_kind(self, state_value: object) -> str | None:
        matched = match_coffee_kind(self.config, state_value)
        if matched is not None:
            self._last_coffee_kind = matched
        return matched

    @callback
    def _handle_coffee_program_event(self, event: Event[EventStateChangedData]) -> None:
        if self._stopped:
            return
        new_state: State | None = event.data.get("new_state")
        self._update_last_coffee_kind(new_state.state if new_state is not None else None)

    @callback
    def _handle_state_event(self, event: Event[EventStateChangedData]) -> None:
        if self._stopped:
            return
        entity_id = event.data.get("entity_id")
        new_state: State | None = event.data.get("new_state")
        now = dt_util.now()
        old = event.data.get("old_state")
        if entity_id and new_state and (not old or old.state != new_state.state):
            idle_history.track_office(self.config, self.timers, entity_id, new_state)
        if entity_id and old and new_state and old.state != new_state.state:
            if entity_id == self.config["window_entity"]:
                idle_history.remember(self.timers, "window", entity_id, [old, new_state])
            if entity_id == self.config["hall_cat_entity"]:
                idle_history.remember(self.timers, "cat", entity_id, [new_state])
        if (
            not self.config["coffee_kind_entity"]
            and self.config.get("coffee_entity") == entity_id
            and self._coffee_state_matches(new_state)
            and not self._coffee_state_matches(event.data.get("old_state"))
        ):
            program_entity = str(self.config.get("coffee_program_entity") or "").strip()
            current_match: str | None = None
            if program_entity:
                program_state = self.hass.states.get(program_entity)
                current_match = self._update_last_coffee_kind(
                    program_state.state if program_state is not None else None
                )
            kind = current_match or self._last_coffee_kind
            self.timers.note_coffee(now.timestamp(), kind)
        self.visitor.state_changed(event.data)
        if self.config.get("meeting_entity") == entity_id:
            self._notify_listeners()
            if not sensor_meeting(self.config):
                active = truthy(new_state.state) if new_state is not None else False
                self.timers.update_meeting(active, now)
        self._request_push()

    @callback
    def _handle_rule_state_event(self, event: Event[EventStateChangedData]) -> None:
        if self._stopped:
            return
        entity_id = event.data.get("entity_id")
        old_state: State | None = event.data.get("old_state")
        new_state: State | None = event.data.get("new_state")
        old_value = old_state.state if old_state is not None else None
        new_value = new_state.state if new_state is not None else None
        for rule in self.rules:
            if not rule.get("enabled", True):
                continue
            if rule.get("trigger_type") != "state" or rule.get("entity_id") != entity_id:
                continue
            if state_trigger_matches(rule, old_value, new_value):
                self._maybe_fire_rule(rule)

    @callback
    def _handle_rule_event(self, event: Event[Mapping[str, object]]) -> None:
        if self._stopped:
            return
        data = dict(event.data) if isinstance(event.data, Mapping) else {}
        for rule in self.rules:
            if not rule.get("enabled", True):
                continue
            if rule.get("trigger_type") != "event":
                continue
            if event_trigger_matches(rule, str(event.event_type), data):
                self._maybe_fire_rule(rule)

    @callback
    def _maybe_fire_rule(self, rule: Mapping[str, object]) -> None:
        condition_op = str(rule.get("condition_op") or "none")
        if condition_op != "none":
            entity_id = str(rule.get("condition_entity") or "")
            state = self.hass.states.get(entity_id) if entity_id else None
            if not condition_matches(rule, state.state if state is not None else None):
                return
        now = time.monotonic()
        cooldown = rule.get("cooldown_ms") or 0
        cooldown_ms = int(cooldown) if isinstance(cooldown, (int, float, str)) else 0
        rule_id = str(rule.get("id") or "")
        if self._rule_cooldowns.is_cooling(rule_id, now, cooldown_ms):
            _LOGGER.debug("ESP Cat rule %s suppressed by cooldown", rule_id)
            return
        self._rule_cooldowns.mark_fired(rule_id, now)
        _ = self.hass.async_create_task(self._async_fire_rule(rule))

    async def _async_fire_rule(self, rule: Mapping[str, object]) -> None:
        rule_id = str(rule.get("id") or "")
        try:
            result = await self.async_dispatch_reaction(rule_to_reaction(rule))
        except ReactionValidationError as err:
            _LOGGER.warning("ESP Cat rule %s produced an invalid reaction: %s", rule_id, err)
            return
        except PanelError as err:
            _LOGGER.debug("ESP Cat rule %s reaction not delivered: %s", rule_id, err)
            return
        if not result["dispatched"]:
            _LOGGER.debug("ESP Cat rule %s reaction suppressed: %s", rule_id, result["reason"])

    @callback
    def _handle_interval(self, _now: datetime) -> None:
        if not self._stopped:
            self._request_push()

    @callback
    def _request_push(self) -> None:
        if self._stopped:
            return
        self._push_requested = True
        if self._push_task is None or self._push_task.done():
            self._push_task = self.hass.async_create_task(self._push_loop())

    async def _push_loop(self) -> None:
        try:
            while self._push_requested and not self._stopped:
                self._push_requested = False
                await self.async_push(queued=True)
        finally:
            self._push_task = None
            if self._push_requested and not self._stopped:
                self._request_push()

    def _build_snapshot(self) -> dict[str, dict[str, object]]:
        snapshot: dict[str, dict[str, object]] = {}
        for entity_id in self._entity_ids:
            state = self.hass.states.get(entity_id)
            snapshot[entity_id] = {
                "state": state.state if state else "unknown",
                "attributes": dict(state.attributes) if state else {},
                "last_updated": state.last_updated if state else None,
                "last_changed": state.last_changed if state else None,
            }
        return snapshot

    async def _save_timers_if_changed(self) -> None:
        payload = self.timers.to_dict()
        if payload == self._last_saved:
            return
        try:
            await self._store.async_save(payload)
            self._last_saved = payload
        except (OSError, ValueError, TypeError) as err:
            _LOGGER.warning("Could not save ESP Cat panel timers: %s", err)

    async def _dashboard_path(self) -> str:
        now = dt_util.now()
        snapshot = self._build_snapshot()
        meeting_entity = self.config.get("meeting_entity")
        if not sensor_meeting(self.config) and meeting_entity and self.timers.last_session is None:
            attrs = snapshot.get(meeting_entity, {}).get("attributes")
            if isinstance(attrs, Mapping):
                start = parse_float(attrs.get("last_meeting_start"))
                end = parse_float(attrs.get("last_meeting_end"))
                ts = now.timestamp()
                if (
                    start is not None
                    and end is not None
                    and ts - LAST_SESSION_MAX_AGE <= start < end <= ts
                ):
                    self.timers.last_session = {"start": start, "end": end}
        await self.async_evolve_personality(now.timestamp(), self.personality_facts(now))
        features = self.capabilities.get("features", ()) if self.capabilities_negotiated else ()
        rooms = room_supported(self.config.get("room_theme"), features)
        segment = ""
        if caps_supports_widgets(self.capabilities, self.capabilities_negotiated):
            segment = format_widget_segment(
                self.config,
                snapshot,
                now,
                self.capabilities,
                rooms=rooms,
                profile=self.config["panel_widgets"],
            )
        path = build_panel_url(
            self.config,
            snapshot,
            now,
            self.timers,
            widget_segment=segment,
            seasonal_hats="seasonal_hats" in features,
            internet_status="internet_status" in features,
            rooms=rooms,
            idle_widgets=idle_history.idle_features(self.config) in features,
            weather_effects="weather_fx_v1" in features,
            quote_labels="quote_label_v1" in features,
            quote_precision="quote_pct_v2" in features,
            normalized=True,
        )
        if self._unsubs and not self._stopped:
            self._slide_timer.schedule(self.timers.slide_until, self._request_push)
        await self._save_timers_if_changed()
        return path

    async def _post_with_retry(self, path: str | None, *, queued: bool = False) -> None:
        last_error: PanelConnectionError | PanelResponseError | None = None
        for attempt, delay in enumerate((0.0, *RETRY_DELAYS)):
            if delay:
                await asyncio.sleep(delay)
            if path is None:
                if queued:
                    self._push_requested = False
                outgoing = await self._dashboard_path()
                if queued and attempt == 0 and self.connected and outgoing == self._last_dashboard:
                    return
            else:
                if self.meeting_active():
                    raise dispatch.MeetingActiveError
                outgoing = path
            if self._stopped:
                raise PanelConnectionError("stopped")
            try:
                await self.client.async_push(outgoing)
                if path is None:
                    self._last_dashboard = outgoing
                return
            except PanelAuthError:
                raise
            except (PanelConnectionError, PanelResponseError) as err:
                if path is not None and not dispatch.can_retry(self, err):
                    raise
                last_error = err
                _LOGGER.debug("ESP Cat %s attempt %s failed: %s", self.host_port, attempt + 1, err)
        if last_error is None:
            raise PanelConnectionError("No panel request attempted")
        raise last_error

    @callback
    def _handle_push_success(self) -> None:
        if self._failure_logged:
            _LOGGER.info("ESP Cat panel %s reachable again", self.host_port)
        else:
            _LOGGER.debug("ESP Cat panel %s push ok", self.host_port)
        self._failure_logged = False
        self.last_error = None
        self.last_error_kind = None
        self._set_connected(True)

    @callback
    def _handle_push_failure(self, kind: str, error: str) -> None:
        self.last_error = error
        self.last_error_kind = kind
        if not self._failure_logged:
            _LOGGER.warning("ESP Cat panel %s push failed (%s): %s", self.host_port, kind, error)
            self._failure_logged = True
        else:
            _LOGGER.debug("ESP Cat panel %s push still failing: %s", self.host_port, error)
        self._set_connected(False)

    async def _send_path(self, path: str | None, *, queued: bool = False) -> None:
        try:
            await self._post_with_retry(path, queued=queued)
        except PanelAuthError as err:
            self._handle_push_failure("auth", str(err))
            if not self._reauth_started:
                self._reauth_started = True
                self.entry.async_start_reauth(self.hass)
            raise
        except (PanelConnectionError, PanelResponseError) as err:
            kind = "connection" if isinstance(err, PanelConnectionError) else "response"
            self._handle_push_failure(kind, str(err))
            raise
        else:
            self._handle_push_success()

    async def async_push(self, *, raise_errors: bool = False, queued: bool = False) -> None:
        async with self._lock:
            if self._stopped:
                return
            if self._caps_retry_at is not None and time.monotonic() >= self._caps_retry_at:
                await self.async_refresh_capabilities()
            try:
                await self._send_path(None, queued=queued)
                if self.sent_slide != self.timers.slide_name:
                    self.sent_slide = self.timers.slide_name
                    self._notify_listeners()
            except PanelAuthError as err:
                if raise_errors:
                    raise ConfigEntryAuthFailed(
                        f"ESP Cat panel authentication failed: {err}"
                    ) from err
            except (PanelConnectionError, PanelResponseError) as err:
                if raise_errors:
                    raise ConfigEntryNotReady(
                        f"ESP Cat panel {self.host_port} is not ready: {err}"
                    ) from err

    @callback
    def _clear_active_reaction(self) -> None:
        if self._reaction_timer is not None:
            self._reaction_timer.cancel()
        self._reaction_timer = None
        self._active_priority = None
        self._active_until = None

    def _schedule_active_clear(self, delay_seconds: float) -> None:
        if self._reaction_timer is not None:
            self._reaction_timer.cancel()
        self._reaction_timer = self.hass.loop.call_later(delay_seconds, self._clear_active_reaction)

    async def async_dispatch_state(
        self,
        state_input: Mapping[str, object],
        *,
        preview: bool = False,
    ) -> dict[str, Any]:
        return await dispatch.async_dispatch_state(self, state_input, preview=preview)

    async def async_dispatch_reaction(
        self,
        reaction: Mapping[str, object] | None = None,
        *,
        flat: Mapping[str, object] | None = None,
        preview: bool = False,
    ) -> dict[str, Any]:
        return await dispatch.async_dispatch_reaction(self, reaction, flat=flat, preview=preview)

    async def async_send_reaction(
        self,
        reaction: Mapping[str, object] | None = None,
        *,
        flat: Mapping[str, object] | None = None,
    ) -> dict[str, Any]:
        return await self.async_dispatch_reaction(reaction, flat=flat)

    async def async_fetch_logs(self, level: str) -> str:
        return await self.client.async_fetch_logs(level)

    async def async_fetch_debug(self, section: str = "all") -> dict[str, object]:
        return await self.client.async_fetch_debug(section)

    async def async_stop(self) -> None:
        if self._stopped:
            return
        self._stopped = True
        self._slide_timer.cancel()
        await self.visitor.stop()
        self._push_requested = False
        task = self._push_task
        if task is not None and not task.done():
            task.cancel()
            with contextlib.suppress(asyncio.CancelledError):
                await task
        self._push_task = None
        self._clear_active_reaction()
        for unsub in self._unsubs:
            try:
                unsub()
            except RuntimeError, ValueError:
                _LOGGER.debug("ESP Cat unsubscribe failed", exc_info=True)
        self._unsubs.clear()
        async with self._lock:
            await self._save_timers_if_changed()
        await self._save_personality_if_changed()
        self._listeners.clear()


type ESPCatConfigEntry = ConfigEntry[ESPCatCoordinator]
