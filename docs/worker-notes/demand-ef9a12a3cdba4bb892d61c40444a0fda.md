# DIMEN-OWNER-FIX-ROOT-RELEASE-FILES

Add seed release files the root allowlist permits: `.zenodo.json`, `.github/workflows/ci.yml`, and `.github/workflows/gate-setup.sh`. Keep owner fields in `CITATION.cff` and `.zenodo.json` blank. Pin workflow `uses:` lines by full hash; install Rust 1.100.1 with rustup, not dtolnay/rust-toolchain. Add one `tools/gate.sh` step that checks those files, plus prerequisite tests that a filled `doi` fails.

Next: read AGENTS.md, PLAN.md, CITATION.cff, tools/gate.sh, and the existing workflow tests.
Read the gate, citation file, and prerequisite tests. CITATION.cff already leaves orcid, doi, and date-released absent. miss_hit on this box prints MISS_HIT 0.9.44. rustc is 1.100.1. Next: add .zenodo.json, ci.yml, gate-setup.sh, the release-file gate step, and doi failure tests.
Wrote .zenodo.json, ci.yml, gate-setup.sh, the release-file step, and prerequisite tests. Next: bash -n and node --test on the prerequisite file.
bash -n passed for both scripts. node --test .github/workflows/gate-prerequisites.mjs: 56 passed, 0 failed. mh_style is MISS_HIT 0.9.44 from ~/.local/share/miss_hit, not the system pip list. Next: run nice -n 10 tools/gate.sh.
- 2026-12-05T00:04:53Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:05:53Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:06:54Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:07:56Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:08:58Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:10:03Z launcher: no commit for 60 s; 400 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:11:34Z launcher: no commit for 60 s; 491 s elapsed. Files changed so far: docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md.
- 2026-12-05T00:15:07Z launcher: no commit for 60 s; 705 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md, tools/gate.sh.
- 2026-12-05T00:16:12Z launcher: no commit for 64 s; 770 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md, tools/gate.sh.
- 2026-12-05T00:17:13Z launcher: no commit for 60 s; 830 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md, tools/gate.sh.
- 2026-12-05T00:18:13Z launcher: no commit for 60 s; 891 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md, tools/gate.sh.
- 2026-12-05T00:19:19Z launcher: no commit for 65 s; 956 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ef9a12a3cdba4bb892d61c40444a0fda.md, tools/gate.sh.
