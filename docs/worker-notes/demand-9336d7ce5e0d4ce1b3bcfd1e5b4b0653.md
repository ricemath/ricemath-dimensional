# demand-9336d7ce notes
Fix refurb lint-red finding (report-error ValueError) on changed python files.
Plan: run refurb on changed files, fix findings, run pytest and gate.
- reverted __init__.pyi (refurb errors on duplicate .py/.pyi module when both passed); tests read BACKEND via vars(dim)
- ruff format fixed; running gate next
