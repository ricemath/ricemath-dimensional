Plan: read the repository rules and Go API, then add the checked examples and user guide.
Scope: docs/go.md, go/example_test.go, go/docs_test.go, and the requested README paragraph.
Validation: demonstrate missing-document failure, run focused Go tests, mutate an output line to verify diagnostics, then run tools/gate.sh.
Read rules, Go API, fixture rows, and gate commands. CodeGraph index is empty; direct reads used.
Added document tests first; running them before creating the guide to demonstrate failure.
Document tests failed as expected: docs/go.md does not exist. Added five fixture-based executable examples.
Guide and exact README paragraph added. Five examples and two document tests are running with the race detector.
