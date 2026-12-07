Attempt 2: fix the bloat finding (401 lines over 400).
Plan: shrink the added witness tests in tests/sverif.rs by reusing existing helpers and merging duplicates,
keep every D6.3/D6.4/D6.6/D7.2 witness, then run `cargo test --offline --test sverif` and tools/gate.sh.
- Compressed binding/doc/word lists (BINDINGS const shared by D6.5 and D6.7); diff now ~368 lines. Running tests next.
- 2026-12-07T06:03:06Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e02e130a0b3c4ee8a764746b0e9d0dfd.md, tests/sverif.rs.
- 2026-12-07T06:04:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e02e130a0b3c4ee8a764746b0e9d0dfd.md, tests/sverif.rs.
- 2026-12-07T06:05:07Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e02e130a0b3c4ee8a764746b0e9d0dfd.md, tests/sverif.rs.
- sverif tests 57 passed; tools/gate.sh last line GATE GREEN. Done.
