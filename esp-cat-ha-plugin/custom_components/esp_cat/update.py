from __future__ import annotations

import asyncio
import logging
from asyncio import sleep
from datetime import timedelta
from pathlib import Path
from typing import Any, override

from homeassistant.components.update import UpdateDeviceClass, UpdateEntity, UpdateEntityFeature
from homeassistant.const import STATE_ON, STATE_UNAVAILABLE, STATE_UNKNOWN
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import HomeAssistantError
from homeassistant.helpers.entity_platform import AddConfigEntryEntitiesCallback

from .api import PanelConnectError, PanelConnectionError, PanelError
from .const import DOMAIN
from .coordinator import ESPCatConfigEntry
from .entity import ESPCatEntity
from .ota import Release, attempt_store, read_release

PARALLEL_UPDATES = 1
SCAN_INTERVAL = timedelta(hours=1)
_LOGGER = logging.getLogger(__name__)


async def async_setup_entry(
    hass: HomeAssistant,
    entry: ESPCatConfigEntry,
    async_add_entities: AddConfigEntryEntitiesCallback,
) -> None:
    async_add_entities([PanelFirmware(hass, entry)])


class PanelFirmware(ESPCatEntity, UpdateEntity):
    _attr_device_class: UpdateDeviceClass | None = UpdateDeviceClass.FIRMWARE
    _attr_supported_features = UpdateEntityFeature.INSTALL | UpdateEntityFeature.PROGRESS
    _attr_should_poll = True

    def __init__(self, hass: HomeAssistant, entry: ESPCatConfigEntry) -> None:
        super().__init__(entry.runtime_data, entry, "firmware", "firmware")
        self._entry = entry
        self._root = Path(hass.config.config_dir)
        self._attempt = attempt_store(hass, entry.entry_id)
        self._attr_auto_update = entry.options.get("firmware_auto_update") is True
        self._signature: str | None = None
        self._error: str | None = None

    @property
    @override
    def available(self) -> bool:
        return self._coordinator.connected and self.installed_version is not None

    @property
    @override
    def extra_state_attributes(self) -> dict[str, str]:
        return {"last_error": self._error} if self._error else {}

    @override
    async def async_added_to_hass(self) -> None:
        await super().async_added_to_hass()
        await self.async_update()

    def _meeting_blocked(self) -> bool:
        entity_id = self._coordinator.config.get("meeting_entity")
        if not entity_id:
            return False
        state = self.hass.states.get(entity_id)
        return (
            state is None
            or state.state in ("", STATE_UNAVAILABLE, STATE_UNKNOWN)
            or self._coordinator.meeting_active()
        )

    async def _read(self, payload: bool) -> Release | None:
        return await self.hass.async_add_executor_job(
            read_release, self._root, self._entry.entry_id, payload
        )

    def _record_failure(self, reason: str) -> None:
        if self._error != reason:
            _LOGGER.error("ESP Cat firmware check failed (%s)", reason)
        self._error = reason

    async def _status(self) -> tuple[str, bool, bool, str]:
        try:
            return await self._coordinator.client.async_ota_status()
        except PanelConnectionError:
            await sleep(0.35)
            return await self._coordinator.client.async_ota_status()

    async def async_update(self) -> None:
        if not self._coordinator.connected:
            return
        try:
            release = await self._read(False)
            if release is None:
                self._attr_installed_version = self._attr_latest_version = None
                self._signature = self._error = None
                return
            async with self._coordinator.transfer_lock:
                if self.in_progress:
                    return
                current, ready, confirmed, key = await self._status()
            if key != release.key_id:
                raise ValueError("wrong_key")
        except (OSError, ValueError, PanelError) as err:
            self._attr_latest_version = None
            self._signature = None
            reason = type(err).__name__ if isinstance(err, OSError) else str(err)
            self._record_failure(reason)
            return
        self._attr_installed_version = current
        self._attr_latest_version = release.version or current
        self._signature = release.signature
        self._error = None
        if (
            self.auto_update
            and ready
            and confirmed
            and self.state == STATE_ON
            and not self._meeting_blocked()
        ):
            if (await self._attempt.async_load() or {}).get("signature") == release.signature:
                self._error = "manual_retry_required"
                return
            _ = self._entry.async_create_background_task(
                self.hass, self._automatic(), "ESP Cat OTA", eager_start=False
            )

    async def _automatic(self) -> None:
        if self.in_progress or self._meeting_blocked():
            return
        try:
            await self.async_install_with_progress(self.latest_version, False)
        except HomeAssistantError:
            if self._error == "meeting":
                self._error = None
                self.async_write_ha_state()
                return
        else:
            return
        _LOGGER.error("ESP Cat automatic firmware update failed (%s)", self._error)

    @override
    async def async_install(self, version: str | None, backup: bool, **kwargs: Any) -> None:
        if self.in_progress:
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="firmware_failed",
                translation_placeholders={"reason": "busy"},
            )
        self._attr_in_progress = True
        self.async_write_ha_state()
        try:
            await self._install(version or self.latest_version)
        except (OSError, ValueError, PanelError) as err:
            self._error = type(err).__name__ if isinstance(err, OSError) else str(err)
            raise HomeAssistantError(
                translation_domain=DOMAIN,
                translation_key="firmware_failed",
                translation_placeholders={"reason": self._error},
            ) from None
        finally:
            self._attr_in_progress = False
            self.async_write_ha_state()

    async def _restore_attempt(self, previous: dict[str, str] | None) -> None:
        if previous is None:
            await self._attempt.async_remove()
        else:
            await self._attempt.async_save(previous)

    async def _install(self, version: str | None) -> None:
        coordinator = self._coordinator
        client = coordinator.client
        release = await self._read(True)
        if (
            not version
            or not release
            or not release.signature
            or release.version != version
            or release.signature != self._signature
        ):
            raise ValueError("release_changed")
        async with coordinator.transfer_lock, client.ota_lock:
            current, ready, confirmed, key = await self._status()
            if (
                not confirmed
                or not ready
                or key != release.key_id
                or not self.version_is_newer(version, current)
            ):
                raise ValueError("panel_not_ready")
            previous = await self._attempt.async_load()
            if self._meeting_blocked():
                raise ValueError("meeting")
            await self._attempt.async_save({"signature": release.signature})
            if self._meeting_blocked():
                await self._restore_attempt(previous)
                raise ValueError("meeting")
            try:
                await client.async_ota_install(release.payload)
            except PanelConnectError:
                await self._restore_attempt(previous)
                raise
            except PanelConnectionError:
                pass
        await sleep(4)
        await coordinator.async_push()
        async with asyncio.timeout(90):
            while True:
                try:
                    current, _, confirmed, key = await client.async_ota_status()
                except PanelError:
                    pass
                else:
                    if key != release.key_id:
                        raise ValueError("wrong_key")
                    if current == version and confirmed:
                        break
                await sleep(3)
        self._attr_installed_version = self._attr_latest_version = current
        self._signature = release.signature
        self._error = None
        await coordinator.async_refresh_capabilities()
