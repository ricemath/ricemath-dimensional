# demand-9336d7ce notes
Fix pyright findings: _native_pyo3 import symbol, _functions.DimensionalError/InvalidInputError attrs, BACKEND attr in stub, str|None Path arg.
Plan: add BACKEND to __init__.pyi, import errors from _errors, use importlib for _native_pyo3, guard native.__file__.
- pyright 0 errors, ruff clean; running pytest
