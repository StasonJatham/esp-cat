from __future__ import annotations

import json
import re
from collections.abc import Mapping
from textwrap import wrap

_ASCII = str.maketrans(
    {"ä": "ae", "ö": "oe", "ü": "ue", "ß": "ss", "Ä": "Ae", "Ö": "Oe", "Ü": "Ue", "°": ""}
)
_WIRE = str.maketrans(" %,/", "_~=$")


def speech_text(text: str) -> str:
    clean = text.translate(_ASCII)
    return re.sub(r"(?<!\d),|,(?!\d)", " ", clean)


def widget_segment(markdown: str) -> str:
    if not markdown.strip() or len(markdown) > 120:
        raise ValueError("Expected 1-120 characters")
    lines: list[str] = []
    level = 0
    for raw in markdown.translate(_ASCII).splitlines():
        text = " ".join(raw.split())
        if not text:
            continue
        heading = text.startswith("# ")
        bold = text.startswith("**") and text.endswith("**")
        content = (text[2:] if heading else text[2:-2] if bold else text).strip()
        if not re.fullmatch(r"[a-zA-Z0-9 .,:!+%/-]+", content):
            raise ValueError("Use simple text, # heading or **emphasis** on its own line")
        for line in wrap(content, width=16, break_on_hyphens=False):
            if heading or bold:
                level |= 1 << len(lines)
            lines.append(line)
    encoded = "@".join(lines).translate(_WIRE)
    if not lines or len(lines) > 3 or len(encoded) > 33:
        raise ValueError("Use at most 3 lines of 16 characters, 33 total including breaks")
    return f",X{level},{encoded[:11]},{encoded[11:] or '_'},"


def verify_widget(text: str, context: Mapping[str, object]) -> None:
    widget_segment(text)
    sources = [context.get("input"), context.get("context")]
    entities = context.get("entities")
    focus = context.get("focus_entities")
    if isinstance(entities, Mapping) and isinstance(focus, list):
        sources.extend(entities[key].get("state") for key in focus if key in entities)
    numbers = r"[+-]?[0-9]+(?:[.,][0-9]+)?"
    known = re.findall(numbers, json.dumps(sources, ensure_ascii=False))
    if any(n not in known for n in re.findall(numbers, text)):
        raise ValueError("Widget numbers must match input")
