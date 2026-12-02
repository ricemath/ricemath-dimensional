Implement the C smoke test, runnable documentation example, and C API guide within the task's seven named paths.
Read the plan and existing C ABI first; use its signatures and layout as the source of truth.
Run focused C checks, verify deliberate mismatch detection without persisting protected-file changes, and run the project gate.
Record check counts, new-file lengths, timing, and any blocked validation here for the launcher commit.
- 2026-12-02T11:30:16Z launcher: no commit for 60 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-d473111d8fae49138cb7ffc6b6c442da.md.
Read the plan, provenance, header, adapter implementations, layout assertions, thread tests, and gate; wrote the C smoke test before adding gate integration.
Added the example and guide, including detail ownership and mappings; README/changelog/plan edits follow the specified placement and text. Next compile both C files and capture actual example output.
Focused smoke build passed 200 checks; compiled and ran the example, then copied its output directly into the guide. Full gate started with existing steps unchanged and two C checks appended.
First gate run caught double promotion in two f32 expected-value comparisons; added an explicit float cast in the shared macro. Running clang-tidy/cppcheck before retrying the gate.
Mutation checks: generator changed in memory to emit int32_t den in an isolated generated header; smoke failed as expected (exit 1). Altered example output in a target copy failed the actual example step; original files stayed intact. Both new no-cc branches printed SKIPPED and ended GATE GREEN. Added steps took 1.682 s.
Clang-tidy passed after moving check reporting into a helper to avoid macro complexity and separating declarations. Retrying the full gate; both deliberate mismatch checks already failed as intended and both no-cc branches passed.
Full gate passed strict C warnings, analyzer, sanitizer, clang-tidy, cppcheck, workspace tests, and unchanged doc_examples tests; host no_std checks are now running. Scope review shows only the seven task files plus required worker notes, with 390 added lines so far.
Final source sizes: smoke.c 157 lines, example.c 41 lines, c-api.md 147 lines; 200 smoke checks and 1.682 seconds for the appended gate steps. No named API changed. README placement and example length checked; git diff shows gate additions only (a separate captured-base comparison was inconclusive because command output was shortened).
