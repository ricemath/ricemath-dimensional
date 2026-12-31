I will read PLAN and the existing documentation example runner first.
I will add the worked examples page and README link within the named scope.
I will add or adapt focused Rust coverage for page examples and wrong results.
I will run focused checks, then report exact evidence without running the full gate.
The page and README link are written; the first version exposed the nullspace buffer API, so I corrected that example.
I added Rust coverage that calculates each displayed result and checks that the Rust and Python blocks exist.
Next I will run rustfmt, the focused integration test, and the user page/link checks.
