# Install pyrmathdimensional

## Install with pip

```sh
pip install pyrmathdimensional
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
One wheel serves Python 3.11 and later on its platform.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathdimensional
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathdimensional
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathdimensional as dim; print(dim.reynolds(2.0, 3.0, 4.0, 2.0))"
```

The command prints `12.0`.
This Python code does the same check:

```python
import pyrmathdimensional as dim

assert dim.reynolds(2.0, 3.0, 4.0, 2.0) == 12.0
```

## Build from source

Use this procedure when no wheel matches your platform.
You need a copy of the [repository](https://github.com/ricemath/ricemath-dimensional).
You need Rust from the `stable` channel, as `rust-toolchain.toml` sets it.
You also need maturin 1.9 or later, but earlier than 2.

Run these commands in the repository root on Linux:

```sh
cargo build --release --locked -p ricemath-dimensional-capi
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
mkdir -p python/pyrmathdimensional/_lib
cp target/release/libricemath_dimensional_capi.so python/pyrmathdimensional/_lib/
cd python
maturin build --offline --locked --release --quiet -o ../target/wheels
pip install ../target/wheels/*.whl
```

On macOS, copy `libricemath_dimensional_capi.dylib` instead.
On Windows, copy `ricemath_dimensional_capi.dll` instead.

## Use your own C library

Set `RICEMATH_DIMENSIONAL_LIB` to the path of the C library that you built.
The package then loads the library from that path only.
Run this command in the repository root on Linux:

```sh
export RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.so"
```

Without this variable, the package first looks in its `_lib/` folder.
Then it looks in `target/release/` of the repository.

## When no library is found

The import raises `LibraryNotFoundError`, a subclass of `OSError`.
The message names the three places:

```text
RICEMATH_DIMENSIONAL_LIB=None; wheel=<package folder>/_lib/<library file>; repo=<folder>/target/release/<library file>
```

## Uninstall

```sh
pip uninstall pyrmathdimensional
```
