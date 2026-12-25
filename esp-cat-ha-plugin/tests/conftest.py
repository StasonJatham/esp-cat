from __future__ import annotations

import logging
from collections.abc import Iterator
from unittest.mock import AsyncMock, patch

import pytest


@pytest.fixture(autouse=True)
def _enable_custom_integrations(enable_custom_integrations: None) -> None:
    return


@pytest.fixture(autouse=True)
def _default_panel_v2_mocks(request: pytest.FixtureRequest) -> Iterator[None]:
    from custom_components.esp_cat.api import PanelDebugDisabledError, PanelResponseError

    if request.node.get_closest_marker("real_panel_api"):
        yield
        return
    with (
        patch(
            "custom_components.esp_cat.api.PanelClient.async_get_caps",
            AsyncMock(side_effect=PanelResponseError("v2 caps unavailable")),
        ),
        patch(
            "custom_components.esp_cat.api.PanelClient.async_fetch_debug",
            AsyncMock(side_effect=PanelDebugDisabledError("HTTP 404")),
        ),
    ):
        yield


@pytest.fixture(autouse=True)
def _check_plugin_logs(
    request: pytest.FixtureRequest, caplog: pytest.LogCaptureFixture
) -> Iterator[None]:
    yield
    records = [
        record
        for phase in ("setup", "call", "teardown")
        for record in caplog.get_records(phase)
        if record.levelno >= logging.WARNING
        and record.name.split(".")[:2] == ["custom_components", "esp_cat"]
    ]
    expected = request.node.get_closest_marker("expected_log")
    if expected is None:
        assert not records, [(record.name, record.levelname, record.lineno) for record in records]
        return
    module, level, prefix, count = expected.args
    assert count > 0 and prefix
    assert len(records) == count
    for record in records:
        assert record.name == f"custom_components.esp_cat.{module}"
        assert record.levelname == level
        assert record.getMessage().startswith(prefix)
