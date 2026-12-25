from __future__ import annotations

import uuid
from collections.abc import Mapping
from typing import Any, override

from homeassistant import config_entries
from homeassistant.config_entries import ConfigFlowResult
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import selector
from homeassistant.helpers.aiohttp_client import async_get_clientsession

from .api import PanelAuthError, PanelClient, PanelConnectionError, PanelResponseError
from .config_schema import (
    ai_schema,
    clean_entities,
    clean_panel,
    entities_schema,
    flatten_sections,
    panel_schema,
    rule_input_defaults,
    rule_schema,
    rule_select_schema,
    validate_ai_config,
    widget_slot_schema,
    widget_sources,
)
from .const import (
    CONF_AI_API_KEY,
    CONF_AI_BASE_URL,
    CONF_API_KEY,
    CONF_HOST,
    CONF_PANEL_WIDGETS,
    CONF_PORT,
    CONF_REACTION_RULES,
    CONFIG_ENTRY_VERSION,
    DEFAULT_PUSH_INTERVAL,
    DOMAIN,
)
from .credentials import resolve_key
from .protocol import (
    normalize_config,
    validate_entities_settings,
    validate_panel_settings,
)
from .rules import normalize_rule
from .validation import vol
from .widgets import (
    AREA_DEFAULTS,
    AREAS,
    FALLBACK_ENTITIES,
    LEGACY_SENSOR_OFFSET,
    SECOND_FIELDS,
    SLOT_FIELDS,
    SLOT_POSITIONS,
    clean_widgets_settings,
    default_profile,
    format_value,
    validate_widget_slot,
)


async def _validate_connection(
    hass: HomeAssistant, host: str, port: int, api_key: str
) -> dict[str, str]:
    try:
        api_key = await resolve_key(hass, api_key)
    except ValueError:
        return {CONF_API_KEY: "invalid_key"}
    client = PanelClient(async_get_clientsession(hass), host, port, api_key)
    try:
        await client.async_validate()
    except PanelAuthError:
        return {"base": "invalid_auth"}
    except PanelConnectionError:
        return {"base": "cannot_connect"}
    except PanelResponseError:
        return {"base": "invalid_response"}
    return {}


class ESPcatConfigFlow(config_entries.ConfigFlow, domain=DOMAIN):
    VERSION = CONFIG_ENTRY_VERSION

    @override
    async def async_step_user(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        errors: dict[str, str] = {}
        draft = clean_panel(user_input) if user_input is not None else {}
        if user_input is not None:
            errors = validate_panel_settings(
                draft[CONF_HOST],
                draft[CONF_PORT],
                draft[CONF_API_KEY],
                DEFAULT_PUSH_INTERVAL,
            )
            if not errors:
                errors = await _validate_connection(
                    self.hass, draft[CONF_HOST], draft[CONF_PORT], draft[CONF_API_KEY]
                )
            if not errors:
                unique_id = f"{draft[CONF_HOST]}:{draft[CONF_PORT]}"
                await self.async_set_unique_id(unique_id)
                self._abort_if_unique_id_configured()
                profile = default_profile()
                profile["1"]["type"] = "weather"
                profile["2"]["type"] = "wifi_rssi"
                draft[CONF_PANEL_WIDGETS] = profile
                return self.async_create_entry(
                    title=f"ESP Cat Panel ({draft[CONF_HOST]}:{draft[CONF_PORT]})",
                    data=draft,
                )
        return self.async_show_form(
            step_id="user",
            data_schema=panel_schema(draft),
            errors=errors,
        )

    async def async_step_reconfigure(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reconfigure_entry()
        errors: dict[str, str] = {}
        draft = clean_panel(user_input) if user_input is not None else clean_panel(entry.data)
        if user_input is not None:
            errors = validate_panel_settings(
                draft[CONF_HOST],
                draft[CONF_PORT],
                draft[CONF_API_KEY],
                DEFAULT_PUSH_INTERVAL,
            )
            if not errors:
                unique_id = f"{draft[CONF_HOST]}:{draft[CONF_PORT]}"
                existing = self.hass.config_entries.async_entry_for_domain_unique_id(
                    DOMAIN, unique_id
                )
                if existing is not None and existing.entry_id != entry.entry_id:
                    errors["base"] = "already_configured"
                else:
                    errors = await _validate_connection(
                        self.hass, draft[CONF_HOST], draft[CONF_PORT], draft[CONF_API_KEY]
                    )
                    if not errors:
                        return self.async_update_reload_and_abort(
                            entry,
                            unique_id=unique_id,
                            title=f"ESP Cat Panel ({draft[CONF_HOST]}:{draft[CONF_PORT]})",
                            data_updates=draft,
                        )
        return self.async_show_form(
            step_id="reconfigure",
            data_schema=panel_schema(draft),
            errors=errors,
            description_placeholders={
                "host": f"{draft.get(CONF_HOST, '')}:{draft.get(CONF_PORT, '')}"
            },
        )

    async def async_step_reauth(self, entry_data: Mapping[str, object]) -> ConfigFlowResult:
        return await self.async_step_reauth_confirm()

    async def async_step_reauth_confirm(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        entry = self._get_reauth_entry()
        errors: dict[str, str] = {}
        draft_key = ""
        if user_input is not None:
            draft_key = str(user_input.get(CONF_API_KEY, "")).strip()
            if not draft_key:
                errors[CONF_API_KEY] = "invalid_key"
            else:
                errors = await _validate_connection(
                    self.hass,
                    entry.data[CONF_HOST],
                    int(entry.data[CONF_PORT]),
                    draft_key,
                )
                if not errors:
                    await self.async_set_unique_id(entry.unique_id)
                    self._abort_if_unique_id_mismatch(reason="unique_id_mismatch")
                    return self.async_update_reload_and_abort(
                        entry,
                        data_updates={CONF_API_KEY: draft_key},
                        reload_even_if_entry_is_unchanged=False,
                    )
        return self.async_show_form(
            step_id="reauth_confirm",
            data_schema=vol.Schema(
                {
                    vol.Required(CONF_API_KEY): selector.TextSelector(
                        selector.TextSelectorConfig(type=selector.TextSelectorType.PASSWORD)
                    )
                }
            ),
            errors=errors,
            description_placeholders={"host": str(entry.data.get(CONF_HOST, ""))},
        )

    @staticmethod
    @callback
    @override
    def async_get_options_flow(
        config_entry: config_entries.ConfigEntry[object],
    ) -> ESPcatOptionsFlow:
        return ESPcatOptionsFlow()


class ESPcatOptionsFlow(config_entries.OptionsFlow):
    def __init__(self) -> None:
        super().__init__()
        self._draft: dict[str, Any] | None = None
        self._editing_rule_id: str | None = None
        self._editing_widget_slot: int | None = None

    def _current_draft(self) -> dict[str, Any]:
        if self._draft is None:
            current = normalize_config(self.config_entry.data, self.config_entry.options)
            self._draft = clean_entities(current)
        return self._draft

    async def async_step_init(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._current_draft()
        return self.async_show_menu(
            step_id="init",
            menu_options=["entities", "widgets", "ai", "rules", "save"],
        )

    async def async_step_save(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        draft = self._current_draft()
        options = clean_entities(draft)
        return self.async_create_entry(title="", data=options)

    async def async_step_entities(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        draft = self._current_draft()
        errors: dict[str, str] = {}
        if user_input is not None:
            previous = draft
            submitted = user_input.copy()
            sources = submitted.pop("sources", None)
            draft = {**draft, **flatten_sections(submitted)}
            errors = validate_entities_settings(draft)
            if not errors:
                widgets = clean_widgets_settings(draft)
                for slot, key in enumerate(FALLBACK_ENTITIES, LEGACY_SENSOR_OFFSET):
                    widget = widgets[str(slot)]
                    if (
                        widget["type"] == "sensor"
                        and widget["entity_id"] == previous[key]
                        and draft[key] != previous[key]
                    ):
                        widget["entity_id"] = ""
                if sources is not None:
                    for field in widget_sources(previous):
                        widgets[field.removeprefix("source_")]["entity_id"] = sources.get(field, "")
                draft[CONF_PANEL_WIDGETS] = widgets
                self._draft = clean_entities(draft)
                return await self.async_step_init()
        readings = {}
        for key in FALLBACK_ENTITIES:
            state = self.hass.states.get(draft[key]) if draft[key] else None
            readings[key] = format_value(state.state) if state else "-"
        return self.async_show_form(
            step_id="entities",
            description_placeholders=readings,
            data_schema=entities_schema(draft),
            errors=errors,
        )

    async def async_step_widgets(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        self._current_draft()
        return self.async_show_menu(
            step_id="widgets",
            menu_options=[*(f"slot_{slot}" for slot in AREAS), "back"],
        )

    async def _async_step_widget_slot(
        self, slot: int, user_input: dict[str, Any] | None
    ) -> ConfigFlowResult:
        draft = self._current_draft()
        raw_widgets = draft.get(CONF_PANEL_WIDGETS)
        widgets = clean_widgets_settings({CONF_PANEL_WIDGETS: raw_widgets})
        slot_key = str(slot)
        values = dict(widgets[slot_key])
        secondary = widgets[str(slot + 1)] if slot in (5, 7) else None
        if secondary is not None:
            values.update({f"second_{key}": secondary[key] for key in SECOND_FIELDS})
        errors: dict[str, str] = {}
        if user_input is not None:
            updated = dict(values)
            user_input = user_input.copy()
            for name in ("entity_id", "alert_entity", "second_entity_id", "second_alert_entity"):
                if name in values:
                    user_input.setdefault(name, "")
            for field in SLOT_FIELDS:
                if field in user_input and user_input[field] is not None:
                    updated[field] = user_input[field]
            errors = validate_widget_slot(updated, slot)
            if secondary is not None:
                for key in SECOND_FIELDS:
                    name = f"second_{key}"
                    if name in user_input:
                        secondary[key] = user_input[name]
                        updated[name] = user_input[name]
                secondary["type"] = "sensor"
                secondary["enabled"] = bool(
                    updated["enabled"] and updated["type"] == "sensor" and secondary["enabled"]
                )
                if secondary["enabled"]:
                    errors.update(
                        {
                            f"second_{k}": v
                            for k, v in validate_widget_slot(secondary, slot + 1).items()
                        }
                    )
            if not errors:
                widgets[slot_key] = updated
                draft[CONF_PANEL_WIDGETS] = widgets
                self._editing_widget_slot = None
                self._draft = clean_entities(draft)
                return await self.async_step_widgets()
            values = updated
        return self.async_show_form(
            step_id="widget_edit",
            data_schema=widget_slot_schema(values, slot),
            errors=errors,
            description_placeholders={
                "slot": str(slot),
                "position": SLOT_POSITIONS[slot],
                "default_type": AREA_DEFAULTS[slot],
            },
        )

    async def async_step_widget_edit(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        if self._editing_widget_slot is None:
            return await self.async_step_widgets()
        return await self._async_step_widget_slot(self._editing_widget_slot, user_input)

    async def async_step_slot_0(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 0
        return await self._async_step_widget_slot(0, user_input)

    async def async_step_slot_1(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 1
        return await self._async_step_widget_slot(1, user_input)

    async def async_step_slot_2(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 2
        return await self._async_step_widget_slot(2, user_input)

    async def async_step_slot_3(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 3
        return await self._async_step_widget_slot(3, user_input)

    async def async_step_slot_4(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 4
        return await self._async_step_widget_slot(4, user_input)

    async def async_step_slot_5(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 5
        return await self._async_step_widget_slot(5, user_input)

    async def async_step_slot_7(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._editing_widget_slot = 7
        return await self._async_step_widget_slot(7, user_input)

    async def async_step_ai(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        draft = self._current_draft()
        errors: dict[str, str] = {}
        if user_input is not None:
            candidate = {**draft, **{k: v for k, v in user_input.items() if v is not None}}
            key = str(user_input.get(CONF_AI_API_KEY) or "").strip()
            if not key and candidate.get(CONF_AI_BASE_URL) == draft.get(CONF_AI_BASE_URL):
                key = str(draft.get(CONF_AI_API_KEY) or "")
            candidate[CONF_AI_API_KEY] = "" if key == "-" else key
            draft = candidate
            errors = validate_ai_config(draft)
            try:
                await resolve_key(self.hass, draft[CONF_AI_API_KEY], ai=True)
            except ValueError:
                errors[CONF_AI_API_KEY] = "invalid_key"
            if not errors:
                self._draft = clean_entities(draft)
                return await self.async_step_init()
        return self.async_show_form(
            step_id="ai",
            data_schema=ai_schema(draft),
            errors=errors,
        )

    async def async_step_rules(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        self._current_draft()
        return self.async_show_menu(
            step_id="rules",
            menu_options=["add_rule", "edit_rule", "delete_rule", "back"],
        )

    async def async_step_back(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        return await self.async_step_init()

    def _new_rule_id(self, rules: list[dict[str, Any]]) -> str:
        existing = {str(rule.get("id")) for rule in rules}
        candidate = f"rule_{uuid.uuid4().hex[:8]}"
        while candidate in existing:
            candidate = f"rule_{uuid.uuid4().hex[:8]}"
        return candidate

    async def async_step_add_rule(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        draft = self._current_draft()
        defaults = rule_input_defaults()
        raw = {**defaults, **(user_input or {})}
        errors: dict[str, str] = {}
        if user_input is not None:
            rules = draft.get(CONF_REACTION_RULES)
            rule_list = rules if isinstance(rules, list) else []
            rule, errors = normalize_rule(raw, fallback_id=self._new_rule_id(rule_list))
            if not errors:
                draft[CONF_REACTION_RULES] = [*rule_list, rule]
                self._draft = draft
                return await self.async_step_rules()
        return self.async_show_form(
            step_id="add_rule",
            data_schema=rule_schema(raw),
            errors=errors,
        )

    async def async_step_edit_rule(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        draft = self._current_draft()
        rules = draft.get(CONF_REACTION_RULES)
        rule_list: list[dict[str, Any]] = rules if isinstance(rules, list) else []
        if not rule_list:
            self._editing_rule_id = None
            return await self.async_step_rules()
        if self._editing_rule_id is None:
            errors: dict[str, str] = {}
            if user_input is not None:
                selected = str(user_input.get("rule_id") or "")
                existing = next(
                    (rule for rule in rule_list if str(rule.get("id")) == selected), None
                )
                if existing is None:
                    errors["rule_id"] = "invalid_rule_id"
                else:
                    self._editing_rule_id = selected
                    return self.async_show_form(
                        step_id="edit_rule",
                        data_schema=rule_schema(existing),
                    )
            return self.async_show_form(
                step_id="edit_rule",
                data_schema=rule_select_schema(rule_list),
                errors=errors,
            )
        current = next(
            (rule for rule in rule_list if str(rule.get("id")) == self._editing_rule_id),
            None,
        )
        if current is None:
            self._editing_rule_id = None
            return await self.async_step_rules()
        errors = {}
        raw = {**current, **(user_input or {}), "id": current.get("id")}
        if user_input is not None:
            rule, errors = normalize_rule(raw, fallback_id=str(current.get("id")))
            if not errors:
                draft[CONF_REACTION_RULES] = [
                    rule if str(item.get("id")) == self._editing_rule_id else item
                    for item in rule_list
                ]
                self._editing_rule_id = None
                self._draft = draft
                return await self.async_step_rules()
        return self.async_show_form(
            step_id="edit_rule",
            data_schema=rule_schema(raw),
            errors=errors,
        )

    async def async_step_delete_rule(
        self, user_input: dict[str, Any] | None = None
    ) -> ConfigFlowResult:
        draft = self._current_draft()
        rules = draft.get(CONF_REACTION_RULES)
        rule_list: list[dict[str, Any]] = rules if isinstance(rules, list) else []
        if not rule_list:
            return await self.async_step_rules()
        errors: dict[str, str] = {}
        if user_input is not None:
            selected = str(user_input.get("rule_id") or "")
            if not any(str(rule.get("id")) == selected for rule in rule_list):
                errors["rule_id"] = "invalid_rule_id"
            else:
                draft[CONF_REACTION_RULES] = [
                    rule for rule in rule_list if str(rule.get("id")) != selected
                ]
                self._draft = draft
                return await self.async_step_rules()
        return self.async_show_form(
            step_id="delete_rule",
            data_schema=rule_select_schema(rule_list),
            errors=errors,
        )
