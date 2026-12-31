I will read PLAN and the existing documentation example runner first.
I will add the worked examples page and README link within the named scope.
I will add or adapt focused Rust coverage for page examples and wrong results.
I will run focused checks, then report exact evidence without running the full gate.
The page and README link are written; the first version exposed the nullspace buffer API, so I corrected that example.
I added Rust coverage that calculates each displayed result and checks that the Rust and Python blocks exist.
Next I will run rustfmt, the focused integration test, and the user page/link checks.
- 2026-12-31T06:34:09Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: README.md, docs/pages/examples.md, docs/worker-notes/demand-f89a1c5d4de34d3a9287dd092ec5c27c.md, tests/worked_examples.rs.
The focused Rust test and Clippy check pass; the page checks and repository basics check pass too.
The test ties both language input examples to the calculated outputs, so a changed input or printed number is caught.
I did not run the whole gate because its measured duration can exceed this session's remaining time; the factory will run it.
Final check: formatting, the focused test, focused Clippy, page checks, basics, and diff whitespace checks are green.
