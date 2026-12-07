KEY_TAIL: SVERIF-FIX-1-CGO-MISSING-FUNCTIONS
TITLE: Dimensional SVERIF fix 1: add the 22 missing functions to the Go cgo binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.11, D5.15): go/cgo/dimensionalcgo.go lacks Archimedes, Galilei, Morton, Ohnesorge, Dean, Rossby, Ekman, Cauchy, StokesNumber, Hartmann, Jakob, Stefan, Graetz, Boiling, Damkohler, ThieleModulus, MassStanton, MassBiot, PiValue, PrototypeValue, RepeatingByPreference and IsRepeatingSet. It turns on the ignored test `cgo_binding_exports_every_function` in tests/sverif.rs (remove its ignore line). Files it may change: go/cgo/, tests/sverif.rs (the ignore line only). Check first that no open binding row already adds these names. Pass when: `cargo test --offline --test sverif` passes with the ignore line removed and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given go/cgo/dimensionalcgo.go, when tests/sverif.rs `cgo_binding_exports_every_function` runs without ignore, then it passes.
2. Given each of the 22 functions in f64 and f32, when the cgo test replays its fixture rows, then every value is within the route bound and every error maps to the pure Go error.
3. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-2-BINDING-REPLAY-TESTS
TITLE: Dimensional SVERIF fix 2: replay the extension fixtures in the C and Python binding tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D5.15): capi/tests/replay.rs replays only the three files of tests/fixtures (it reads no file of tests/data, so no row of the 18 extension float functions, pi_value, prototype_value, repeating_by_preference or is_repeating_set); python/tests/test_replay.py names the extension functions but the check of its data source is left to this row. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, python/tests/test_replay.py. Limits: tests only. Pass when: `cargo test --offline -p ricemath-dimensional-capi` passes with the new replay rows and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given tests/data/*.tsv, when capi/tests/replay.rs runs, then every row of every extension float function is replayed in f64 and f32 and its value or error is checked.
2. Given a wrong result injected by a probe, when the replay runs, then it fails.
3. Given python/tests/test_replay.py, when it runs, then the same extension rows are checked through ctypes.
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-3-UNCHECKED-STATEMENTS
TITLE: Dimensional SVERIF fix 3: tests for the statements of dod.md marked SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md: the statements marked SKIPPED (D1.1, D1.2, D1.12 to D1.14, D1.17, D3.1, D3.2, D3.4 to D3.7, D3.9 to D3.21, D4.1 to D4.7, D4.9 to D4.18, D5.4 to D5.6, D5.9, D5.10, D5.12, D5.14, D6.1 to D6.7, D7.2 to D7.5, D7.7) have no proof. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each SKIPPED statement of D3, when tests/sverif.rs runs, then a test checks its edge or error case with the variant and the argument name.
2. Given each SKIPPED statement of D4, when tests/sverif.rs runs, then a test checks its property on fresh inputs.
3. Given a statement that fails, when a test shows it, then the test is marked ignored with the finding id and the report is updated.
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.
