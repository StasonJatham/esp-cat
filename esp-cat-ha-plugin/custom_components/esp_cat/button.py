from __future__ import annotations

from typing import override

from homeassistant.components.button import ButtonEntity
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import PanelError
from .const import DOMAIN
from .coordinator import ESPCatConfigEntry
from .entity import ESPCatEntity
from .panel_services import panel_error
from .reaction import ReactionValidationError

PARALLEL_UPDATES = 1
REACTIONS = {"wave": "happy", "eat": "happy", "purr": "loved", "dance": "excited"}


async def async_setup_entry(
    hass: HomeAssistant,
    entry: ESPCatConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    async_add_entities(ESPCatReaction(entry, action) for action in REACTIONS)


class ESPCatReaction(ESPCatEntity, ButtonEntity):
    def __init__(self, entry: ESPCatConfigEntry, action: str) -> None:
        super().__init__(entry.runtime_data, entry, action, action)
        self._action = action

    @property
    @override
    def available(self) -> bool:
        return self._coordinator.connected and not self._coordinator.meeting_active()

    @override
    async def async_press(self) -> None:
        context = self._context
        try:
            result = await self._coordinator.async_dispatch_reaction(
                {"action": self._action, "emotion": REACTIONS[self._action]}, social=True
            )
            await self._coordinator.async_learn_manual(context, result, self._action)
        except PanelError as err:
            raise panel_error(err, self._coordinator.host_port) from err
        except ReactionValidationError as err:
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="invalid_reaction",
                translation_placeholders={"error": str(err)},
            ) from err
        if not result["dispatched"]:
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="reaction_suppressed",
                translation_placeholders={"reason": str(result["reason"])},
            )
