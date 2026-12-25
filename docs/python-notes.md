# pyrmathdimensional: notes for Python users

All numbers in the examples are test numbers, not property data.

## Number types

Numeric arguments accept real numbers, for example `int`, `float`, `Fraction` and `Decimal`.
A numeric result is a `float`.

```python
from decimal import Decimal
from fractions import Fraction

import pyrmathdimensional as dim

assert dim.mach(3, 2) == 1.5
assert dim.mach(Decimal("3"), Fraction(2)) == 1.5
```

## Single precision

Each numeric function has a second form with the suffix `_f32`.
This form calculates in single precision and returns the value as a Python `float`.

```python
import pyrmathdimensional as dim

assert dim.mach_f32(1, 3) != dim.mach(1, 3)
```

## Text is not a number

A numeric function does not accept text.
The pyo3 module raises `TypeError`, and the ctypes layer raises `ctypes.ArgumentError`.

```python
import ctypes

import pyrmathdimensional as dim

try:
    dim.mach("3", 2)
except (TypeError, ctypes.ArgumentError):
    pass
else:
    raise AssertionError
```

## Sequences and buffers

You can give a list, a tuple, an `array.array` or a `memoryview` as a sequence of values.
Sequence results are tuples.

```python
from array import array

import pyrmathdimensional as dim

values = array("d", [6.0, 2.0])
assert dim.pi_value([1, -1], values) == 3.0
assert dim.pi_value((1, -1), memoryview(values)) == 3.0
assert dim.pi_value([1, -1], [6.0, 2.0]) == 3.0
```

## Dimensions and capacities

A dimension is a sequence of up to seven integer exponents: M, L, T, I, Θ, N, J.
Missing exponents are zero.
The arguments `out` and `buf` give the capacity of the result.

```python
import pyrmathdimensional as dim

assert dim.parse_dimension("L T^-1") == (0, 1, -1, 0, 0, 0, 0)
assert dim.rank([(0, 1), (0, 0, 1)]) == 2
assert dim.format_dimension((0, 1), 32) == "L"
```

## NaN and infinity

NaN and infinity are invalid inputs.

```python
import pyrmathdimensional as dim

for value in (float("nan"), float("inf")):
    try:
        dim.mach(value, 1.0)
    except dim.InvalidInputError as error:
        assert error.name == "v"
    else:
        raise AssertionError
```

## Exceptions

All calculation errors are subclasses of `DimensionalError`.
The class follows the error kind, which is the low byte of the C status code.

| Class | Also a | C kind | Rust error |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | 1 | `Error::InvalidInput` |
| `NoValueError` | `ArithmeticError` | 2 | `Error::NoValue` |
| `NullPointerError` | | 3 | none |
| `PanicError` | | 4 | none |
| `UnknownError` | | 5 | any other error |

```python
import pyrmathdimensional as dim

try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except ValueError as error:
    assert isinstance(error, dim.InvalidInputError)
    assert error.kind == dim.ErrorKind.INVALID_INPUT
    assert error.name == "mu"
else:
    raise AssertionError
```

## Status and position fields

The fields `status` and `position` depend on the layer that runs the function.
The ctypes layer gives the C status code and the argument position.
The pyo3 module gives the error kind as `status`, and `position` is `None`.
Use the class, `name` and `reason` in code that must work with both layers.

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default value.
Two argument names end with an underscore: `lambda_` and `vars_`.

```python
import pyrmathdimensional as dim

assert dim.mach(c=2.0, v=3.0) == 1.5
assert dim.knudsen(lambda_=1.0, l=2.0) == 0.5
assert dim.rank(vars_=[(0, 1)]) == 1
```

## Threads and the GIL

You can call the functions from many threads at the same time.
The pyo3 functions release the GIL for the calculation.
The ctypes layer releases the GIL during the native call.

## The backend in use

The package uses the pyo3 module when it can import it, else the ctypes layer.
`BACKEND` shows the result.
The pyo3 module does not have all functions, for example `find` and `pi_groups`.
These functions use the ctypes layer, also when `BACKEND` is `"pyo3"`.
The import always needs the C library.

```python
import pyrmathdimensional as dim

assert dim.BACKEND in ("pyo3", "ctypes")
```

## Differences from the Rust API

- A Python function raises an exception where the Rust function returns an error.
- The suffix `_f32` selects the precision, but the Rust functions are generic over the number type.
- Dimensions and sequence results are tuples.
- `pi_groups` returns rows of `fractions.Fraction`.
- `find` returns a frozen dataclass `Number`.
- The package does not convert units, so use one coherent unit system.

```python
from fractions import Fraction

import pyrmathdimensional as dim

groups = dim.pi_groups([(0, 1), (0, 1)], [0], 1)
assert all(isinstance(exponent, Fraction) for exponent in groups[0])
assert dim.find("Re").function == "reynolds"
```

## Source package and free-threaded wheels

The job `sdist` of `wheels.yml` builds a source package with `maturin sdist`; it holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built C library, because the module file `_native_pyo3` keeps the C functions itself (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`) and the ctypes layer loads them from that file as its last choice.
The job `freethreaded` builds wheels for Python 3.14t with `--no-default-features --features free-threaded`, which turns off the abi3 feature and declares the module with `gil_used = false`.
Both jobs name their artifacts `extra-...`, so the job `publish` does not take them.
