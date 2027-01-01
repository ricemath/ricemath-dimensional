# Independent verification repair ledger

The statements in `dod.md` are unchanged. Recheck 4 (base 4c1dbad, 2026-12-31) re-ran the
tests named below; report.md holds the grade (B, from F5 only). Open: F5 (D1.16),
which needs the owner to supply the pinned upstream documentation inventory and its
provenance. Follow-up row needed: one row, "supply upstream documentation inventory for D1.16".
No other finding is open. The whole gate is not run here; the factory runs it on the head.

## F1: repaired on the base

The Go cgo surface includes the extension functions. Evidence:
`tests/sverif.rs::cgo_binding_exports_every_function` passes with no ignore.
The pure-Go and cgo runtime and fixture harnesses also pass:
`cd go && GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
CGO_ENABLED=1 GOMAXPROCS=2 go test -p 2 -tags ricemath_capi -count=1 ./...`.
Both tested packages pass; the internal fixture helper has no tests of its own.

## F2: repaired on the base

`capi/tests/replay.rs::replay_extensions_match_core_and_fixture_errors` covers the
extension fixture rows in both float types. `python/tests/test_replay.py` contains
the Python replay harness. These are existing repairs, not new numerical changes.
The C replay passes all three tests with
`cargo test --offline --locked -j 2 -p ricemath-dimensional-capi --test replay`.
The Python replay and part1/part2 tests pass through the ctypes library; the
explicit ctypes-backend check also passes.

## F3: repaired on the base

`tests/sverif.rs::d6_2_float_functions_document_the_f32_rule` passes without a
D6.2 gap line. Every checked float function documents the f32 rule.

## F4: repaired

- D6.3: every type and constant found by the existing source inventory now has
  a fenced example under `# Examples`. This includes dimension constants, the
  catalog types, error and float types, matrix bounds, the crate version and
  private sealing markers encountered by that inventory. The deprecated Rational
  alias retains its compile-fail example; its heading now identifies it as an
  example. Current exact inputs use the shared Fraction type.
  `d6_3_public_items_have_compiled_examples` no longer accepts a report exemption.
  The rustdoc reader now handles multiline attributes and has the regression
  test `rustdoc_across_multiline_attributes_stays_attached`.
- D6.5: the scope-name repair was already present on the task base.
  `d6_5_scope_docs_name_every_spec_and_binding` passes with no gap exemptions.
  `d1_17_later_numbers_are_covered_and_cuts_have_no_public_function` confirms the
  existing scope classification. README.md and PLAN.md needed no change here.
- D6.7: C, WebAssembly, Python, MATLAB/Octave and XLL guides now state that numeric
  domain validation reports the first invalid argument in signature order, even
  with a zero numerator. Existing Go, Perl and Office.js guides already state
  that order. C pointer validation still precedes core checks. The XLL guide
  explains that cells expose mapped Excel errors, not argument details.
  `src/error.rs` documents f32 argument overflow as InvalidInput and result
  overflow as NoValue. `d6_7_error_order_and_f32_overflow_documented` now requires
  these rules directly, without a report exemption.

Before these documentation edits, the strengthened D6 witnesses returned
6 passed and 2 failed: Error lacked an example and the C guide lacked signature
order. After repair, `CARGO_BUILD_JOBS=2 mw-test --full tests/sverif.rs` passed
60 tests, with zero ignored (including the ledger witness).
`cargo test --offline --locked -j 2 --doc -p ricemath-dimensional` passed
192 runnable examples and one compile-fail example. Reverting the documentation
repairs makes the strengthened witnesses fail. No runtime formula, fixture,
generator, tolerance or lint exception changed. No ignored test remains to enable.

## F5: cannot close offline (D1.16)

The pinned fluids.core documentation inventory is absent from the supplied
sources. The only entry under docs/sources is ci-template, not the required
upstream inventory. This run has no network authorization. Reading the installed
package source would violate provenance rules and cannot substitute for the
missing documentation. Existing route X fixture values do not enumerate every
documented upstream function. D1.16 therefore remains SKIPPED, with no claim of
complete upstream scope coverage. Closing it requires the owner to supply the
pinned documentation and its provenance. D1.17 is already repaired and its named
Rust witness passes. No upstream function or exclusion is invented here.

## Other skipped or unavailable checks

- `cargo public-api`: the executable is unavailable in this environment. The API
  comparison cannot be closed here. SVERIF signature and declaration tests run,
  but are not described as a substitute for a complete exported-API diff.
- `cargo llvm-cov --summary-only`: version 0.9.1 is installed. Coverage belongs
  to factory merge checks and is explicitly excluded from this worker run.
  Coverage is not claimed, and cannot establish numerical correctness alone.
- Node: `node wasm/js/example.mjs` with the release WebAssembly module exits 0.
  Its output matches the expected block in docs/wasm.md exactly, including the
  f32 call, extension call, exact notation and invalid-input detail. This closes
  the skipped example run, not the complete binding-fixture coverage claim;
  the remaining package, fixture and uncertainty checks belong to the factory.
- Go: the pure-Go and cgo tests now pass using the command recorded under F1.
  The race detector, benchmarks and package-distribution checks remain factory
  checks; no claim about those unexecuted checks is made here.
- Python: after building the C library and generating replay lines with
  `cargo run --offline --locked -j 2 --quiet -p ricemath-dimensional-wasm
  --example fixture_results`, the existing `python/tests/test_replay.py`,
  `test_part1.py` and `test_part2.py` pass through ctypes: 85 passed, zero skipped, with
  `RICEMATH_DIMENSIONAL_BACKEND=ctypes` explicitly selected. The first run passed
  84 and skipped only the backend assertion because that variable was unset;
  the explicit selection exercises that assertion too. This is a binding harness,
  not a new Python test added by this task.
- `tools/gate.sh`: the owner prohibits a whole-gate run in this worker session.
  The factory must verify exit 0 and final line GATE GREEN on the repaired head.
  Earlier gate records in report.md apply only to their historical commits.

`tests/sverif.rs::followups_record_repairs_and_unavailable_evidence` requires a
repair record for F1 through F4, the concrete F5 limit, and dispositions for each
unavailable tool and runtime harness. It also rejects obsolete D6 gap lines and
requires the repaired statement rows in report.md.

Additional focused checks passed: clippy with warnings as errors; rustdoc with
warnings as errors; no_std host unit tests (64) and SVERIF tests (60); fixture
MANIFEST verification; generated part joins; bibliography, page and function-doc
checks; formatting and diff whitespace checks. All seven changed core source
files contain only rustdoc edits; their executable code matches the task base.
