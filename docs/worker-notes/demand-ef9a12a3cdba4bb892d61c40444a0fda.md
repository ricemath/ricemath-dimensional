# DIMEN-OWNER-FIX-ROOT-RELEASE-FILES

Add seed release files the root allowlist permits: `.zenodo.json`, `.github/workflows/ci.yml`, and `.github/workflows/gate-setup.sh`. Keep owner fields in `CITATION.cff` and `.zenodo.json` blank. Pin workflow `uses:` lines by full hash; install Rust 1.100.1 with rustup, not dtolnay/rust-toolchain. Add one `tools/gate.sh` step that checks those files, plus prerequisite tests that a filled `doi` fails.

Next: read AGENTS.md, PLAN.md, CITATION.cff, tools/gate.sh, and the existing workflow tests.
