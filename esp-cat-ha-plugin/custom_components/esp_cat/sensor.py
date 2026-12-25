from __future__ import annotations

from typing import override

from homeassistant.components.sensor import SensorEntity
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .capabilities import caps_supports_state_wire
from .coordinator import ESPCatConfigEntry
from .entity import ESPCatEntity

PARALLEL_UPDATES = 0


async def async_setup_entry(
    hass: HomeAssistant,
    entry: ESPCatConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    coordinator = entry.runtime_data
    async_add_entities(
        [
            ESPCatLastAction(coordinator, entry, "last_action", "last_action"),
            ESPCatActivity(coordinator, entry, "activity", "activity"),
            ESPCatProtocol(coordinator, entry, "protocol", "protocol"),
        ]
    )


class ESPCatLastAction(ESPCatEntity, SensorEntity):
    @property
    @override
    def native_value(self) -> str | None:
        actions = self._coordinator.personality.recent_actions
        return actions[-1] if actions else None


class ESPCatProtocol(ESPCatEntity, SensorEntity):
    _attr_entity_category: EntityCategory | None = EntityCategory.DIAGNOSTIC

    @property
    @override
    def native_value(self) -> str:
        coordinator = self._coordinator
        if caps_supports_state_wire(coordinator.capabilities, coordinator.capabilities_negotiated):
            return "v2"
        return "v1"


class ESPCatActivity(ESPCatEntity, SensorEntity):
    _attr_entity_category: EntityCategory | None = EntityCategory.DIAGNOSTIC
    _unrecorded_attributes = frozenset({"*"})

    @property
    @override
    def native_value(self) -> str | None:
        return self._coordinator.client.activity.current

    @property
    @override
    def extra_state_attributes(self) -> dict[str, object]:
        return self._coordinator.client.activity.snapshot(12)
