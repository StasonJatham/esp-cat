# Presentation text transport

The dashboard heartbeat uses an HTTP path. Each dynamic page carries one bounded text fragment. The compiler hex-encodes UTF-8 bytes before joining fields, so punctuation cannot change the field count. The panel splits fields before decoding and validating lengths and glyphs. Hex is reversible and does not provide confidentiality.

## Host benchmark

Run inside the project guard with the locked HA environment.

```sh
cd esp-cat-ha-plugin
.venv/bin/python -B tools/presentation_transport.py
```

Measured on an arm64 Mac with CPython 3.14.11. Each cell gives bytes before URL quoting, bytes in the URL, then median microseconds to encode one field over five runs of 10,000 iterations. The samples exercise field encoding independently of typography and per-page limits.

| UTF-8 sample | Bytes | CBOR | Big-endian u16 length | Hex |
|---|---:|---:|---:|---:|
| Time with colon | 5 | 6 / 8 / 0.421 | 7 / 13 / 0.416 | 10 / 10 / 0.018 |
| German greeting and heart | 21 | 22 / 50 / 0.628 | 23 / 55 / 0.612 | 42 / 42 / 0.024 |
| Three lines of solar data | 24 | 26 / 44 / 0.740 | 26 / 46 / 0.709 | 48 / 48 / 0.027 |
| 33 four-byte symbols | 132 | 134 / 400 / 2.642 | 134 / 402 / 2.615 | 264 / 264 / 0.085 |

CBOR uses a single definite-length UTF-8 text string per [RFC 8949 §3.1](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.1). Both binary encodings use standard URL percent quoting for path transport. Hex always costs two bytes per source byte and avoids URL decoding on the panel. Keep it for these short dashboard fields. In a binary request body the u16 or CBOR encodings use fewer bytes in every sample. Revisit the transport if the protocol moves to binary bodies. These are isolated Python timings, excluding network, decoding, rendering and framework overhead.

## Touch feedback

While a widget or speech page enables touch, the HTTP 204 dashboard response includes `X-Paul-Pages`. Four consecutive eight-digit hexadecimal counters represent previous widget page, next widget page, previous speech page and next speech page. HA records a baseline, computes deltas, and drains them once per update. Duplicate responses have no effect. Decreasing counters or a burst above 64 turns reset the baseline. Feedback costs 48 response bytes per touch-enabled heartbeat and 16 bytes of static device counters. The display never receives the entire document to handle a tap.
