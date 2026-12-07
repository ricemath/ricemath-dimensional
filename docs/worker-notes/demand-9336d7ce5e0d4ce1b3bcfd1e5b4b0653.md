# demand-9336d7ce notes
Plan: switch python/pyproject.toml to maturin (pyo3 module pyrmdimensional._native_pyo3 + ctypes layer), __init__ prefers _native_pyo3 else ctypes,
replay via pyo3 in test_replay.py, gate wheel step builds with maturin offline, wheels.yml uses maturin-action, docs/python.md note.
- wrote pyproject (maturin) and __init__ (pyo3 first, ctypes fallback with error translation); now building wheel offline
- 2026-12-07T22:25:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py.
- replay via pyo3: kind-only status compare (pyo3 status has no position), format_dimension cap without NUL
- committed tests + wheels.yml; next gate.sh wheel step and docs
- gate wheel step + docs written; measured pyo3 0.4us vs ctypes 12us reynolds; next run python tests + ruff
- in-tree pytest green; next full gate run
- 2026-12-07T22:28:45Z launcher: no commit for 60 s; 370 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:29:48Z launcher: no commit for 60 s; 432 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:30:52Z launcher: no commit for 61 s; 497 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:31:53Z launcher: no commit for 60 s; 558 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
