from __future__ import annotations

import importlib
import sys
import sysconfig
import unittest
from pathlib import Path

import pytest

BACKOFF = (
    "'asyncio.iscoroutinefunction' is deprecated and slated for removal in Python 3.16; "
    "use inspect.iscoroutinefunction() instead"
)
SITE = Path(sysconfig.get_path("purelib"))


def check_dependency(module: str, expected: list[tuple[str, int, str]]) -> None:
    case = unittest.TestCase()
    with case.assertWarns(DeprecationWarning) as captured:
        importlib.import_module(module)
    actual = []
    for warning in captured.warnings:
        case.assertIs(warning.category, DeprecationWarning)
        source = Path(warning.filename).relative_to(SITE).as_posix()
        actual.append((source, warning.lineno, str(warning.message)))
    case.assertCountEqual(actual, expected)
    sys.stdout.write(f"Verified {len(expected)} upstream deprecations during {module} import\n")


def main() -> int:
    check_dependency(
        "homeassistant.components.http.server",
        [
            (
                "homeassistant/components/http/server.py",
                156,
                "Inheritance class HomeAssistantApplication from web.Application is discouraged",
            )
        ],
    )
    check_dependency(
        "aiogithubapi",
        [
            ("backoff/_decorator.py", 201, BACKOFF),
            ("backoff/_async.py", 11, BACKOFF),
            ("backoff/_async.py", 127, BACKOFF),
            ("backoff/_async.py", 128, BACKOFF),
        ],
    )
    if any(name.startswith("custom_components.esp_cat") for name in sys.modules):
        raise RuntimeError("ESP Cat imported during dependency checks")
    return pytest.main(["-W", "error", "-q", *sys.argv[1:]])


if __name__ == "__main__":
    sys.exit(main())
