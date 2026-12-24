from importlib.util import find_spec
from typing import TYPE_CHECKING

if TYPE_CHECKING or find_spec("probatio"):
    import probatio as vol
else:
    import voluptuous as vol

__all__ = ["vol"]
