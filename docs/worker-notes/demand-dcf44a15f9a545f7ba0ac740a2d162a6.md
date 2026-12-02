I will add caller-owned error detail checks to the C replay, thread, and smoke tests.
I will preserve the existing fixtures and implementation, except for the required temporary mutation check.
I will run focused tests, restore the temporary mutation, and run the declared gate.
The launcher handles commits; this record will capture verification and any differences.
- 2026-12-02T11:49:24Z launcher: no commit for 61 s; 152 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:50:26Z launcher: no commit for 60 s; 215 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:51:28Z launcher: no commit for 60 s; 276 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:52:29Z launcher: no commit for 60 s; 338 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:53:30Z launcher: no commit for 60 s; 398 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
Added shared replay detail/null-retry checks, per-call thread details, and 34 C smoke lines; focused Rust compilation is next.
Fixed a tuple return compile error in threads; replay and threads pass in 0.20 s and 0.00 s, with unchanged 311/311/194 error totals. Next: C smoke and mutation sensitivity.
Mutation experiment: finish skipped detail writes on success; replay failed (exit 101), C smoke failed (exit 1, zero-detail memcmp). Restored capi/src/lib.rs exactly. Include these results in the launcher commit message.
Baseline C smoke passes 228 checks. Removed a duplicate match arm flagged by clippy; full declared gate is running after exact implementation restoration.
- 2026-12-02T11:57:04Z launcher: no commit for 60 s; 612 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:58:05Z launcher: no commit for 61 s; 674 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T11:59:07Z launcher: no commit for 61 s; 735 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T12:00:07Z launcher: no commit for 60 s; 795 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
- 2026-12-02T12:01:07Z launcher: no commit for 60 s; 856 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-dcf44a15f9a545f7ba0ac740a2d162a6.md.
Gate found C lint issues: combined declarations and direct struct memcmp with float members. Split declarations and compare explicit unsigned-char object representations, preserving the required zero-byte check; C smoke additions remain below 40 lines.
The corrected gate passes Rust lint, C lint, and Python lint; workspace tests are building. Final diff contains the three test files plus this required worker record, with no implementation changes.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including C lint, 228 smoke checks, workspace/no_std tests, microcontroller builds, and C examples. Replay totals remain 311/311/194; mutation failures are recorded above for the launcher commit message. No implementation or fixture changes remain.
