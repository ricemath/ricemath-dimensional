Plan: fix vulture 'unused variable' findings in python/pyrmathdimensional/_errors.py (lines 24-33) by removing or using the unused names without changing public behaviour; then run pyright verifytypes and the focused tests.
- 22:12 moved class-level annotations into __init__ as explicit typed assignments; next: vulture + pyright verifytypes + pytest
