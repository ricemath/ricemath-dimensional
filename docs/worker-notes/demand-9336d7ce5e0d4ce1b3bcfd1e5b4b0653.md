# demand-9336d7ce notes
Plan: switch python/pyproject.toml to maturin (pyo3 module pyrmdimensional._native_pyo3 + ctypes layer), __init__ prefers _native_pyo3 else ctypes,
replay via pyo3 in test_replay.py, gate wheel step builds with maturin offline, wheels.yml uses maturin-action, docs/python.md note.
