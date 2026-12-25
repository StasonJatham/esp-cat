import argparse
import hashlib
import secrets
import struct
import zlib
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305

BLOCK = 4096
MAX_SIZE = 0x700000


def initialize(directory: Path) -> None:
    directory.mkdir(mode=0o700)
    signer = Ed25519PrivateKey.generate()
    (directory / "signing.key").write_bytes(signer.private_bytes_raw())
    (directory / "verify.pub").write_bytes(signer.public_key().public_bytes_raw())
    (directory / "device.key").write_bytes(ChaCha20Poly1305.generate_key())
    seq = struct.pack("<I", 1)
    first = seq + b"\xff" * 20 + struct.pack("<II", 2, zlib.crc32(seq, 0xFFFFFFFF))
    (directory / "initial.bin").write_bytes(first.ljust(8192, b"\xff"))


def image_version(image: bytes) -> tuple[int, int, int]:
    if (
        not 256 <= len(image) <= MAX_SIZE
        or image[0] != 0xE9
        or image[12:14] != b"\x09\0"
        or image[23] != 1
        or image[32:36] != bytes.fromhex("3254cdab")
        or image[80:112].rstrip(b"\0") != b"esp-cat"
        or hashlib.sha256(image[:-32]).digest() != image[-32:]
    ):
        raise ValueError("Expected a complete ESP Cat ESP32-S3 application image")
    version = image[48:80].rstrip(b"\0")
    major, minor, patch = map(int, version.split(b"."))
    if version != f"{major}.{minor}.{patch}".encode() or not all(
        0 <= part <= 65535 for part in (major, minor, patch)
    ):
        raise ValueError("Expected a numeric release version")
    return major, minor, patch


def package(directory: Path, image: bytes) -> bytes:
    version = image_version(image)
    signer = Ed25519PrivateKey.from_private_bytes((directory / "signing.key").read_bytes())
    public = (directory / "verify.pub").read_bytes()
    key = (directory / "device.key").read_bytes()
    if signer.public_key().public_bytes_raw() != public or public not in image or key not in image:
        raise ValueError("This image was not built with these OTA keys")
    cipher = ChaCha20Poly1305(key)
    prefix = secrets.token_bytes(8)
    header = struct.pack(
        "<8s3H2xI8s32s4x",
        b"ESPCAT01",
        *version,
        len(image),
        prefix,
        hashlib.sha256(image).digest(),
    )
    result = bytearray(header + signer.sign(header))
    for offset in range(0, len(image), BLOCK):
        nonce = prefix + struct.pack("<I", offset // BLOCK)
        result.extend(cipher.encrypt(nonce, image[offset : offset + BLOCK], header))
    return bytes(result)


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Create private, per-device ESP Cat firmware bundles"
    )
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("init").add_argument("directory", type=Path)
    pack = commands.add_parser("pack")
    pack.add_argument("directory", type=Path)
    pack.add_argument("image", type=Path)
    pack.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.command == "init":
        initialize(args.directory)
        return
    with args.image.open("rb") as source:
        bundle = package(args.directory, source.read(MAX_SIZE + 1))
    with args.output.open("xb") as target:
        target.write(bundle)


if __name__ == "__main__":
    main()
