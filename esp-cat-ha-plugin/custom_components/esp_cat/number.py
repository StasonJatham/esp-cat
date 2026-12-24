from __future__ import annotations

from typing import override

from homeassistant.components.number import NumberEntity, NumberMode
from homeassistant.const import PERCENTAGE, EntityCategory, UnitOfTime
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .const import CONF_PUSH_INTERVAL, MAX_PUSH_INTERVAL, MIN_PUSH_INTERVAL
from .coordinator import ESPCatConfigEntry
from .entity import ESPCatEntity
from .personality import METRIC_NAMES

PARALLEL_UPDATES = 1


async def async_setup_entry(
    hass: HomeAssistant,
    entry: ESPCatConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    async_add_entities([ESPCatInterval(entry), *(ESPCatMetric(entry, key) for key in METRIC_NAMES)])


class ESPCatInterval(ESPCatEntity, NumberEntity):
    _attr_entity_category: EntityCategory | None = EntityCategory.CONFIG
    _attr_native_min_value: float = MIN_PUSH_INTERVAL
    _attr_native_max_value: float = MAX_PUSH_INTERVAL
    _attr_native_step: float = 1
    _attr_native_unit_of_measurement: str | None = UnitOfTime.SECONDS
    _attr_mode = NumberMode.BOX

    def __init__(self, entry: ESPCatConfigEntry) -> None:
        super().__init__(entry.runtime_data, entry, CONF_PUSH_INTERVAL, CONF_PUSH_INTERVAL)
        self._attr_native_value = self._coordinator.config[CONF_PUSH_INTERVAL]

    @override
    async def async_set_native_value(self, value: float) -> None:
        entry = self._coordinator.entry
        self.hass.config_entries.async_update_entry(
            entry, options={**entry.options, CONF_PUSH_INTERVAL: int(value)}
        )


class ESPCatMetric(ESPCatEntity, NumberEntity):
    _attr_native_min_value: float = 0
    _attr_native_max_value: float = 100
    _attr_native_step: float = 1
    _attr_native_unit_of_measurement: str | None = PERCENTAGE
    _attr_mode = NumberMode.SLIDER

    def __init__(self, entry: ESPCatConfigEntry, key: str) -> None:
        super().__init__(entry.runtime_data, entry, key, key)
        self._key = key

    @property
    @override
    def native_value(self) -> float:
        return round(self._coordinator.personality.metrics[self._key])

    @override
    async def async_set_native_value(self, value: float) -> None:
        await self._coordinator.async_update_personality({self._key: value})
