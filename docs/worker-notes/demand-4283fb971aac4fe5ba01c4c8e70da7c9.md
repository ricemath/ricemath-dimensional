I will expose the completed dimensional functions at the crate root and replay all fixtures into a deterministic validation report.
I will add a report comparison to the existing gate and prove that a changed report is rejected.
I will preserve fixture and helper sources, limit changes to the named paths, and record test outcomes here for the launcher.
The mass dependency is present. CodeGraph reports an empty index; I used repository sources and added the root-import doctest first.
- 2026-12-01T14:02:00Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-4283fb971aac4fe5ba01c4c8e70da7c9.md, src/lib.rs.
The new root-import doctest failed with unresolved imports before implementation. Root exports and all 57 report entries now compile and replay successfully; lint and report checks are next.
Clippy passed after the single authorized helper-module expectation and baseline entry. Added Rust coverage and byte-determinism tests in the example.
The gate completed standard, no_std, doc, and microcontroller checks, but its lint checker diagnosed baseline count 1 versus 4. The checker counts individual lints, not attributes; I retained exactly one attribute and recorded its four lints in the authorized baseline path. No lint rule was changed.
