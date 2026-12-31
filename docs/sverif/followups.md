# Independent verification repair ledger

The statements in `dod.md` are unchanged. This ledger records repairs and the
limits of the evidence available in this offline checkout. It assigns no grade.
The historical verification report is retained with an explicit repair addendum.

## F1: repaired on the base

The Go cgo surface includes the extension functions. Evidence:
`tests/sverif.rs::cgo_binding_exports_every_function` passes with no ignore.
The Go runtime and fixture harness remains a factory gate check; declaration
coverage alone does not prove runtime parity.

## F2: repaired on the base

`capi/tests/replay.rs::replay_extensions_match_core_and_fixture_errors` covers the
extension fixture rows in both float types. `python/tests/test_replay.py` contains
the Python replay harness. These are existing repairs, not new numerical changes.
The C replay and Python runtime checks remain factory checks for this task.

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
59 tests, with zero ignored (before adding the ledger witness).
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
- Node, Go and Python runtime harnesses were not run by the historical independent
  check. This task changes their guides only. Their existing fixture and example
  gate steps must run in the factory; the passing Rust declaration witnesses do
  not certify these unexecuted runtime checks.
- `tools/gate.sh`: the owner prohibits a whole-gate run in this worker session.
  The factory must verify exit 0 and final line GATE GREEN on the repaired head.
  Earlier gate records in report.md apply only to their historical commits.

`tests/sverif.rs::followups_record_repairs_and_unavailable_evidence` requires a
repair record for F1 through F4, the concrete F5 limit, and dispositions for each
unavailable tool and runtime harness. It also rejects obsolete D6 gap lines and
requires the repaired statement rows in report.md.
