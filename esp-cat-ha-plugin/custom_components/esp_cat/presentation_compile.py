from __future__ import annotations

import json
import math
import re
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from .bulletin import display_text
from .capabilities import encode_normalized_state, normalize_runtime_state
from .inbox import notice_pages
from .presentation_layout import compile_widget
from .presentation_schema import schema
from .story import normalize_sequence, requested_steps


def validate(value: object, spec: dict[str, Any], path: str = "document") -> None:
    kind = spec.get("type")
    types: dict[str, Any] = {
        "object": dict,
        "string": str,
        "integer": int,
        "boolean": bool,
        "array": list,
        "number": (int, float),
    }
    allowed = kind if isinstance(kind, list) else [kind]
    if kind and not any(
        isinstance(value, types[str(k)]) and (type(value) is not bool or k == "boolean")
        for k in allowed
    ):
        raise ValueError(f"{path}: expected {kind}")
    if ("const" in spec and value != spec["const"]) or (
        "enum" in spec and value not in spec["enum"]
    ):
        raise ValueError(f"{path}: unsupported value")
    if isinstance(value, dict):
        if len(value) < spec.get("minProperties", 0) or not set(spec.get("required", ())).issubset(
            value
        ):
            raise ValueError(f"{path}: missing required fields {spec.get('required', [])}")
        for key, item in value.items():
            child = spec.get("properties", {}).get(key, spec.get("additionalProperties", True))
            if child is False:
                raise ValueError(f"{path}.{key}: unknown field")
            if isinstance(child, dict):
                validate(item, child, f"{path}.{key}")
    elif isinstance(value, list):
        if not spec.get("minItems", 0) <= len(value) <= spec.get("maxItems", 255):
            raise ValueError(f"{path}: array length")
        for i, item in enumerate(value):
            validate(item, spec.get("items", {}), f"{path}.{i}")
    elif isinstance(value, str):
        if not spec.get("minLength", 0) <= len(value) <= spec.get("maxLength", 6000):
            raise ValueError(f"{path}: text length")
    elif isinstance(value, (float, int)) and (
        abs(value) > 10**15
        or not math.isfinite(value)
        or not spec.get("minimum", -(10**15)) <= value <= spec.get("maximum", 10**15)
    ):
        raise ValueError(f"{path}: out of bounds")


def speech_pages(data: dict[str, Any]) -> list[tuple[str, int]]:
    opts = data.get("pagination", {})
    text = display_text(" ".join(data.get("text", "").split()))
    if not text:
        raise ValueError("speech.text required")
    policy = data.get("overflow", "auto")
    pages: list[str] = []
    scroll = policy == "scroll"

    def fits(s: str) -> bool:
        return len(s.encode()) <= 24 and len(s) <= 16

    if not fits(text) and policy == "reject":
        raise ValueError("speech.text: max 16 cells and 24 bytes")
    if not fits(text) and policy == "ellipsis":
        while not fits(text + "..."):
            text = text[:-1]
        text += "..."
    if not scroll and not fits(text) and len(text.encode()) <= 24:
        cuts = [
            i for i, c in enumerate(text) if c == " " and fits(text[:i]) and fits(text[i + 1 :])
        ]
        if cuts:
            mid = min(cuts, key=lambda i: abs(2 * i - len(text)))
            pages.append(text[:mid] + "\n" + text[mid + 1 :])
            text = ""
    numbered = not fits(text) and opts.get("show_indicator", True) and not scroll
    while text:
        if len(pages) == 255:
            raise ValueError("speech: exceed 255 pages")
        end = min(len(text), 16)
        while len(text[:end].encode()) > (14 if numbered else 24):
            end -= 1
        if not scroll and end < len(text) and text[end] != " ":
            end = text.rfind(" ", 0, end) if " " in text[:end] else end
        pages.append(text[:end])
        text = text[1 if scroll and end < len(text) else end :].lstrip()
    touch = not scroll and len(pages) > 1 and opts.get("touch_navigation", True)
    if len(pages) > 1 and not touch and not opts.get("automatic", True):
        raise ValueError("speech: enable auto or touch")
    flag = int(data.get("type") == "thought") + 2 * touch
    frames = []
    for i, page in enumerate(pages):
        delay = max(3000, 1200 + 60000 * len(page.split()) // opts.get("reading_speed_wpm", 180))
        marker = f"Seite {i + 1}/{len(pages)}" if len(pages) < 10 else f"{i + 1}/{len(pages)}"
        label = page + "\n" + marker if numbered else page
        frames.append(
            (f"${flag}{label.encode().hex()}.", 350 if scroll and i < len(pages) - 1 else delay)
        )
    return frames


@dataclass
class Plan:
    state: dict[str, Any]
    widget: list[tuple[str, int]]
    speech: list[tuple[str, int]]
    notice: dict[str, Any]
    count: int


def compile_document(
    doc: dict[str, Any], caps: Mapping[str, Any], theme: str, source: dict[str, Any] | None = None
) -> Plan:
    if len(json.dumps(doc, ensure_ascii=False, allow_nan=False).encode()) > 32768:
        raise ValueError("document too large")
    validate(doc, schema(caps))
    if "presentation_v3" not in caps.get("features", ()):
        raise ValueError("requires presentation_v3")
    if doc.get("no_reaction"):
        if len(doc) != 2:
            raise ValueError("no_reaction must be exclusive")
        return Plan({}, [], [], {}, 0)
    if not set(doc) - {"version", "lifecycle"}:
        raise ValueError("empty presentation")
    life = doc.get("lifecycle", {})
    if source is not None:
        count = requested_steps(source.get("input"))
        if count and len(doc.get("timeline", [])) != count:
            raise ValueError(f"timeline requires {count} steps")
        numbers = r"[+-]?[0-9]+(?:[.,][0-9]+)?"
        known = re.findall(
            numbers,
            json.dumps(
                [source.get(k) for k in ("input", "context", "entities")], ensure_ascii=False
            ),
        )
        for key in ("widget", "speech", "notification"):
            channel = doc.get(key, {})
            values = [
                channel.get(k)
                for k in ("title", "content", "text", "value", "items", "values", "seconds")
            ]
            if any(
                n not in known for n in re.findall(numbers, json.dumps(values, ensure_ascii=False))
            ):
                raise ValueError(f"{key}: omit unsupported numbers")
    state = dict(doc.get("character", {}))
    if (
        "action" in state
        and doc.get("animation", {}).get("action", state["action"]) != state["action"]
    ):
        raise ValueError("conflicting action")
    state.update(doc.get("animation", {}))
    if "equipment" in doc:
        state["look"] = doc["equipment"]
    if "effects" in doc:
        state["effects"] = doc["effects"]
    if state or "timeline" in doc:
        state["priority"] = life.get("priority", 100)
        if "timeline" in doc:
            steps = [{**state, **step} for step in doc["timeline"]]
            normalize_sequence(steps, caps)
            state = {"sequence": steps}
        else:
            state.setdefault("duration_ms", life.get("duration_ms", 10000))
            normalized = normalize_runtime_state(state, caps)
            encode_normalized_state(normalized, caps)
    if "widget" in doc and theme not in ("berlin", "mountains"):
        raise ValueError("widget requires City or Mountains")
    widget = compile_widget(doc["widget"]) if "widget" in doc else []
    speech = speech_pages(doc["speech"]) if "speech" in doc else []
    if (
        source
        and widget
        and len(speech) > 1
        and set(doc["speech"].get("pagination", {})) <= {"reading_speed_wpm"}
        and "overflow" not in doc["speech"]
    ):
        raise ValueError("speech: omit long commentary next to a widget or keep it under 16 cells")
    for key, frames in (("widget", widget), ("speech", speech)):
        if not frames:
            continue
        data = doc[key]
        total = sum(ms for _, ms in frames)
        duration = data.get("duration_ms", life.get("duration_ms"))
        if duration and duration < total:
            raise ValueError(f"{key}: minimum {total}ms")
        if data.get("overflow") == "summarize":
            raise ValueError("summary must be resolved first")
    notice = {}
    count = 0
    if "notification" in doc:
        if "notice_pages_v1" not in caps["features"]:
            raise ValueError("requires notice_pages_v1")
        n = doc["notification"]
        opts = n.get("pagination", {})
        content = n.get("content", "")
        if not content.strip():
            raise ValueError("notification.content required")
        if n.get("title"):
            content = "# " + n["title"] + "\n" + content
        pages = notice_pages(content)
        count = len(pages)
        if n.get("overflow") == "reject" and count > 1:
            raise ValueError("notification: exceeds page")
        if n.get("overflow") == "ellipsis" and count > 1:
            content = pages[0].text[:-3] + "..."
            count = 1
        if n.get("overflow") in ("summarize", "scroll"):
            raise ValueError("notification: use paginate")
        auto = opts.get("automatic", False)
        if count > 1 and not auto and not opts.get("touch_navigation", True):
            raise ValueError("notification navigation disabled")
        needed = (
            sum(page.reading_ms(opts.get("reading_speed_wpm", 180)) + 500 for page in pages)
            if auto
            else 1000
        )
        duration = n.get("duration_ms", life.get("duration_ms", max(60000, needed)))
        if duration < needed:
            raise ValueError(f"notification: minimum {needed}ms")
        notice = {
            "message": content,
            "pending": bool(widget or speech) and n.get("require_ack", False),
            "duration_seconds": math.ceil(duration / 1000),
            "rich": True,
            "require_ack": n.get("require_ack", False),
            "allow_snooze": n.get("allow_snooze", True),
            **opts,
        }
    return Plan(state, widget, speech, notice, count)
