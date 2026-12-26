from __future__ import annotations

import pytest

from custom_components.esp_cat.presentation_layout import LayoutError, compile_widget


def _bytes(wire: str) -> bytes:
    assert wire.startswith(",Z") and wire.endswith(",")
    return bytes.fromhex(wire[2:-1])


def test_widget_samples_match_renderer() -> None:
    assert (
        compile_widget({"content": "# Aktien\n**+4,82 %**\n187,42 €", "accent": "success"})[0][0]
        == ",Z1009000100416b7469656e0a2b342c383220250a3138372c343220e282ac,"
    )
    assert (
        compile_widget(
            {
                "type": "metric",
                "title": "Wohnzimmer",
                "value": "21,5",
                "unit": "°C",
                "accent": "warning",
            }
        )[0][0]
        == ",Z2009000100576f686e7a696d6d65720a32312c3520c2b043,"
    )
    assert (
        compile_widget(
            {"type": "progress", "title": "Druck läuft", "value": 73, "accent": "success"}
        )[0][0]
        == ",Z100900014a447275636b206cc3a47566740a37332025,"
    )
    assert (
        compile_widget(
            {
                "type": "key_value",
                "items": {"CPU": "42 %", "RAM": "5 GB", "Ping": "8 ms"},
                "align": "left",
            }
        )[0][0]
        == ",Zc4000002004350553a20343220250a52414d3a2035204742,"
    )
    assert (
        compile_widget(
            {
                "type": "sparkline",
                "title": "Verbrauch",
                "values": [5, 8, 7, 9, 10, 5, 4, 8, 15, 12, 11, 7],
                "accent": "success",
            }
        )[0][0]
        == ",Z10010001ff0c0209070c0e0200091a131107566572627261756368,"
    )
    assert (
        compile_widget({"type": "headline", "title": "Bahnverkehr", "content": "Fährt wieder!"})[0][
            0
        ]
        == ",Z00010001004261686e7665726b6568720a46c3a46872742077696564657221,"
    )
    assert (
        compile_widget({"type": "countdown", "title": "Noch", "seconds": 180, "accent": "danger"})[
            0
        ][0]
        == ",Z300900b5004e6f63680a30303a30333a3030,"
    )


def test_overflow_and_time_guards() -> None:
    long = "Guten Morgen, Paul! Zeit für Kaffee und Frühstück."
    with pytest.raises(LayoutError, match="TEXT_OVERFLOW"):
        compile_widget({"content": long, "overflow": "reject"})
    for opts in (
        {"content": long, "duration_ms": 1000},
        {"type": "sparkline", "values": [3, float("nan")]},
        {"type": "progress", "value": 101},
        {"type": "progress", "value": True},
        {"content": long, "pagination": {"touch_navigation": False, "automatic": False}},
        {"content": "Guten Morgen", "align": "invalid"},
        {"content": "x" * 4097},
    ):
        with pytest.raises(LayoutError, match="widget"):
            compile_widget(opts)
    pages = compile_widget({"content": long, "overflow": "ellipsis"})
    assert len(pages) == 1 and _bytes(pages[0][0]).endswith(b"...")
    frames = compile_widget({"content": long, "overflow": "scroll"})
    assert len(frames) == len(long) - 15
    assert _bytes(frames[-1][0])[5:].decode() == long[-16:]
    for seconds in (1, 255, 3600, 85999):
        timer = compile_widget({"type": "countdown", "seconds": seconds})
        assert len(timer) <= 255 and sum(ms for _, ms in timer) == 1000 * (seconds + 1)
        assert _bytes(timer[-1][0]).endswith(b"00:00:00")
    pages = compile_widget({"content": "Eine lange Nachricht. " * 150})
    assert len(pages) > 100
    assert (
        " ".join(_bytes(wire)[5:].decode().replace("\n", " ") for wire, _ in pages)
        == ("Eine lange Nachricht. " * 150).strip()
    )


def test_10000_display_page_contracts() -> None:
    alphabet = "Hallo! ÄÖÜß 12,5 € | 3%: 😺"
    for i in range(10000):
        content = alphabet[i % len(alphabet) :] + alphabet[: i % len(alphabet)]
        pages = compile_widget(
            {
                "content": content,
                "align": ("center", "left", "right")[i % 3],
                "accent": ("default", "success", "danger", "warning")[i % 4],
                "pagination": {"touch_navigation": bool(i & 2), "show_indicator": bool(i & 4)},
                "duration_ms": 10000 + i,
            }
        )
        assert sum(ms for _, ms in pages) == 10000 + i
        for index, (wire, _) in enumerate(pages):
            packet = _bytes(wire)
            assert packet[2:5] == bytes([index, len(pages), 0])
            assert len(packet) <= 121
            page = packet[5:].decode()
            assert 0 < len(page) <= 29
            assert all(1 <= len(row) <= 16 for row in page.splitlines())


def test_sentence_break_before_split() -> None:
    pages = compile_widget({"content": "Der Zug fährt.\nNach dem\nSturm wieder."})
    assert [_bytes(wire)[5:].decode() for wire, _ in pages] == [
        "Der Zug fährt.",
        "Nach dem\nSturm wieder.",
    ]
