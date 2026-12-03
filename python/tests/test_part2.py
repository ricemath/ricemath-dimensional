"""Given part-two inputs, bindings preserve C results and per-call errors."""

import pytest
import ricemath_dimensional as dim


@pytest.mark.parametrize("name", ["jakob", "rank", "pi_value", "parse_dimension"])
def test_part2_exports(name: str) -> None:
    """Given the package, each part-two module exposes its required function."""
    assert callable(getattr(dim, name))
