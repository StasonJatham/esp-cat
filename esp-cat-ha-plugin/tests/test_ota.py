from __future__ import annotations

import asyncio
import hashlib
import json
from datetime import timedelta
from pathlib import Path
from unittest.mock import AsyncMock, patch

import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from homeassistant.core import HomeAssistant, State
from homeassistant.exceptions import HomeAssistantError
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.entity_component import async_update_entity

from custom_components.esp_cat.api import (
    PanelClient,
    PanelConnectError,
    PanelConnectionError,
    PanelResponseError,
)
from custom_components.esp_cat.config_schema import clean_entities
from custom_components.esp_cat.ota import HEADER, MAX_IMAGE, attempt_store, read_release
from custom_components.esp_cat.update import SCAN_INTERVAL

from .integration_support import _add_entry, _FakeRequestSession, _flat_options, _setup_with_push


def test_firmware_poll_interval() -> None:
    assert timedelta(hours=1) == SCAN_INTERVAL


def _state(hass: HomeAssistant, name: str) -> State:
    state = hass.states.get(name)
    assert state
    return state


def _stage(root: Path, entry_id: str, size: int = 4100) -> tuple[str, bytes]:
    folder = root / "esp_cat" / "firmware"
    folder.mkdir(parents=True, exist_ok=True)
    key = Ed25519PrivateKey.generate()
    pub = key.public_key().public_bytes_raw()
    header = HEADER.pack(b"ESPCAT01", 0, 17, 1, bytes(2), size, bytes(8), bytes(32), bytes(4))
    body = header + key.sign(header) + bytes(4100 + 32)
    (folder / f"{entry_id}.pub").write_bytes(pub)
    (folder / f"{entry_id}.ota").write_bytes(body)
    return hashlib.sha256(pub).hexdigest()[:16], body


def test_signed_header_and_block_bounds(tmp_path: Path) -> None:
    assert read_release(tmp_path, "panel", True) is None
    key, payload = _stage(tmp_path, "panel")
    release = read_release(tmp_path, "panel", False)
    assert release and release.key_id == key and release.version == "0.17.1"
    assert not release.payload
    path = tmp_path / "esp_cat/firmware/panel.ota"
    for broken in (payload[:120], payload[:-1], payload + b"X", b"Z" + payload[1:]):
        path.write_bytes(broken)
        with pytest.raises(ValueError, match=r"truncated|invalid_length|invalid_signature"):
            read_release(tmp_path, "panel", True)
    for size in (108, 4097, MAX_IMAGE + 4):
        _stage(tmp_path, "panel", size)
        with pytest.raises(ValueError, match="invalid_header"):
            read_release(tmp_path, "panel", True)
    path.unlink()
    path.symlink_to(path.with_suffix(".pub"))
    with pytest.raises(ValueError, match="unsafe_path"):
        read_release(tmp_path, "panel", True)
    assert not clean_entities({})["firmware_auto_update"]
    assert clean_entities({"firmware_auto_update": True})["firmware_auto_update"]
    assert not clean_entities({"firmware_auto_update": "true"})["firmware_auto_update"]


async def test_ota_transport() -> None:
    status = {"version": "0.17.0", "ready": True, "confirmed": True, "key_id": "ab" * 8}
    session = _FakeRequestSession(200, json.dumps(status))
    client = PanelClient(session, "panel", 8080, "test-key")
    assert await client.async_ota_status() == ("0.17.0", True, True, "ab" * 8)
    for version in ("65536.0.0", "1.02.3", "2.0.99999"):
        bad = _FakeRequestSession(200, json.dumps({**status, "version": version}))
        with pytest.raises(PanelResponseError, match="invalid_ota_status"):
            await PanelClient(bad, "panel", 8080, "test-key").async_ota_status()
    with pytest.raises(PanelResponseError, match="invalid_ota_ack"):
        await client.async_ota_install(b"test")
    session = _FakeRequestSession(200, '{"accepted":true}')
    client = PanelClient(session, "panel", 8080, "test-key")
    await client.async_ota_install(b"test")
    method, url, kw = session.calls[-1]
    assert (method, url) == ("POST", "http://panel:8080/ota")
    assert kw["data"] == b"test" and not kw["allow_redirects"]
    assert kw["headers"] == {"Content-Type": "application/octet-stream", "X-Panel-Key": "test-key"}
    with pytest.raises(PanelResponseError):
        await PanelClient(_FakeRequestSession(200, "{}"), "panel", 8080, "k").async_ota_status()
    with pytest.raises(PanelResponseError):
        await PanelClient(_FakeRequestSession(409, ""), "panel", 8080, "k").async_ota_install(
            b"test"
        )


async def test_manual_install_after_rejection_and_boot_confirmation(
    hass: HomeAssistant, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(hass.config, "config_dir", str(tmp_path))
    entry = await _add_entry(hass, options=_flat_options())
    key, payload = await hass.async_add_executor_job(_stage, tmp_path, entry.entry_id)
    current = ("0.17.0", True, True, key)
    status = AsyncMock(return_value=current)
    with patch.object(PanelClient, "async_ota_status", status):
        coordinator, push = await _setup_with_push(hass, entry, monkeypatch)
        name = er.async_get(hass).async_get_entity_id(
            "update", "esp_cat", f"{entry.entry_id}_firmware"
        )
        assert name
        assert _state(hass, name).state == "on"
        assert not _state(hass, name).attributes["auto_update"]
        status.side_effect = [PanelConnectionError("ClientConnectorError"), current]
        with patch("custom_components.esp_cat.update.sleep", AsyncMock()) as pause:
            await async_update_entity(hass, name)
        pause.assert_awaited_once_with(0.35)
        assert _state(hass, name).state == "on"
        assert "last_error" not in _state(hass, name).attributes
        status.side_effect = None
        upload = AsyncMock(side_effect=PanelResponseError("ota_install_500"))
        monkeypatch.setattr(coordinator.client, "async_ota_install", upload)

        async def install() -> None:
            await hass.services.async_call("update", "install", {"entity_id": name}, blocking=True)

        hass.states.async_set("binary_sensor.meeting", "off")
        for bad in [
            ("0.17.0", True, True, "bc" * 8),
            ("0.17.1", True, True, key),
            ("0.17.0", True, False, key),
        ]:
            status.return_value = bad
            with pytest.raises(HomeAssistantError):
                await install()
        status.return_value = current
        for state in ("on", "unknown", "unavailable"):
            hass.states.async_set("binary_sensor.meeting", state)
            with pytest.raises(HomeAssistantError):
                await install()
        upload.assert_not_awaited()
        hass.states.async_set("binary_sensor.meeting", "off")
        attempts = attempt_store(hass, entry.entry_id)
        upload.side_effect = PanelConnectError("connect")
        with pytest.raises(HomeAssistantError):
            await install()
        assert await attempts.async_load() is None
        upload.reset_mock()
        upload.side_effect = PanelResponseError("ota_install_500")
        with pytest.raises(HomeAssistantError):
            await install()
        assert await attempts.async_load()
        upload.assert_awaited_once_with(payload)
        assert not coordinator.transfer_lock.locked()
        upload.side_effect = None
        status.side_effect = [current, ("0.17.1", False, False, key), ("0.17.1", True, True, key)]
        with patch("custom_components.esp_cat.update.sleep", AsyncMock()):
            await install()
        assert upload.await_count == 2
        push.assert_awaited()
        assert _state(hass, name).attributes["installed_version"] == "0.17.1"
        assert _state(hass, name).state == "off"


@pytest.mark.expected_log("update", "ERROR", "ESP Cat automatic firmware update failed", 1)
async def test_auto_install_once_across_polls_and_reload(
    hass: HomeAssistant, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(hass.config, "config_dir", str(tmp_path))
    entry = await _add_entry(hass, options=_flat_options(firmware_auto_update=True))
    key, payload = await hass.async_add_executor_job(_stage, tmp_path, entry.entry_id)
    hass.states.async_set("binary_sensor.meeting", "on")
    posted = asyncio.Event()

    async def reject(data: bytes) -> None:
        assert data == payload
        posted.set()
        raise PanelResponseError("ota_install_500")

    status = AsyncMock(return_value=("0.17.0", True, True, key))
    upload = AsyncMock(side_effect=reject)
    with (
        patch.object(PanelClient, "async_ota_status", status),
        patch.object(PanelClient, "async_ota_install", upload),
        patch.object(PanelClient, "async_push", AsyncMock()),
    ):
        assert await hass.config_entries.async_setup(entry.entry_id)
        await hass.async_block_till_done()
        name = er.async_get(hass).async_get_entity_id(
            "update", "esp_cat", f"{entry.entry_id}_firmware"
        )
        assert name
        assert _state(hass, name).attributes["auto_update"]
        upload.assert_not_awaited()
        hass.states.async_set("binary_sensor.meeting", "off")
        await async_update_entity(hass, name)
        await asyncio.wait_for(posted.wait(), timeout=3)
        await async_update_entity(hass, name)
        assert await hass.config_entries.async_reload(entry.entry_id)
        await hass.async_block_till_done()
        assert _state(hass, name).attributes["last_error"] == "manual_retry_required"
        upload.assert_awaited_once_with(payload)


@pytest.mark.parametrize("prior", [False, True])
async def test_meeting_during_attempt_save_defers_without_consuming_retry(
    hass: HomeAssistant, tmp_path: Path, monkeypatch: pytest.MonkeyPatch, *, prior: bool
) -> None:
    monkeypatch.setattr(hass.config, "config_dir", str(tmp_path))
    entry = await _add_entry(hass, options=_flat_options(firmware_auto_update=True))
    key, payload = await hass.async_add_executor_job(_stage, tmp_path, entry.entry_id)
    store = attempt_store(hass, entry.entry_id)
    previous = {"signature": "older"} if prior else {}
    if previous:
        await store.async_save(previous)
    hass.states.async_set("binary_sensor.meeting", "off")
    status = AsyncMock(return_value=("0.17.0", True, True, key))

    async def upload(data: bytes) -> None:
        assert data == payload
        status.return_value = ("0.17.1", True, True, key)

    save = store.async_save

    async def interrupt(record: dict[str, str]) -> None:
        await save(record)
        hass.states.async_set("binary_sensor.meeting", "on")

    with (
        patch("custom_components.esp_cat.update.attempt_store", return_value=store),
        patch.object(PanelClient, "async_ota_status", status),
        patch.object(PanelClient, "async_ota_install", AsyncMock(side_effect=upload)) as send,
        patch.object(PanelClient, "async_push", AsyncMock()),
        patch("custom_components.esp_cat.update.sleep", AsyncMock()),
    ):
        with patch.object(store, "async_save", interrupt):
            assert await hass.config_entries.async_setup(entry.entry_id)
            await hass.async_block_till_done(wait_background_tasks=True)
        send.assert_not_awaited()
        assert (await store.async_load() or {}) == previous
        hass.states.async_set("binary_sensor.meeting", "off")
        assert await hass.config_entries.async_reload(entry.entry_id)
        await hass.async_block_till_done(wait_background_tasks=True)
        send.assert_awaited_once_with(payload)
