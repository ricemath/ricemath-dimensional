# SVERIF report: Dimensional release 0.1

Base commit 5691ea3, checked 2026-12-06. Statements come from docs/sverif/dod.md.
Fresh points: tests/sverif/generated/fresh_points.tsv, made by tools/sverif/fresh_points.py
(mpmath 1.4.1 at 60 digits, upstream 1.3.1 as route X). Tests: tests/sverif.rs.

Grade: **C** (finding F1: one binding lacks functions). Findings F2 and F3 are grade B.

## Statements

Evidence key: T = `cargo test --offline --test sverif` (7 passed, 1 ignored); S = stub search;
L = `python3 -I tools/lint/check_fn_docs.py`; M = `python3 -I tools/check_fixtures.py`.
SKIPPED statements are grouped in finding F3. Nothing is marked yes without evidence.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | No dedicated exponent test beyond the existing exact tests; see F3 |
| D1.2 | SKIPPED | No consumer assertion for constants/Float; see F3 |
| D1.3 | yes | tests/sverif.rs `call` compiles `rank` and `product_dimension` and the fixture tests run them |
| D1.4 | yes | T: fresh_points_f64 and fresh_points_f32 call every flow function in both types |
| D1.5 | yes | T: same, forces functions |
| D1.6 | yes | T: same, mass functions |
| D1.7 | yes | T: same, heat functions |
| D1.8 | yes | T: same, convection functions |
| D1.9 | yes | T: same, forces2 functions |
| D1.10 | yes | T: same, forces3 functions |
| D1.11 | yes | T: same, heat2 and mass2 functions |
| D1.12 | SKIPPED | No signature-pointer test for caller-output slices; see F3 |
| D1.13 | SKIPPED | See F3 |
| D1.14 | SKIPPED | See F3 |
| D1.15 | yes | S: `grep -rnE 'todo!\|unimplemented!\|panic!' src/` gives no match; every float function runs in T |
| D1.16 | SKIPPED | Upstream documentation inventory not available (no network), as dod.md states |
| D1.17 | SKIPPED | See F3 |
| D2.1 | yes | T: fresh points for reynolds, reynolds_kinematic, mach, froude, euler, route O (mpmath) and X agree within the route bound |
| D2.2 | yes | T: fresh points, forces |
| D2.3 | yes | T: fresh points, mass |
| D2.4 | yes | T: fresh points, heat |
| D2.5 | yes | T: fresh points, convection |
| D2.6 | yes | T: fresh points, forces2 |
| D2.7 | yes | T: fresh points, forces3 |
| D2.8 | yes | T: fresh points, heat2 |
| D2.9 | yes | T: fresh points, mass2 |
| D2.10 | yes | T: `exact_notation_and_rank_edges`; exact.tsv replay by the existing fixture tests |
| D2.11 | yes | Existing exact fixtures (tests/fixtures/exact.tsv, checked by M); no fresh exact points were drawn |
| D2.12 | yes | Same as D2.11 |
| D2.13 | yes | Same as D2.11 |
| D2.14 | yes | T: fresh points include pi_value and prototype_value |
| D2.15 | yes | T: `exact_notation_and_rank_edges`; no route X provider exists for these formats |
| D3.1 | SKIPPED | See F3 |
| D3.2 | SKIPPED | See F3 |
| D3.3 | yes | T: `error_names_follow_signature_order` |
| D3.4 | SKIPPED | See F3 |
| D3.5 | SKIPPED | See F3 |
| D3.6 | SKIPPED | See F3 |
| D3.7 | SKIPPED | See F3 |
| D3.8 | yes | T: `overflow_gives_no_value_and_zero_speed_gives_zero` |
| D3.9 | SKIPPED | See F3 |
| D3.10 | SKIPPED | See F3 |
| D3.11 | SKIPPED | See F3 |
| D3.12 | SKIPPED | See F3 |
| D3.13 | SKIPPED | See F3 |
| D3.14 | SKIPPED | See F3 |
| D3.15 | SKIPPED | See F3 |
| D3.16 | SKIPPED | See F3 |
| D3.17 | SKIPPED | See F3 |
| D3.18 | SKIPPED | See F3 |
| D3.19 | SKIPPED | See F3 |
| D3.20 | SKIPPED | See F3 |
| D3.21 | SKIPPED | See F3 |
| D3.22 | yes | T: both variants reached (`error_names_follow_signature_order`, `overflow_gives_no_value_and_zero_speed_gives_zero`) |
| D4.1 | SKIPPED | See F3 |
| D4.2 | SKIPPED | See F3 |
| D4.3 | SKIPPED | See F3 |
| D4.4 | SKIPPED | See F3 |
| D4.5 | SKIPPED | See F3 |
| D4.6 | SKIPPED | See F3 |
| D4.7 | SKIPPED | See F3 |
| D4.8 | yes | T: `scale_properties` checks the scaling identities it names; the reynolds identity is covered by fresh points of both functions |
| D4.9 | SKIPPED | See F3 |
| D4.10 | SKIPPED | See F3 |
| D4.11 | SKIPPED | See F3 |
| D4.12 | SKIPPED | See F3 |
| D4.13 | SKIPPED | See F3 |
| D4.14 | SKIPPED | See F3 |
| D4.15 | SKIPPED | See F3 |
| D4.16 | SKIPPED | See F3 |
| D4.17 | SKIPPED | See F3 |
| D4.18 | SKIPPED | See F3 |
| D5.1 | yes | capi/tests/replay.rs replays the three fixture files in f64 and f32; capi/tests/smoke.c links C calls |
| D5.2 | yes | Same files; exact.tsv replayed |
| D5.3 | yes | capi/tests/replay.rs uses independent C error positions; smoke.c checks codes |
| D5.4 | SKIPPED | wasm surface not run in this row (no Node harness run); see F3 |
| D5.5 | SKIPPED | Same |
| D5.6 | SKIPPED | Same |
| D5.7 | yes | go/*_test.go name the F and S functions (forces, heat, pi); not run here, read only |
| D5.8 | yes | Read of go/pi_test.go and exact tests; not run here |
| D5.9 | SKIPPED | See F3 |
| D5.10 | SKIPPED | See F3 |
| D5.11 | no | F1: `cgo_binding_exports_every_function` fails, 22 names absent |
| D5.12 | SKIPPED | See F3 |
| D5.13 | yes | python/tests/test_replay.py names the extension functions and pi_value; its data source is not verified (F2) |
| D5.14 | SKIPPED | See F3 |
| D5.15 | no | capi/tests/replay.rs now replays tests/data (extension rows, f64 and f32; test replay_extensions_match_core_and_fixture_errors); F1 for cgo remains |
| D6.1 | SKIPPED | See F3 |
| D6.2 | SKIPPED | See F3 |
| D6.3 | SKIPPED | See F3 |
| D6.4 | SKIPPED | See F3 |
| D6.5 | SKIPPED | See F3 |
| D6.6 | SKIPPED | See F3 |
| D6.7 | SKIPPED | See F3 |
| D7.1 | yes | M: `check_fixtures: 6 files match tests/fixtures/MANIFEST`; fresh points come from mpmath and upstream, never from the crate |
| D7.2 | SKIPPED | See F3 |
| D7.3 | SKIPPED | See F3 |
| D7.4 | SKIPPED | See F3 |
| D7.5 | SKIPPED | See F3 |
| D7.6 | yes | T: `fresh_points_are_not_fixtures`; the first line of the tsv names the script, date, mpmath 1.4.1 and upstream 1.3.1 |
| D7.7 | SKIPPED | The gate result is stated in the last section; no_std and unsafe inspection not done here |

Docs check (D6.1 partial): L reports that all public functions have the required rustdoc sections.

## Findings

- **F1 (grade C, D5.11, D5.15)**: go/cgo/dimensionalcgo.go lacks 22 functions that the Rust crate and
  the pure Go binding export. Proof, from `cargo test --offline --test sverif -- --ignored`:

  ```
  test cgo_binding_exports_every_function ... FAILED
  missing in go/cgo: ["Archimedes", "Galilei", "Morton", "Ohnesorge", "Dean", "Rossby", "Ekman",
  "Cauchy", "StokesNumber", "Hartmann", "Jakob", "Stefan", "Graetz", "Boiling", "Damkohler",
  "ThieleModulus", "MassStanton", "MassBiot", "PiValue", "PrototypeValue",
  "RepeatingByPreference", "IsRepeatingSet"]
  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 7 filtered out
  ```

  The ignored test is `cgo_binding_exports_every_function`. No open binding row was checked in
  the task service (no access in this run): before the fix row starts, check that none adds these names.
- **F2 (grade B, D5.15)**: capi/tests/replay.rs replays only tests/fixtures/values.tsv,
  values_f32.tsv and exact.tsv. It reads no file of tests/data, so the extension functions are not
  replayed through C. The data source of python/tests/test_replay.py was not traced.
- **F3 (grade B, all SKIPPED statements)**: the statements marked SKIPPED above have no proof
  in this run: tests or tools for them were not written or not run (D1.1, D1.2, D1.12 to D1.14,
  D1.17, D3.1, D3.2, D3.4 to D3.7, D3.9 to D3.21, D4.1 to D4.7, D4.9 to D4.18, D6.1 to D6.7,
  D7.2 to D7.5, D7.7, D5.4 to D5.6, D5.9, D5.10, D5.12, D5.14) and D1.16 (upstream documentation
  not available). They are not counted as passed.

## Tools missing

- `cargo public-api`: not installed. The API list was not compared; SKIPPED.
- `cargo llvm-cov --summary-only`: installed but not run in this row. SKIPPED (coverage is not correctness evidence).
- Network and upstream documentation (D1.16): not available. The upstream code was used only as
  already present for route X (version 1.3.1).
- Node, Go and pytest harnesses were not run in this row.

## Gate

`bash tools/gate.sh` exited with the last line `GATE GREEN` (run without the run-local TMPDIR and
cache variables, because the sandbox refused them).

SVERIF: C 2026-12-06 5691ea3
