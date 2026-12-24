from __future__ import annotations

from importlib import import_module, metadata


def test_json_provider() -> None:
    provider = import_module("meteorjson")
    client = import_module("orjson")
    assert client.loads is provider.loads
    assert client.dumps is provider.dumps
    assert "orjson" not in metadata.packages_distributions().get("orjson", [])
