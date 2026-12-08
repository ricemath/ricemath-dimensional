Plan: bump this repo's own version 0.1.0 -> 0.1.1 (manifests, lock own entries, language folders, docs), keep history text.
Add a gate step that fails when python/pyproject.toml version differs from root Cargo.toml; update docs/python-release.md.
- t1: surveyed `git grep 0.1.0`; next edit.
- t7: versions bumped, own lock entries only, gate step, test, release doc (a compound shell edit was rejected, redone in parts); next verify.
