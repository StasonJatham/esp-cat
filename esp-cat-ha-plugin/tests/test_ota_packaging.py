import hashlib
import struct
from pathlib import Path

import pytest
from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305

from custom_components.esp_cat.ota import read_release
from tools.ota import BLOCK, initialize, package


def test_private_bundle_round_trip(tmp_path: Path) -> None:
    directory = tmp_path / "device"
    initialize(directory)
    with pytest.raises(FileExistsError):
        initialize(directory)
    seed = (directory / "initial.bin").read_bytes()
    assert len(seed) == 8192
    assert seed[24:32] == bytes.fromhex("020000009a984347")
    key = (directory / "device.key").read_bytes()
    pub = (directory / "verify.pub").read_bytes()
    body = bytearray(BLOCK + 16)
    body[0], body[12], body[23] = 0xE9, 9, 1
    body[32:36] = bytes.fromhex("3254cdab")
    body[48:54] = b"1.2.34"
    body[80:87] = b"esp-cat"
    body[128:192] = pub + key
    image = bytes(body) + hashlib.sha256(body).digest()
    bundle = package(directory, image)
    assert key not in bundle
    assert package(directory, image) != bundle
    folder = tmp_path / "esp_cat" / "firmware"
    folder.mkdir(parents=True)
    (folder / "test.pub").write_bytes(pub)
    (folder / "test.ota").write_bytes(bundle)
    release = read_release(tmp_path, "test", True)
    assert release and release.version == "1.2.34" and release.payload == bundle
    cipher = ChaCha20Poly1305(key)
    plaintext = bytearray()
    for index, offset in enumerate(range(128, len(bundle), BLOCK + 16)):
        nonce = bundle[20:28] + struct.pack("<I", index)
        chunk = bundle[offset : offset + BLOCK + 16]
        plaintext.extend(cipher.decrypt(nonce, chunk, bundle[:64]))
        with pytest.raises(InvalidTag):
            cipher.decrypt(nonce, chunk[:-1], bundle[:64])
    assert plaintext == image
    with pytest.raises(ValueError, match="complete"):
        package(directory, image[:-1])
    other = tmp_path / "other"
    initialize(other)
    with pytest.raises(ValueError, match="OTA keys"):
        package(other, image)
