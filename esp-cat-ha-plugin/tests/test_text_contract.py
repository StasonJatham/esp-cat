from pathlib import Path

import pytest

from custom_components.esp_cat.bulletin import SYMBOLS, display_text
from custom_components.esp_cat.inbox import notice_pages
from custom_components.esp_cat.presentation_compile import speech_pages


def test_speech_and_notice_character_contract() -> None:
    symbols = Path(__file__).resolve().parents[2] / "docs" / "presentation-glyphs.txt"
    assert symbols.read_text(encoding="utf-8").strip() == SYMBOLS
    chars = "".join(map(chr, range(33, 127))) + SYMBOLS
    for i in range(10000):
        first = chars[i % len(chars)]
        last = chars[(i // len(chars) + i) % len(chars)]
        text = f"{first},:|;.%/{i}{last}"
        pages = speech_pages({"text": text, "type": "thought" if i % 2 else "speech"})
        assert len(pages) == 1
        assert pages[0][0] == f"${i % 2}{text.encode().hex()}."
        expected = text[1:-1] if first == last == "*" else text
        assert notice_pages(text)[0].text == expected
        with pytest.raises(ValueError, match="U\\+1F6F8"):
            display_text(text + "🛸")
    assert display_text("a\u0308❤️") == "ä❤"
    assert len(speech_pages({"text": "🚀" * 6})) == 1
    assert len(speech_pages({"text": "🚀" * 7})) > 1


def test_extended_alphabet_and_normalization() -> None:
    assert display_text("Cafe\u0301\u202f•\u00a0Jose\u0301 🌧️ 🔋") == "Café • José 🌧 🔋"
    assert notice_pages("**François**\n📦 12 €")[0].text == "François\n📦 12 €"
    assert bytes.fromhex(speech_pages({"text": "🐾 Ça va ?"})[0][0][2:-1]).decode() == "🐾 Ça va ?"
