# Python package

## Argument errors

For numeric domain errors, the first invalid argument in signature order is reported,
even when a numerator is zero. All arguments must pass validation before evaluation.
An argument that becomes nonfinite after conversion to `f32` gives `InvalidInput`
(`invalid_input` in the C status). A result overflow with valid finite inputs gives
`NoValue` (`no_value` in the C status).

## Install

```sh
pip install pyrmathdimensional
```

```python
import pyrmathdimensional
```

The package needs Python 3.11 or later. A wheel has no runtime dependency.
Wheels are built for Linux x86_64 and aarch64 (manylinux 2.28), macOS x86_64 and arm64 (11.0 or later),
and Windows AMD64.

### Build from source

You need Rust, maturin and a copy of the repository.
Run these commands in the repository root on Linux:

```sh
cargo build --release --locked -p ricemath-dimensional-capi
mkdir -p python/pyrmathdimensional/_lib
cp target/release/libricemath_dimensional_capi.so python/pyrmathdimensional/_lib/
cd python
maturin build --release --locked --out ../wheelhouse
pip install ../wheelhouse/*.whl
```

On macOS, copy `libricemath_dimensional_capi.dylib` instead.
On Windows, copy `ricemath_dimensional_capi.dll` instead.

## Status

The package `pyrmathdimensional` in `python/` is built with maturin as abi3 wheels (`cp311-abi3-<platform>`,
Python 3.11 and later). The wheel uses the compiled pyo3 module `pyrmathdimensional._native_pyo3`, and it
also holds the ctypes layer with the C library in `pyrmathdimensional/_lib/`. All example and test numbers
are test numbers, not property data.

`import pyrmathdimensional` imports `pyrmathdimensional._native_pyo3` when it is present, else it uses the
ctypes layer. `pyrmathdimensional.BACKEND` is `"pyo3"` or `"ctypes"`. A public name that the pyo3 module
does not have yet comes from the ctypes layer, and its errors are raised again as the pyo3 class of the
same name, so `except pyrmathdimensional.DimensionalError` catches the errors of both layers. A pyo3 error
has the error kind as `status`; the argument is in `name`.

## Why ctypes

The ctypes layer calls the C library of [docs/c-api.md](c-api.md) through `ctypes`. The Python code holds
no formula: each public function checks its arguments, calls one C function and turns the status into an
exception. It needs no compiler step and no dependency, so it stays as the fallback. The pyo3 module calls
the Rust crate directly and is the module in use in the wheel.

## Call overhead: ctypes and pyo3

A call through ctypes converts each argument and builds the C detail structure in Python; a pyo3 call
does this in compiled code. Measured with `timeit` (best of 5) on one Intel Xeon E5-2650 v4, Python 3.14,
release build: `reynolds` takes about 0.4 us through pyo3 and about 12 us through ctypes; `pi_value`
with three values takes about 8 us through pyo3 and about 46 us through ctypes. The numbers are the
call overhead of one machine, not a performance promise.

## Setup

Build the C library, then put the package on the path:

```sh
cargo build --release -p ricemath-dimensional-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads the library from `RICEMATH_DIMENSIONAL_LIB` when it is set, and from that path only.
Else it tries `_lib/` next to `_native.py` (the installed wheel), then
`target/release/libricemath_dimensional_capi.so` in the repository. If no library is found, the import
raises `LibraryNotFoundError`, and its message names all three places.

## API

Every function has the C argument order. Float functions give a `float`; the `_f32` functions use the
`float` C ABI. Sequences stand for the pointer and length pair of C. `out` and `buf` give a capacity.
Result types: `rank` gives `int`; `format_dimension` gives `str`; `is_repeating_set` gives `bool`;
`product_dimension`, `nullspace_basis`, `default_repeating`, `repeating_by_preference`, `parse_dimension`
and `pi_groups` give tuples (`pi_groups` gives rows of `fractions.Fraction`); `catalog` gives a tuple of
`Number`; `find` gives one `Number`, a frozen dataclass with `symbol`, `name`, `function`, `definition`,
`denominator` and `factors` (a tuple of `Factor` with `dimension`, `exponent` and `name`).

| Python function | C function |
|---|---|
| `reynolds` | `rm_dimensional_reynolds` |
| `reynolds_f32` | `rm_dimensional_reynolds_f32` |
| `reynolds_kinematic` | `rm_dimensional_reynolds_kinematic` |
| `reynolds_kinematic_f32` | `rm_dimensional_reynolds_kinematic_f32` |
| `mach` | `rm_dimensional_mach` |
| `mach_f32` | `rm_dimensional_mach_f32` |
| `froude` | `rm_dimensional_froude` |
| `froude_f32` | `rm_dimensional_froude_f32` |
| `euler` | `rm_dimensional_euler` |
| `euler_f32` | `rm_dimensional_euler_f32` |
| `strouhal` | `rm_dimensional_strouhal` |
| `strouhal_f32` | `rm_dimensional_strouhal_f32` |
| `knudsen` | `rm_dimensional_knudsen` |
| `knudsen_f32` | `rm_dimensional_knudsen_f32` |
| `weber` | `rm_dimensional_weber` |
| `weber_f32` | `rm_dimensional_weber_f32` |
| `capillary` | `rm_dimensional_capillary` |
| `capillary_f32` | `rm_dimensional_capillary_f32` |
| `bond` | `rm_dimensional_bond` |
| `bond_f32` | `rm_dimensional_bond_f32` |
| `prandtl` | `rm_dimensional_prandtl` |
| `prandtl_f32` | `rm_dimensional_prandtl_f32` |
| `nusselt` | `rm_dimensional_nusselt` |
| `nusselt_f32` | `rm_dimensional_nusselt_f32` |
| `biot` | `rm_dimensional_biot` |
| `biot_f32` | `rm_dimensional_biot_f32` |
| `peclet` | `rm_dimensional_peclet` |
| `peclet_f32` | `rm_dimensional_peclet_f32` |
| `stanton` | `rm_dimensional_stanton` |
| `stanton_f32` | `rm_dimensional_stanton_f32` |
| `fourier` | `rm_dimensional_fourier` |
| `fourier_f32` | `rm_dimensional_fourier_f32` |
| `schmidt` | `rm_dimensional_schmidt` |
| `schmidt_f32` | `rm_dimensional_schmidt_f32` |
| `sherwood` | `rm_dimensional_sherwood` |
| `sherwood_f32` | `rm_dimensional_sherwood_f32` |
| `lewis` | `rm_dimensional_lewis` |
| `lewis_f32` | `rm_dimensional_lewis_f32` |
| `mass_peclet` | `rm_dimensional_mass_peclet` |
| `mass_peclet_f32` | `rm_dimensional_mass_peclet_f32` |
| `grashof` | `rm_dimensional_grashof` |
| `grashof_f32` | `rm_dimensional_grashof_f32` |
| `rayleigh` | `rm_dimensional_rayleigh` |
| `rayleigh_f32` | `rm_dimensional_rayleigh_f32` |
| `richardson` | `rm_dimensional_richardson` |
| `richardson_f32` | `rm_dimensional_richardson_f32` |
| `eckert` | `rm_dimensional_eckert` |
| `eckert_f32` | `rm_dimensional_eckert_f32` |
| `archimedes` | `rm_dimensional_archimedes` |
| `archimedes_f32` | `rm_dimensional_archimedes_f32` |
| `galilei` | `rm_dimensional_galilei` |
| `galilei_f32` | `rm_dimensional_galilei_f32` |
| `morton` | `rm_dimensional_morton` |
| `morton_f32` | `rm_dimensional_morton_f32` |
| `ohnesorge` | `rm_dimensional_ohnesorge` |
| `ohnesorge_f32` | `rm_dimensional_ohnesorge_f32` |
| `dean` | `rm_dimensional_dean` |
| `dean_f32` | `rm_dimensional_dean_f32` |
| `rossby` | `rm_dimensional_rossby` |
| `rossby_f32` | `rm_dimensional_rossby_f32` |
| `ekman` | `rm_dimensional_ekman` |
| `ekman_f32` | `rm_dimensional_ekman_f32` |
| `cauchy` | `rm_dimensional_cauchy` |
| `cauchy_f32` | `rm_dimensional_cauchy_f32` |
| `stokes_number` | `rm_dimensional_stokes_number` |
| `stokes_number_f32` | `rm_dimensional_stokes_number_f32` |
| `hartmann` | `rm_dimensional_hartmann` |
| `hartmann_f32` | `rm_dimensional_hartmann_f32` |
| `jakob` | `rm_dimensional_jakob` |
| `jakob_f32` | `rm_dimensional_jakob_f32` |
| `stefan` | `rm_dimensional_stefan` |
| `stefan_f32` | `rm_dimensional_stefan_f32` |
| `graetz` | `rm_dimensional_graetz` |
| `graetz_f32` | `rm_dimensional_graetz_f32` |
| `boiling` | `rm_dimensional_boiling` |
| `boiling_f32` | `rm_dimensional_boiling_f32` |
| `damkohler` | `rm_dimensional_damkohler` |
| `damkohler_f32` | `rm_dimensional_damkohler_f32` |
| `thiele_modulus` | `rm_dimensional_thiele_modulus` |
| `thiele_modulus_f32` | `rm_dimensional_thiele_modulus_f32` |
| `mass_stanton` | `rm_dimensional_mass_stanton` |
| `mass_stanton_f32` | `rm_dimensional_mass_stanton_f32` |
| `mass_biot` | `rm_dimensional_mass_biot` |
| `mass_biot_f32` | `rm_dimensional_mass_biot_f32` |
| `rank` | `rm_dimensional_rank` |
| `product_dimension` | `rm_dimensional_product_dimension` |
| `format_dimension` | `rm_dimensional_format_dimension` |
| `parse_dimension` | `rm_dimensional_parse_dimension` |
| `nullspace_basis` | `rm_dimensional_nullspace_basis` |
| `default_repeating` | `rm_dimensional_default_repeating` |
| `repeating_by_preference` | `rm_dimensional_repeating_by_preference` |
| `is_repeating_set` | `rm_dimensional_is_repeating_set` |
| `pi_groups` | `rm_dimensional_pi_groups` |
| `pi_value` | `rm_dimensional_pi_value` |
| `prototype_value` | `rm_dimensional_prototype_value` |
| `pi_value_f32` | `rm_dimensional_pi_value_f32` |
| `prototype_value_f32` | `rm_dimensional_prototype_value_f32` |
| `catalog` | `rm_dimensional_catalog` |
| `find` | `rm_dimensional_find` |

Error classes: `DimensionalError` is the base class. `InvalidInputError` is also a `ValueError`,
`NoValueError` is also an `ArithmeticError`; `NullPointerError`, `PanicError` and `UnknownError` follow the
C kinds. `ErrorKind` is an `IntEnum` of the kinds. Each exception has the fields `status` (the C code),
`kind`, `kind_name`, `name` (the argument field), `reason` and `position` (the C argument position, or
`None`). The fields `expected`, `found`, `index`, `expected_value` and `found_value` exist only when the
C detail sets them. `Factor`, `Number`, `LibraryNotFoundError` and `__version__` complete `__all__`.

Uncertain inputs: a scalar function also takes numbers that have the attributes `nominal` and `std_dev`
(any package; none is imported). The plain call is tried first and keeps its errors. The result is
`value + sum(g[i] * (x[i] - x[i].nominal))` built with the operators of the caller's type, where `g` are
the gradients of the C `_propagate` function. An input with a `covariance(other)` method, or one object
used twice, gives the correlation matrix. `NearLimitWarning` (a `UserWarning`) names an input near a
limit or corner. `BindingError` is the base of `BadStdDevError` (names `std_dev`), `BadCorrelationError`
and `UnavailableOutputError`; each has `input`. `UncertainResult` holds `value`, `std_dev` and the
`unavailable` map of reasons (a field that is not available is `None`). A measured array element raises
`TypeError`. The overloads in `__init__.pyi` come from `tools/gen_python_stubs.py`.

Side by side: `dim.reynolds(2.0, 3.0, 4.0, 2.0)` is a plain call and `dim.reynolds(2.0, speed, 4.0, 2.0)` is
a measured call, where `speed` has `nominal` 3.0 and a `std_dev`. Plain calls do not change: plain numbers
give the same type and the same bits as before, and no uncertainty package is imported.

## Threads

Functions may be called from many threads at the same time. The C library has no state, each call makes
its own detail struct, and `ctypes` releases the interpreter lock during the native call.
`python/tests/test_threads.py` runs every fixture function in 8 threads, 4 times each.

## Equal bits

`python/tests/test_replay.py` replays every row of the fixtures through the package. Results, status
codes and detail fields equal the Rust core bit for bit; `test_threads.py` shows that threads give the
same bits as a serial run.

## Example

The program is [python/examples/example.py](../python/examples/example.py). It prints the lines of the C
example in the same formats. `python/tests/test_example.py` runs it and compares its output with this block,
and this block with the block of [docs/c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
Re: 74715.5688622755
Re f32: 74715.6
rank: 2
repeating: 0 2
pi: -1/2 1/1 0/1
nullspace: 2 -1 0 1
pressure: M L^-1 T^-2
catalog: Reynolds number; reynolds; rho v l / mu
error: 1025; kind 1; invalid_input; position 3; field mu
```

## Batch tables

Use `reynolds_batch`, `mach_batch`, `prandtl_batch` or `nusselt_batch` for a table of
native double buffers in one C call; use the plain name for one number.
Each accepts one one-dimensional buffer per scalar input, in scalar argument order
(`length` names the length column in Python). Arrays, memoryviews (including strided
views), and packed native double bytes are accepted; input buffers are copied into
aligned storage and may be read-only. All columns must have the same length.
The result is `(values, failure)`: `values` is an owned `array('d')`, and `failure`
is `None` or `(index, error)` for the first invalid row. Invalid rows contain NaN;
other rows retain the exact scalar bits. Unequal lengths raise `InvalidInputError`.
The C ABI serves these calls with either Python backend.

```python
from array import array
import pyrmathdimensional as dim
values, failure = dim.mach_batch(array('d', [2.0, 6.0]), array('d', [4.0, 4.0]))
assert values.tolist() == [0.5, 1.5] and failure is None
```

See `python/examples/batch.py` for first-error handling.
