from __future__ import annotations

import json
import re
import unicodedata
from collections.abc import Mapping
from textwrap import wrap

_ASCII = str.maketrans(
    {"ä": "ae", "ö": "oe", "ü": "ue", "ß": "ss", "Ä": "Ae", "Ö": "Oe", "Ü": "Ue", "°": ""}
)
_WIRE = str.maketrans(" %,/", "_~=$")


SYMBOLS = (
    "🚀📰😸äöüÄÖÜß°€❤♥💛🧡💚💙💜😊🙂😃😀😄😢🙁😔😺🐈🐱☀☕⚡🔔✅✓⚠→←↑↓★⭐"
    "\u2013\u2014\u201e\u201c\u201d\u2019"
    "ÀÁÂÃÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕØÙÚÛÝàáâãåæçèéêë"
    "ìíîïñòóôõøùúûýÿ…❌✕✖🔋📈📉🏠🏡📦💡⏰🕒🕐🔒🔓🌧☔❄🌨☁"
    "🌙🌛🔥🎉🎊🎵🎶✉📧📅📆📚📖🚪🌡💧🐾👍🛑⛔💻📶⏳⌛🤍🖤🤎💖💕😂🤣😅😁🥳😍😉"
    "😎🤗😭😞😟😿😻😹😼🙀🌞✔❗❓\u2011\u2212\u00d7÷±²³µ·«»\u2018•✨"
)


def display_text(text: str) -> str:
    clean = unicodedata.normalize("NFC", text).replace("\ufe0f", "").replace("\ufe0e", "")
    clean = clean.replace("\u00a0", " ").replace("\u202f", " ").replace("\u2009", " ")
    for char in clean:
        if not (" " <= char <= "~" or char in SYMBOLS):
            raise ValueError(f"Unsupported character U+{ord(char):04X}. Use plain text.")
    return clean


def speech_text(text: str, escaped: bool) -> str:
    if escaped:
        return text
    clean = text.translate(_ASCII)
    return re.sub(r"(?<!\d),|,(?!\d)", " ", clean)


def widget_segment(markdown: str, unicode_text: bool = False) -> str:
    if not markdown.strip() or len(markdown) > 120:
        raise ValueError("Expected 1-120 characters")
    lines: list[str] = []
    level = 0
    source = markdown if unicode_text else markdown.translate(_ASCII)
    for raw in source.splitlines():
        text = " ".join(raw.split())
        if not text:
            continue
        heading = text.startswith("# ")
        bold = text.startswith("**") and text.endswith("**")
        content = (text[2:] if heading else text[2:-2] if bold else text).strip()
        if unicode_text:
            content = display_text(content)
        if not content or (
            not unicode_text and not re.fullmatch(r"[a-zA-Z0-9 .,:!+%/-]+", content)
        ):
            raise ValueError("Use simple text, # heading or **emphasis** on its own line")
        for line in wrap(content, width=16, break_on_hyphens=False):
            if heading or bold:
                level |= 1 << len(lines)
            lines.append(line)
    encoded = "\n".join(lines)
    if not lines or len(lines) > 3 or len(encoded) > 33:
        raise ValueError("Use at most 3 lines of 16 characters, 33 total including breaks")
    if unicode_text:
        return f",Y{level},{encoded.encode().hex()},"
    encoded = "@".join(lines).translate(_WIRE)
    return f",X{level},{encoded[:11]},{encoded[11:] or '_'},"


def verify_widget(text: str, context: Mapping[str, object], unicode_text: bool) -> None:
    widget_segment(text, unicode_text)
    sources = [context.get("input"), context.get("context")]
    entities = context.get("entities")
    focus = context.get("focus_entities")
    if isinstance(entities, Mapping) and isinstance(focus, list):
        sources.extend(entities[key].get("state") for key in focus if key in entities)
    numbers = r"[+-]?[0-9]+(?:[.,][0-9]+)?"
    known = re.findall(numbers, json.dumps(sources, ensure_ascii=False))
    if any(n not in known for n in re.findall(numbers, text)):
        raise ValueError("Widget numbers must match input")


def reading_ms(text: str, speed: int) -> int:
    words = len(text.split())
    pause = 1000 if words <= 3 else 3000
    return min(20000, max(3000, pause + words * 60000 // speed))


def content_lines(text: str, width: int) -> list[str]:
    return wrap(text, width, break_on_hyphens=False)


def sentence_end(line: str) -> bool:
    return line.rstrip('"”’)').endswith((".", "!", "?"))
