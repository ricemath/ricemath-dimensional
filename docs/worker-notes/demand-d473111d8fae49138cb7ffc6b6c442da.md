Implement the C smoke test, runnable documentation example, and C API guide within the task's seven named paths.
Read the plan and existing C ABI first; use its signatures and layout as the source of truth.
Run focused C checks, verify deliberate mismatch detection without persisting protected-file changes, and run the project gate.
Record check counts, new-file lengths, timing, and any blocked validation here for the launcher commit.
- 2026-12-02T11:30:16Z launcher: no commit for 60 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-d473111d8fae49138cb7ffc6b6c442da.md.
Read the plan, provenance, header, adapter implementations, layout assertions, thread tests, and gate; wrote the C smoke test before adding gate integration.
Added the example and guide, including detail ownership and mappings; README/changelog/plan edits follow the specified placement and text. Next compile both C files and capture actual example output.
Focused smoke build passed 200 checks; compiled and ran the example, then copied its output directly into the guide. Full gate started with existing steps unchanged and two C checks appended.
