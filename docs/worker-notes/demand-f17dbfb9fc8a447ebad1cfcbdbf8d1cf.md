Plan: add tools/check_assistant.py, docs/assistant/{functions.json,questions.tsv}, gate step, pyproject package data, test.
built capi lib (cargo --offline); 55 public fns; reading docs/pages/functions.md for facts; next write functions.json via generator script in /tmp
- 2026-12-31T13:32:36Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-f17dbfb9fc8a447ebad1cfcbdbf8d1cf.md.
gen script /tmp/gen.py builds docs/assistant/functions.json from docs + handwritten table; then tools/check_assistant.py --write
wrote tools/check_assistant.py (+dataclass in simple), functions.json skeleton; next questions.tsv, --write, ruff, gate.d step, pyproject, test
done: all files written, check/self-test/pytest pass, ruff clean; committing
