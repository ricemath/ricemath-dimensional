# SVERIF report: Dimensional release 0.1

Base commit 5691ea3, first check 2026-12-06; recheck 1 on base b499bf7, 2026-12-06. Statements come from docs/sverif/dod.md.
Fresh points: tests/sverif/generated/fresh_points.tsv, made by tools/sverif/fresh_points.py
(mpmath 1.4.1 at 60 digits, upstream 1.3.1 as route X). Tests: tests/sverif.rs.

Grade: **B** (recheck 3, base 07fdc60). Findings F1, F2 and F3 are closed. F4 stays open at grade B. F5 stays open at grade B for D1.16 only; D1.17 is closed in recheck 3.

## Statements

Evidence key: T = `cargo test --offline --test sverif` (recheck 3: 58 passed, 0 ignored); S = stub search;
L = `python3 -I tools/lint/check_fn_docs.py`; M = `python3 -I tools/check_fixtures.py`.
SKIPPED statements are grouped in findings F4 and F5. Nothing is marked yes without evidence.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | T: `d1_1_d1_2_public_types_and_constants` (fresh inputs made by a generator in the test) |
| D1.2 | yes | T: `d1_1_d1_2_public_types_and_constants` (fresh inputs made by a generator in the test) |
| D1.3 | yes | tests/sverif.rs `call` compiles `rank` and `product_dimension` and the fixture tests run them |
| D1.4 | yes | T: fresh_points_f64 and fresh_points_f32 call every flow function in both types |
| D1.5 | yes | T: same, forces functions |
| D1.6 | yes | T: same, mass functions |
| D1.7 | yes | T: same, heat functions |
| D1.8 | yes | T: same, convection functions |
| D1.9 | yes | T: same, forces2 functions |
| D1.10 | yes | T: same, forces3 functions |
| D1.11 | yes | T: same, heat2 and mass2 functions |
| D1.12 | yes | T: `d1_12_to_d1_14_signatures` (fresh inputs made by a generator in the test) |
| D1.13 | yes | T: `d1_12_to_d1_14_signatures` (fresh inputs made by a generator in the test) |
| D1.14 | yes | T: `d1_12_to_d1_14_signatures` (fresh inputs made by a generator in the test) |
| D1.15 | yes | S: `grep -rnE 'todo!\|unimplemented!\|panic!' src/` gives no match; every float function runs in T |
| D1.16 | SKIPPED | Upstream documentation inventory not available (no network), as dod.md states |
| D1.17 | yes | T: `d1_17_later_numbers_are_covered_and_cuts_have_no_public_function` (recheck 3): the eight named Later numbers (Archimedes to Stefan) are functions of current specs; no `pub fn` of src/ names a scope cut (convert, unit, property, correlation, nice); `MAX_VARIABLES` is 16; PLAN.md states integer `Dimension` exponents |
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
| D3.1 | yes | T: `d3_1_nonfinite_arguments_f64 and _f32` (fresh inputs made by a generator in the test) |
| D3.2 | yes | T: `d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f64 and _f32` (fresh inputs made by a generator in the test) |
| D3.3 | yes | T: `error_names_follow_signature_order` |
| D3.4 | yes | T: `d3_4_eckert_rejects_zero_dt_of_either_sign` (fresh inputs made by a generator in the test) |
| D3.5 | yes | T: `d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f64 and _f32` (fresh inputs made by a generator in the test) |
| D3.6 | yes | T: `d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f64 and _f32` (fresh inputs made by a generator in the test) |
| D3.7 | yes | T: `d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f64 and _f32` (fresh inputs made by a generator in the test) |
| D3.8 | yes | T: `overflow_gives_no_value_and_zero_speed_gives_zero` |
| D3.9 | yes | T: `d3_9_f32_conversion_of_arguments_and_results` (fresh inputs made by a generator in the test) |
| D3.10 | yes | T: `d3_10_variable_count_and_exponent_boundaries` (fresh inputs made by a generator in the test) |
| D3.11 | yes | T: `d3_11_rank_zero_to_seven` (fresh inputs made by a generator in the test) |
| D3.12 | yes | T: `d3_12_output_capacity` (fresh inputs made by a generator in the test) |
| D3.13 | yes | T: `d3_13_pi_groups_repeating_set_checks` (fresh inputs made by a generator in the test) |
| D3.14 | yes | T: `d3_14_preference_and_repeating_set` (fresh inputs made by a generator in the test) |
| D3.15 | yes | T: `d3_15_pi_groups_with_half_exponents` (fresh inputs made by a generator in the test) |
| D3.16 | yes | T: `d3_16_dimension_overflow_and_cancellation` (fresh inputs made by a generator in the test) |
| D3.17 | yes | T: `d3_17_rational_checked_arithmetic` (fresh inputs made by a generator in the test) |
| D3.18 | yes | T: `d3_18_format_buffer_lengths` (fresh inputs made by a generator in the test) |
| D3.19 | yes | T: `d3_19_parse_grammar` (fresh inputs made by a generator in the test) |
| D3.20 | yes | T: `d3_20_catalog_and_find` (fresh inputs made by a generator in the test) |
| D3.21 | yes | T: `d3_21_similarity_argument_checks` (fresh inputs made by a generator in the test) |
| D3.22 | yes | T: both variants reached (`error_names_follow_signature_order`, `overflow_gives_no_value_and_zero_speed_gives_zero`) |
| D4.1 | yes | T: `d4_1_rank_bounds_permutation_and_pivots` (fresh inputs made by a generator in the test) |
| D4.2 | yes | T: `d4_2_nullspace_vectors` (fresh inputs made by a generator in the test) |
| D4.3 | yes | T: `d4_3_pi_groups_are_dimensionless` (fresh inputs made by a generator in the test) |
| D4.4 | yes | T: `d4_4_preference_results_are_repeating_sets` (fresh inputs made by a generator in the test) |
| D4.5 | yes | T: `d4_5_notation_round_trip` (fresh inputs made by a generator in the test) |
| D4.6 | yes | T: `d4_6_catalog_properties` (fresh inputs made by a generator in the test) |
| D4.7 | yes | T: `d4_7_monotonicity_on_fixed_sign_domain` (fresh inputs made by a generator in the test) |
| D4.8 | yes | T: `scale_properties` checks the scaling identities it names; the reynolds identity is covered by fresh points of both functions |
| D4.9 | yes | T: `d4_9_d4_10_d4_11_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.10 | yes | T: `d4_9_d4_10_d4_11_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.11 | yes | T: `d4_9_d4_10_d4_11_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.12 | yes | T: `d4_12_to_d4_16_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.13 | yes | T: `d4_12_to_d4_16_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.14 | yes | T: `d4_12_to_d4_16_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.15 | yes | T: `d4_12_to_d4_16_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.16 | yes | T: `d4_12_to_d4_16_scaling_and_identities` (fresh inputs made by a generator in the test) |
| D4.17 | yes | T: `d4_17_similarity_conservation` (fresh inputs made by a generator in the test) |
| D4.18 | yes | T: `d4_18_numerators_to_zero_approach_zero` (fresh inputs made by a generator in the test) |
| D5.1 | yes | capi/tests/replay.rs replays the three fixture files in f64 and f32; capi/tests/smoke.c links C calls |
| D5.2 | yes | Same files; exact.tsv replayed |
| D5.3 | yes | capi/tests/replay.rs uses independent C error positions; smoke.c checks codes |
| D5.4 | yes | T: `d5_4_wasm_exports_every_abi_function` (export list and BAD_CALL in wasm/src/lib.rs) |
| D5.5 | yes | T: `d5_5_wasm_js_surface_declares_members` (declared members; the wasm example step is in the gate) |
| D5.6 | yes | T: `d5_6_wasm_error_keeps_status_code_input_reason` (status, code, input, reason, BAD_CALL) |
| D5.7 | yes | go/*_test.go name the F and S functions (forces, heat, pi); not run here, read only |
| D5.8 | yes | Read of go/pi_test.go and exact tests; not run here |
| D5.9 | yes | T: `d5_9_go_exact_methods_are_declared` (methods declared; Go tests run in the gate) |
| D5.10 | yes | T: `d5_10_go_errors_keep_variants_apart` (InvalidInputError and NoValueError distinct; Go TestErrors) |
| D5.11 | yes | T: `cgo_binding_exports_every_function` no longer ignored and passes (recheck 1); gate Go step green |
| D5.12 | yes | T: `d5_12_go_cgo_maps_c_errors_to_core_errors` (aliases and both error mappings) |
| D5.13 | yes | python/tests/test_replay.py names the extension functions; the pytest step of the gate passed in recheck 1 |
| D5.14 | yes | T: `d5_14_python_error_types_are_distinct` (five error types, field and reason kept) |
| D5.15 | yes | capi/tests/replay.rs `replay_extensions_match_core_and_fixture_errors` runs in the gate; F1 and F2 closed |
| D6.1 | yes | T: `d6_1_every_public_function_has_the_doc_sections` (`# Usage`, `# Examples`, `# See also` on every `pub fn` of src/) and `d6_1_float_functions_document_errors`; citation honesty not machine-checked |
| D6.2 | yes | T: `d6_2_float_functions_document_the_f32_rule` passes with no D6.2 gaps line: every float `pub fn` rustdoc mentions `f32` (fix row R3-1 closed F3) |
| D6.3 | PARTIAL | T: `d6_3_public_items_have_compiled_examples`: every `pub fn` of src/ has a fenced example under `# Examples` (compiled by `cargo test --doc`); the types and constants on the D6.3 gaps line have no example. Binding examples not compiled here |
| D6.4 | yes | T: `d6_4_integer_dimension_and_half_integer_pi_exponents` (integer base exponents in the pi guide and the `Dimension` rustdoc, half-integer domain in the `pi_value` rustdoc, no guide claims rational base dimensions) |
| D6.5 | PARTIAL | T: `d6_5_scope_docs_name_every_spec_and_binding`: every binding folder is named in README.md or PLAN.md; the specs on the D6.5 gaps line have functions that neither file names (a doc discrepancy, not proof that the functions are outside scope) |
| D6.6 | yes | T: `d6_6_examples_and_catalog_hold_no_conversion_factor_or_property_table` (word scan of examples/ and src/catalog.rs; no decimal number in the catalog code) |
| D6.7 | PARTIAL | T: `d6_7_error_order_and_f32_overflow_documented`: README.md, docs/go.md, docs/perl.md and docs/excel.md state the signature order; src/error.rs documents result overflow as NoValue; the D6.7 gaps line lists the rest |
| D7.1 | yes | M: `check_fixtures: 6 files match tests/fixtures/MANIFEST`; fresh points come from mpmath and upstream, never from the crate |
| D7.2 | yes | T: `d7_2_every_spec_route_has_counted_rows`: for each of the 55 spec functions it counts the rows of tests/fixtures, tests/data and the fresh points by type; each has route O rows (f64 and f32 for float specs), route X rows or the named unavailable-X case (notation, catalog: 0 x rows), and each route names a test file with tests |
| D7.3 | yes | T: `d7_3_d7_4_perturbed_results_are_rejected` (a result one unit past the bound, a 0.1 percent error and a sign flip are rejected) |
| D7.4 | yes | T: same test (wrong result and wrong argument name probes); limited to the probes in that test |
| D7.5 | yes | T: `d7_5_ignored_tests_have_a_concrete_reason` scans src, tests, capi, wasm, examples: 0 ignored, and any future `#[ignore]` needs a reason of 10 characters or more. Go, Python and Node paths not scanned |
| D7.6 | yes | T: `fresh_points_are_not_fixtures`; the first line of the tsv names the script, date, mpmath 1.4.1 and upstream 1.3.1 |
| D7.7 | yes | `#![forbid(unsafe_code)]` in src/lib.rs:51; `cargo build --offline --release --no-default-features` finishes; gate exit 0, last line GATE GREEN (no_std allocation and libm-only dependency not inspected line by line) |

D6.3 gaps: these public types and constants have no example in their rustdoc: `Factor`, `Number`, `BASE_COUNT`, `BASE_SYMBOLS`, `Dimension`, `DIMENSIONLESS`, `MASS`, `LENGTH`, `TIME`, `CURRENT`, `TEMPERATURE`, `AMOUNT`, `LUMINOUS_INTENSITY`, `AREA`, `VOLUME`, `FREQUENCY`, `SPEED`, `ACCELERATION`, `FORCE`, `PRESSURE`, `ENERGY`, `POWER`, `DENSITY`, `DYNAMIC_VISCOSITY`, `DIFFUSIVITY`, `SURFACE_TENSION`, `SPECIFIC_HEAT`, `THERMAL_CONDUCTIVITY`, `HEAT_TRANSFER_COEFFICIENT`, `EXPANSION_COEFFICIENT`, `Error`, `Sealed`, `Float`, `VERSION`, `MAX_VARIABLES`, `MAX_EXPONENT`, `Echelon`, `Rational`, `ZERO`, `ONE`. Source files are outside this row; a later row adds the examples.

D6.5 gaps: README.md and PLAN.md do not name all functions of these specs: `forces2`, `forces3`, `heat2`, `mass2`, `repeating`, `similarity`. A later document row adds them.

D6.7 gaps: these binding docs do not state the first-invalid-argument signature order: `docs/c-api.md`, `docs/wasm.md`, `docs/python.md`, `docs/matlab.md`, `docs/excel-xll.md`; no doc states that an `f32 argument overflow` gives InvalidInput. A later document row adds them.

Docs check (D6.1 partial): L reports that all public functions have the required rustdoc sections.

## Findings

- **F1 (closed, D5.11, D5.15)**: the fix row added the 22 functions to go/cgo/dimensionalcgo.go.
  Evidence: the test `cgo_binding_exports_every_function` has no ignore line and passes in
  `cargo test --offline --test sverif` (39 passed, 0 ignored).
- **F2 (closed, D5.15)**: capi/tests/replay.rs now replays tests/data (extension rows, f64 and f32);
  python/tests/test_replay.py runs in the pytest step of the gate. Both pass in the gate.
- **F3 (closed, D6.2)**: fix row R3-1 added the f32 sentence to the rustdoc of the 18 listed functions
  (src/forces.rs, src/heat.rs, src/mass.rs) and removed the D6.2 gaps line; the D6.2 test now passes without it.
- **F4 (grade B, D6.3, D6.5, D6.7)**: fix row R3-2 added named witness tests for D6.3 to D6.7 and D7.2 (see the statement rows). D6.4, D6.6 and D7.2 are yes. D6.3, D6.5 and D6.7 are PARTIAL: their tests pass only because the gaps lines list the missing examples and doc sentences, and a listed item that gets fixed makes the test fail until it is removed from the list. The fixes change src/ or docs outside this row, so they are follow-up rows.
- **F5 (grade B, D1.16; D1.17 closed)**: D1.16 needs the upstream documentation inventory (no network); recheck 3 tried again and it is still not available, so D1.16 stays SKIPPED. D1.17 is closed in recheck 3: the test `d1_17_later_numbers_are_covered_and_cuts_have_no_public_function` passes (58 passed, 0 ignored). Note: PLAN.md still lists the eight named numbers under Later although current specs cover them; that is a document discrepancy for a later row.
- **F4 recheck 3**: the D6.3, D6.5 and D6.7 tests pass (58 passed, 0 ignored) and each still finds its gaps line needed: the test fails for a listed item that is fixed, so the lists are current. The fixes change src/, README.md, PLAN.md or docs/, outside this row. F4 stays open at grade B.
- Closed in recheck 2 with evidence (51 passed, 0 ignored): D5.4 to D5.6, D5.9, D5.10, D5.12, D5.14 (fix row R2-1 witnesses), D7.3 to D7.5 (fix row R2-2).

## Tools missing

- `cargo public-api`: not installed. The API list was not compared; SKIPPED.
- `cargo llvm-cov --summary-only`: installed but not run in this row. SKIPPED (coverage is not correctness evidence).
- Network and upstream documentation (D1.16): not available. The upstream code was used only as
  already present for route X (version 1.3.1).
- Node, Go and pytest harnesses were not run in this row.

## Gate

`bash tools/gate.sh` exited 0 with the last line `GATE GREEN` (recheck 1, base b499bf7); recheck 2 ran `cargo test --offline --test sverif` and `--doc` only. Recheck 3 (base 07fdc60): `bash tools/gate.sh` exited 0 with the last line `GATE GREEN` (XLL: 55 registrations, 0 failures).

SVERIF: B 2026-12-06 12cd1c1
SVERIF: B 2026-12-07 07fdc60
