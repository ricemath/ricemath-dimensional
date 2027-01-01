"""Compute a table of Mach numbers with one C call; all values are test numbers."""

from array import array

import pyrmathdimensional as dim

values, failure = dim.mach_batch(array("d", [2.0, -1.0, 6.0]), array("d", [4.0, 4.0, 4.0]))
assert values[0] == 0.5
assert values[2] == 1.5
assert failure is not None
index, error = failure
assert index == 1
assert error.name == "v"
print(f"first invalid row: {index}; field: {error.name}")
