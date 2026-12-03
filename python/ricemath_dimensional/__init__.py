"""Dimensionless numbers and catalog entries through the native C library."""

from . import _functions
from ._functions import PUBLIC_NAMES as __all__

globals().update({name: getattr(_functions, name) for name in __all__})
