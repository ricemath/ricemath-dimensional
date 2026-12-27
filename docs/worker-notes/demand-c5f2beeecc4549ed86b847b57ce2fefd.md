# worker notes demand-c5f2beeecc4549ed86b847b57ce2fefd
Plan: add pyright --verifytypes gate step, fix untyped public names in python/pyrmathdimensional.
Why: py.typed completeness is 89% (11 of 115 names incomplete); gate must enforce 100%.
Budget: 40 min; run only focused checks, not whole gate.
- fixed _errors.py: explicit classes, annotations; re-running verifytypes
- gate step added; verifytypes exit 0 at 100%. next: ruff + python tests
- last: ruff ok, pyright 100% exit 0. C lib not built here so pytest not run (gate runs it on head). committing.
