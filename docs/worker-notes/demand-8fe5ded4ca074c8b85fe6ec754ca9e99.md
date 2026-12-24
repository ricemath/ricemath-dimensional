Plan: check gate.sh for fortran/cobol steps; check missing COBOL fns; add gate steps + tests.
- read gate/cobol run.sh; next: add 4 COBOL fn checks to api.cob, gate steps, fortran tests
- wrote make_array_cases.py; next arrays.cob + run.sh + gate
- arrays.cob written; fixing run.sh -Q flag, running
- 2026-12-24T21:25:15Z launcher: no commit for 60 s; 308 s elapsed. Files changed so far: cobol/tests/arrays.cob, cobol/tests/run.sh, cobol/tools/make_array_cases.py, docs/worker-notes/demand-8fe5ded4ca074c8b85fe6ec754ca9e99.md.
- run.sh fixed (static call, dispatch, f32 slot hack); arrays check next
- fortran test + gate steps committed; next docs, changelog, run gate pieces (lint)
- docs done; running gate lints
- 2026-12-24T21:32:47Z launcher: no commit for 60 s; 760 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/examples/pigroup.cob, cobol/tests/DISPATCH.cpy, cobol/tests/api.cob, cobol/tests/arrays.cob, cobol/tests/replay.cob, cobol/tests/run.sh, cobol/tools/gen_dispatch.py, cobol/tools/make_array_cases.py, docs/worker-notes/demand-8fe5ded4ca074c8b85fe6ec754ca9e99.md, fortran/README.md.
- 2026-12-24T21:33:52Z launcher: no commit for 60 s; 825 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/examples/pigroup.cob, cobol/tests/DISPATCH.cpy, cobol/tests/api.cob, cobol/tests/arrays.cob, cobol/tests/replay.cob, cobol/tests/run.sh, cobol/tools/gen_dispatch.py, cobol/tools/make_array_cases.py, docs/worker-notes/demand-8fe5ded4ca074c8b85fe6ec754ca9e99.md, fortran/README.md.
