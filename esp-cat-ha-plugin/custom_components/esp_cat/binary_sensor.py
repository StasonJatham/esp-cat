from __future__ import annotations

from typing import override

from homeassistant.components.binary_sensor import (
    BinarySensorEntity,
)
from homeassistant.components.binary_sensor.const import BinarySensorDeviceClass
from homeassistant.const import EntityCategory
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .capabilities import caps_supports_widgets
from .coordinator import ESPCatConfigEntry, ESPCatCoordinator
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
            ESPCatConnectedSensor(coordinator, entry),
            ESPCatMeeting(coordinator, entry, "meeting", "meeting"),
            ESPCatWidgets(coordinator, entry, "widgets", "widgets"),
        ]
    )


class ESPCatConnectedSensor(ESPCatEntity, BinarySensorEntity):
    _attr_device_class: BinarySensorDeviceClass | None = BinarySensorDeviceClass.CONNECTIVITY
    _attr_entity_category: EntityCategory | None = EntityCategory.DIAGNOSTIC

    def __init__(self, coordinator: ESPCatCoordinator, entry: ESPCatConfigEntry) -> None:
        super().__init__(coordinator, entry, "connected", "connected")

    @property
    @override
    def extra_state_attributes(self) -> dict[str, str]:
        slide = self._coordinator.sent_slide
        return {"last_sent_slide": slide} if slide else {}

    @property
    @override
    def is_on(self) -> bool:
        return self._coordinator.connected


class ESPCatMeeting(ESPCatEntity, BinarySensorEntity):
    @property
    @override
    def is_on(self) -> bool:
        return self._coordinator.meeting_active()


class ESPCatWidgets(ESPCatEntity, BinarySensorEntity):
    _attr_entity_category: EntityCategory | None = EntityCategory.DIAGNOSTIC

    @property
    @override
    def is_on(self) -> bool:
        coordinator = self._coordinator
        return caps_supports_widgets(coordinator.capabilities, coordinator.capabilities_negotiated)
