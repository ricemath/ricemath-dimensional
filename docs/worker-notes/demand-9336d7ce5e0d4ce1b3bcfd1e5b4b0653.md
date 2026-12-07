# demand-9336d7ce notes
Fix pyright findings: _native_pyo3 import symbol, _functions.DimensionalError/InvalidInputError attrs, BACKEND attr in stub, str|None Path arg.
Plan: add BACKEND to __init__.pyi, import errors from _errors, use importlib for _native_pyo3, guard native.__file__.
- pyright 0 errors, ruff clean; running pytest
- 2026-12-07T22:44:54Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/pyrmdimensional/__init__.pyi, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:45:55Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/pyrmdimensional/__init__.pyi, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
