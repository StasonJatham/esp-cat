from __future__ import annotations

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
