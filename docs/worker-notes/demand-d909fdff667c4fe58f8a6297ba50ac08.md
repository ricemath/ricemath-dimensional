# Worker notes demand-d909fdff667c4fe58f8a6297ba50ac08
- Plan: replace tools/gen_number_forms.py with the full text (tabs written to scratch, expanded to 4 spaces), check sha256.
- Then add gate step (tools/gate.d/12-number-forms.sh or gate.sh), AGENTS.md section '## Number forms', CHANGELOG entry.
- Run only focused checks: the python --check and the lint script. Do not run the whole gate.
- Turn ~5: gate step and AGENTS section already exist; main work = replace tools/gen_number_forms.py, then CHANGELOG.d part.
- Turn ~8: wrote full tools/gen_number_forms.py via scratch+expand; checking sha.
- 2026-12-31T14:13:12Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-d909fdff667c4fe58f8a6297ba50ac08.md, tools/gen_number_forms.py.
- 2026-12-31T14:14:13Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-d909fdff667c4fe58f8a6297ba50ac08.md, tools/gen_number_forms.py.
- Turn ~10: sha mismatch was 2-space docstring lines written as tab; fixed in scratch and re-expanded.
