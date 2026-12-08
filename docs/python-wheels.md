# pyrmathdimensional wheels

## Platforms

The [wheels workflow](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |

The Linux wheels need glibc 2.28 or later.
The macOS wheels need macOS 11.0 or later.
The workflow builds no musllinux wheel.

## Contents of a wheel

- The compiled pyo3 module `pyrmathdimensional._native_pyo3`.
- The C library in `pyrmathdimensional/_lib/`.
- The Python code, which includes the ctypes layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.

## Dependencies

A wheel has no runtime dependency.

## Source distribution

The workflow does not build a source distribution.
To build the package yourself, see [Build from source](python-install.md#build-from-source).

## How the workflow runs

A tag that starts with `v` starts the workflow.
A person can also start it by hand.
For each platform, the workflow builds the wheel and installs it.
It then runs the replay tests and the pyo3 wheel tests.
It saves each wheel as a workflow artifact.
The workflow has no publish step.
