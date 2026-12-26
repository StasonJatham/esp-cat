from __future__ import annotations

import json
import math
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING or __package__:
    from .bulletin import content_lines, display_text, reading_ms, sentence_end
else:
    from bulletin import content_lines, display_text, reading_ms, sentence_end

WIDTH = 16
CELLS = 29
MAX_PAGES = 255
type Row = tuple[int, str]
type Page = list[Row]


class LayoutError(ValueError):
    def __init__(self, path: str, message: str, code: str = "INVALID_WIDGET", **info: int) -> None:
        self.detail: dict[str, object] = {
            "code": code,
            "path": "widget." + path,
            "suggestion": message,
            **info,
        }
        super().__init__(json.dumps(self.detail, ensure_ascii=False))


def _choice(data: Mapping[str, Any], key: str, choices: tuple[str, ...]) -> int:
    value = data.get(key, choices[0])
    if value not in choices:
        raise LayoutError(key, "Choose one of " + ", ".join(choices))
    return choices.index(value)


def _number(value: object, key: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not -1e15 <= value <= 1e15:
        raise LayoutError(key, "Use a finite number within ±1e15")
    return float(value)


def _text(value: object, key: str, *, optional: bool = False) -> str:
    if isinstance(value, (int, float)):
        _number(value, key)
        value = str(value)
    if not isinstance(value, str) or len(value) > 4096 or (not optional and not value.strip()):
        raise LayoutError(key, "Supply 1-4096 characters")
    try:
        return "\n".join(display_text(row.strip()) for row in value.splitlines() if row.strip())
    except ValueError as exc:
        raise LayoutError(key, str(exc), "UNSUPPORTED_GLYPH") from exc


def _markdown(value: str) -> Row:
    if value.startswith("# "):
        return 1, value[2:].strip()
    for style, marker in ((2, "**"), (3, "*")):
        if value.startswith(marker) and value.endswith(marker) and len(value) > 2 * len(marker):
            return style, value[len(marker) : -len(marker)].strip()
    return 0, value


def _fits(page: Page) -> bool:
    return len(page) <= 3 and sum(len(text) + 1 for _, text in page) <= CELLS + 1


def _pages(rows: Page, policy: str) -> list[Page]:
    pages: list[Page] = []
    if policy == "scroll":
        if len(rows) != 1:
            raise LayoutError("overflow", "Scroll requires one line")
        style, line = rows[0]
        if len(line) > WIDTH + MAX_PAGES - 1:
            raise LayoutError("overflow", "Use pagination for long text")
        return [[(style, line[i : i + WIDTH])] for i in range(max(1, len(line) - WIDTH + 1))]
    wrapped = [(style, line) for style, text in rows for line in content_lines(text, WIDTH)]
    current: Page = []
    for i, row in enumerate(wrapped):
        group = [row]
        if row[0] == 1 and i + 1 < len(wrapped) and _fits([row, wrapped[i + 1]]):
            group.append(wrapped[i + 1])
        if current and not _fits(current + group):
            if policy == "reject":
                raise LayoutError(
                    "content",
                    "Shorten the text or paginate",
                    "TEXT_OVERFLOW",
                    available_width_px=192,
                    required_width_px=12 * max(len(s) for _, s in rows) - 2,
                    required_lines=len(wrapped),
                )
            if policy == "ellipsis":
                while current:
                    style, text = current.pop()
                    budget = CELLS - sum(len(s) + 1 for _, s in current)
                    if budget >= 4:
                        current.append((style, text[: min(WIDTH, budget) - 3].rstrip() + "..."))
                        break
                return [current]
            split = len(current)
            if (
                len(current) > 1
                and sentence_end(current[-2][1])
                and not sentence_end(current[-1][1])
                and _fits([current[-1], *group])
            ):
                split -= 1
            pages.append(current[:split])
            current = current[split:]
        current.append(row)
    if current:
        pages.append(current)
    return pages


def _graph(values: object) -> bytes:
    if not isinstance(values, list) or not 2 <= len(values) <= 255:
        raise LayoutError("values", "Supply 2-255 measurements")
    series = [_number(v, "values") for v in values]
    n = min(len(series), 12)
    means = []
    for i in range(n):
        group = series[i * len(series) // n : (i + 1) * len(series) // n]
        means.append(sum(group) / len(group))
    low = min(means)
    span = max(means) - low
    return bytes([255, n, *[round(26 * (x - low) / span) if span else 13 for x in means]])


_FIELDS = {
    "rich_text": {"content"},
    "headline": {"content"},
    "metric": {"value", "unit"},
    "progress": {"value"},
    "sparkline": {"values"},
    "countdown": {"seconds"},
    "key_value": {"items"},
}


def _content(kind: str, data: dict[str, Any], policy: str) -> tuple[list[Page], bytes]:
    title = _text(data.get("title", ""), "title", optional=True)
    if "\n" in title:
        raise LayoutError("title", "Use a single title line")
    rows: Page = [(1, title)] if title else []
    graph = b"\x00"
    if kind in {"rich_text", "headline"}:
        text = _text(data.get("content"), "content", optional=bool(title))
        rows.extend(_markdown(s) for s in text.splitlines())
    elif kind == "metric":
        value = _text(data.get("value"), "value")
        unit = _text(data.get("unit", ""), "unit", optional=True)
        rows.append((2, f"{value} {unit}".rstrip()))
    elif kind == "key_value":
        items = data.get("items")
        if not isinstance(items, dict) or not 1 <= len(items) <= 64:
            raise LayoutError("items", "Supply 1-64 key/value pairs")
        rows.extend((0, f"{_text(k, 'items')}: {_text(v, 'items')}") for k, v in items.items())
    else:
        if len(title) > WIDTH:
            raise LayoutError("title", "Keep graph and countdown titles within 16 cells")
        if kind == "progress":
            progress = _number(data.get("value"), "value")
            if not 0 <= progress <= 100:
                raise LayoutError("value", "Progress must be 0-100")
            graph = bytes([1 + round(progress)])
            rows.append((2, f"{progress:.1f}".removesuffix(".0") + " %"))
        elif kind == "sparkline":
            graph = _graph(data.get("values"))
            if not rows:
                rows.append((1, "Trend"))
        elif kind == "countdown":
            seconds = data.get("seconds")
            if type(seconds) is not int or not 1 <= seconds <= 86399:
                raise LayoutError("seconds", "Use 1-86399 seconds")
            stride = max(1, math.ceil(seconds / (MAX_PAGES - 1)))
            stamps = [*range(seconds, 0, -stride), 0]
            pages = [[*rows, (2, f"{i // 3600:02}:{i // 60 % 60:02}:{i % 60:02}")] for i in stamps]
            return pages, graph
    if sum(len(text) for _, text in rows) > 4096:
        raise LayoutError("content", "Use at most 4096 characters")
    if not rows or any(not text or "\n" in text for _, text in rows):
        raise LayoutError("content", "Use nonempty lines")
    return _pages(rows, policy), graph


def compile_widget(widget: dict[str, Any]) -> list[tuple[str, int]]:
    if not isinstance(widget, dict):
        raise LayoutError("type", "Expected widget object")
    kind = widget.get("type", "rich_text")
    if not isinstance(kind, str) or kind not in _FIELDS:
        raise LayoutError("type", "Choose one of " + ", ".join(_FIELDS))
    keys = {
        "type",
        "title",
        "accent",
        "align",
        "vertical_align",
        "duration_ms",
        "pagination",
        "overflow",
    }
    if set(widget) - keys - _FIELDS[kind]:
        raise LayoutError("type", "Unsupported field for " + kind)
    accent = _choice(widget, "accent", ("default", "success", "warning", "danger"))
    align = _choice(widget, "align", ("center", "left", "right"))
    vertical = _choice(widget, "vertical_align", ("center", "top", "bottom"))
    policies = ("auto", "paginate", "scroll", "ellipsis", "reject")
    policy = policies[_choice(widget, "overflow", policies)]
    options = widget.get("pagination", {})
    if not isinstance(options, dict) or set(options) - {
        "automatic",
        "touch_navigation",
        "show_indicator",
        "reading_speed_wpm",
    }:
        raise LayoutError("pagination", "Supply valid pagination settings")
    for option in ("automatic", "touch_navigation", "show_indicator"):
        if type(options.get(option, True)) is not bool:
            raise LayoutError("pagination." + option, "Use a boolean")
    wpm = options.get("reading_speed_wpm", 180)
    if type(wpm) is not int or not 60 <= wpm <= 600:
        raise LayoutError("pagination.reading_speed_wpm", "Choose 60-600 words per minute")
    pages, graph = _content(kind, widget, policy)
    if not 1 <= len(pages) <= MAX_PAGES:
        raise LayoutError("content", "Use 1-255 pages", "PAGE_LIMIT")
    interactive = len(pages) > 1 and policy != "scroll" and kind != "countdown"
    touch = interactive and options.get("touch_navigation", True)
    if interactive and not (touch or options.get("automatic", True)):
        raise LayoutError("pagination", "Enable automatic advance or touch navigation")
    indicator = interactive and options.get("show_indicator", True)
    flags = 128 * touch + 64 * indicator + 16 * accent + 4 * align + vertical
    frames = []
    for i, page in enumerate(pages):
        text = "\n".join(s for _, s in page)
        styles = sum(style << (2 * n) for n, (style, _) in enumerate(page))
        header = bytes([flags, styles, i, len(pages)])
        wire = ",Z" + (header + graph + text.encode()).hex() + ","
        delay = reading_ms(text, wpm)
        if kind == "countdown":
            seconds = widget["seconds"]
            stride = math.ceil(seconds / (MAX_PAGES - 1))
            delay = 1000 * max(1, min(stride, seconds - i * stride))
        elif policy == "scroll" and len(pages) > 1:
            delay = 1300 if i in (0, len(pages) - 1) else 300
        frames.append((wire, delay))
    if "duration_ms" in widget:
        duration = widget["duration_ms"]
        total = sum(ms for _, ms in frames)
        if type(duration) is not int or not 1000 <= duration <= 86400000 or duration < total:
            raise LayoutError(
                "duration_ms", "Increase duration or shorten text", "READING_TIME", minimum_ms=total
            )
        if kind == "countdown":
            return [*frames[:-1], (frames[-1][0], duration - total + 1000)]
        extra, rem = divmod(duration - total, len(frames))
        return [(wire, delay + extra + int(i < rem)) for i, (wire, delay) in enumerate(frames)]
    return frames
