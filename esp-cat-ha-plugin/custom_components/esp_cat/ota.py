from __future__ import annotations

import hashlib
import struct
from dataclasses import dataclass
from pathlib import Path

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from homeassistant.core import HomeAssistant
from homeassistant.helpers.storage import Store

from .const import DOMAIN

MAX_IMAGE = 0x700000
HEADER = struct.Struct("<8s3H2sI8s32s4s")


def attempt_store(hass: HomeAssistant, entry_id: str) -> Store[dict[str, str]]:
    return Store(hass, 1, f"{DOMAIN}.ota.{entry_id}", atomic_writes=True, private=True)


@dataclass(frozen=True, slots=True)
class Release:
    key_id: str
    version: str | None = None
    signature: str | None = None
    payload: bytes = b""


def read_release(root: Path, entry_id: str, include_payload: bool) -> Release | None:
    folder = root / DOMAIN / "firmware"
    key = folder / f"{entry_id}.pub"
    image = folder / f"{entry_id}.ota"
    if (
        folder.parent.is_symlink()
        or folder.is_symlink()
        or key.is_symlink()
        or image.is_symlink()
        or key.parent != folder
    ):
        raise ValueError("unsafe_path")
    if not key.exists():
        return None
    if not key.is_file():
        raise ValueError("invalid_key")
    with key.open("rb") as stream:
        public = stream.read(33)
    if len(public) != 32:
        raise ValueError("invalid_key")
    key_id = hashlib.sha256(public).hexdigest()[:16]
    if not image.exists():
        return Release(key_id)
    if not image.is_file():
        raise ValueError("invalid_image")
    with image.open("rb") as stream:
        header = stream.read(64)
        signature = stream.read(64)
        if len(signature) != 64:
            raise ValueError("truncated")
        try:
            Ed25519PublicKey.from_public_bytes(public).verify(signature, header)
        except InvalidSignature:
            raise ValueError("invalid_signature") from None
        magic, major, minor, patch, reserved, size, _, _, end = HEADER.unpack(header)
        if (
            magic != b"ESPCAT01"
            or reserved != bytes(2)
            or end != bytes(4)
            or not 112 <= size <= MAX_IMAGE
            or size % 4 != 0
        ):
            raise ValueError("invalid_header")
        length = 128 + size + 16 * ((size + 4095) // 4096)
        if stream.seek(0, 2) != length:
            raise ValueError("invalid_length")
        payload = b""
        if include_payload:
            stream.seek(128)
            payload = header + signature + stream.read(length - 127)
            if len(payload) != length:
                raise ValueError("invalid_length")
    return Release(key_id, f"{major}.{minor}.{patch}", signature.hex(), payload)
