# demand-9336d7ce notes
Fix refurb lint-red finding (report-error ValueError) on changed python files.
Plan: run refurb on changed files, fix findings, run pytest and gate.
- reverted __init__.pyi (refurb errors on duplicate .py/.pyi module when both passed); tests read BACKEND via vars(dim)
- ruff format fixed; running gate next
- 2026-12-07T22:50:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:51:39Z launcher: no commit for 61 s; 212 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:52:40Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-9336d7ce5e0d4ce1b3bcfd1e5b4b0653.md, python/.gitignore, python/pyproject.toml, python/pyrmdimensional/__init__.py, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- gate GREEN, wheel step ran (not SKIPPED); refurb clean on changed files. Done.
