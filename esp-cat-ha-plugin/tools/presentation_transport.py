from __future__ import annotations

import sys
from collections.abc import Callable
from functools import partial
from statistics import median
from timeit import repeat
from urllib.parse import quote_from_bytes, unquote_to_bytes

SAMPLES = ("18:30", "Grüße, Paul! ❤️", "Solar\n+4,82 %\n187,42 USD", "🐱" * 33)


def cbor_text(raw: bytes) -> bytes:
    size = len(raw)
    if size < 24:
        return bytes([0x60 + size]) + raw
    if size < 256:
        return bytes([0x78, size]) + raw
    return b"\x79" + size.to_bytes(2) + raw


def prefixed(raw: bytes) -> bytes:
    return len(raw).to_bytes(2) + raw


def url_field(raw: bytes, encode: Callable[[bytes], bytes]) -> str:
    return quote_from_bytes(encode(raw), safe="")


def run() -> None:
    sys.stdout.write("utf8 format binary url time_us\n")
    for text in SAMPLES:
        raw = text.encode()
        formats: dict[str, Callable[[], str]] = {
            "CBOR": partial(url_field, raw, cbor_text),
            "u16": partial(url_field, raw, prefixed),
            "hex": raw.hex,
        }
        for name, encode in formats.items():
            value = encode()
            encoded = bytes.fromhex(value) if name == "hex" else unquote_to_bytes(value)
            if encoded[-len(raw) :].decode() != text:
                raise ValueError(name)
            us = median(repeat(encode, repeat=5, number=10_000)) * 100
            size = len(value) if name == "hex" else len(encoded)
            sys.stdout.write(f"{len(raw):3} {name:4} {size:3} {len(value):3} {us:.3f}\n")


if __name__ == "__main__":
    run()
