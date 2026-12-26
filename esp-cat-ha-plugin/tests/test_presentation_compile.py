from __future__ import annotations

from typing import Any

import pytest

from custom_components.esp_cat.capabilities import fallback_capabilities
from custom_components.esp_cat.presentation_compile import compile_document
from custom_components.esp_cat.presentation_schema import schema


def _caps() -> dict[str, Any]:
    caps = fallback_capabilities()
    caps["features"] = ["presentation_v3", "bubble_hex_v1", "notice_pages_v1"]
    return caps


def test_stock_celebration_same_for_api_and_ai() -> None:
    doc: dict[str, Any] = {
        "version": 3,
        "lifecycle": {"duration_ms": 30000, "restore_previous": True},
        "character": {"emotion": "excited", "action": "celebrate"},
        "equipment": {"hat": "crown", "glasses": "shades"},
        "widget": {
            "type": "rich_text",
            "content": "# NVIDIA\n**+4,82 %**\n187,42 USD",
            "align": "center",
            "accent": "success",
        },
        "speech": {"text": "Das lief gut! 🚀", "duration_ms": 5000},
        "effects": [{"type": "coin_rain", "intensity": 60, "duration_ms": 4000}],
    }
    api = compile_document(doc, _caps(), "berlin")
    ai = compile_document(doc, _caps(), "berlin", {"input": "NVIDIA, 187,42 USD, +4,82 %"})
    assert api == ai
    assert api.state["action"] == "celebrate"
    assert api.state["look"] == doc["equipment"]
    assert api.state["effects"] == doc["effects"]
    assert len(api.widget) == len(api.speech) == 1
    assert (
        bytes.fromhex(api.widget[0][0][2:-1]) == b"\x10\x09\x00\x01\x00NVIDIA\n+4,82 %\n187,42 USD"
    )
    assert bytes.fromhex(api.speech[0][0][2:-1]).decode() == "Das lief gut! 🚀"
    with pytest.raises(ValueError, match="widget"):
        compile_document(doc, _caps(), "berlin", {"input": "NVIDIA, 2 USD"})


def test_progressive_disclosure_without_copying_article_into_page() -> None:
    article = "Nach dem Sturm fahren die Züge wieder planmäßig. " * 60
    doc: dict[str, Any] = {
        "version": 3,
        "widget": {"type": "headline", "title": "Nach Sturm", "content": "Bahn fährt!"},
        "speech": {"text": "Na endlich! 😺 Jetzt kann ich wieder mit der Bahn fahren."},
        "notification": {"title": "Bahn", "content": article, "require_ack": True},
    }
    plan = compile_document(doc, _caps(), "mountains")
    assert len(plan.widget) == 1 and len(plan.speech) > 1 and plan.count > 10
    assert b"Seite 1/" in bytes.fromhex(plan.speech[0][0][2:-1])
    assert plan.notice["pending"]
    assert plan.notice["require_ack"] and plan.notice["message"].endswith(article)
    assert all(len(bytes.fromhex(w[2:-1])) <= 24 for w, _ in plan.speech)
    doc["speech"]["overflow"] = "reject"
    with pytest.raises(ValueError, match="speech"):
        compile_document(doc, _caps(), "mountains")
    doc["speech"] = {"text": "Viel zu viele Wörter für eine einzige Seite", "duration_ms": 1000}
    with pytest.raises(ValueError, match="speech"):
        compile_document(doc, _caps(), "mountains")


def test_presentation_schema_restricts_channels_and_capabilities() -> None:
    contract = schema(_caps())
    assert contract["required"] == ["version"]
    assert contract["additionalProperties"] is False
    for extra in (
        {"service": "homeassistant.restart"},
        {"widget": {"content": "hi", "html": True}},
        {"notification": {"content": "hello", "require_ack": "false"}},
        {"lifecycle": {"priority": 255}},
        {"speech": {"text": "hi", "pagination": {"automatic": 0}}},
        {"timeline": [{"action": "wave"}]},
        {"widget": {"content": "x" * 4097}},
        {"widget": {"type": "metric", "value": True}},
        {"widget": {"type": "sparkline", "values": [1, float("nan")]}},
        {"no_reaction": True, "speech": {"text": "hi"}},
    ):
        with pytest.raises(ValueError, match=r"."):
            compile_document({"version": 3, **extra}, _caps(), "berlin")
    with pytest.raises(ValueError, match="presentation_v3"):
        compile_document({"version": 3, "speech": {"text": "hello"}}, {"features": []}, "berlin")
    with pytest.raises(ValueError, match="widget"):
        compile_document({"version": 3, "widget": {"content": "hello"}}, _caps(), "classic")


def test_short_sentence_stays_on_one_bubble() -> None:
    plan = compile_document(
        {"version": 3, "speech": {"text": "Die Bahn fährt wieder!"}}, _caps(), "berlin"
    )
    assert len(plan.speech) == 1
    assert bytes.fromhex(plan.speech[0][0][2:-1]).decode().splitlines() == [
        "Die Bahn",
        "fährt wieder!",
    ]


def test_multi_channel_parity_time_and_ellipsis() -> None:
    text = "Nach dem Sturm fahren die Züge wieder planmäßig. " * 60
    doc: dict[str, Any] = {
        "version": 3,
        "widget": {"content": "# Nach Sturm\n**Züge fahren**"},
        "speech": {"text": "Endlich kann ich wieder mit der Bahn fahren!"},
        "notification": {"content": text, "require_ack": True},
    }
    api = compile_document(doc, _caps(), "berlin")
    assert api == compile_document(doc, _caps(), "berlin", {"input": text})
    assert api.count > 10 and api.notice["pending"] and len(api.speech) > 1
    doc["notification"] = {"content": text, "duration_ms": 1000}
    with pytest.raises(ValueError, match="notification: minimum"):
        compile_document(doc, _caps(), "berlin")
    doc["notification"].update(
        overflow="ellipsis", duration_ms=20000, pagination={"automatic": True}
    )
    single = compile_document(doc, _caps(), "berlin")
    assert single.count == 1 and single.notice["message"].endswith("...")
    doc["speech"] = {"text": "Die Bahn fährt wieder!", "overflow": "reject"}
    assert len(compile_document(doc, _caps(), "berlin").speech) == 1
