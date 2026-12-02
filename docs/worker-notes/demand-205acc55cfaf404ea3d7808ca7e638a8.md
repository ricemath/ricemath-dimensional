Plan: read the repository rules and Go API, then add the checked examples and user guide.
Scope: docs/go.md, go/example_test.go, go/docs_test.go, and the requested README paragraph.
Validation: demonstrate missing-document failure, run focused Go tests, mutate an output line to verify diagnostics, then run tools/gate.sh.
Read rules, Go API, fixture rows, and gate commands. CodeGraph index is empty; direct reads used.
Added document tests first; running them before creating the guide to demonstrate failure.
Document tests failed as expected: docs/go.md does not exist. Added five fixture-based executable examples.
Guide and exact README paragraph added. Five examples and two document tests are running with the race detector.
Initial race build is still compiling; full gate has passed fixture/spec checks, Rust formatting and Clippy, and language lints.
Corrected the guide table names against tests/data and expanded the example import block.
Focused compilation found goimports removed the unaliased module import from the root context; fixed it with an explicit dimensional alias.
Fixed Go output comment grouping so both marked examples execute. Linter requested an explicit loop body in the document fence reader; corrected it.
- 2026-12-02T21:20:40Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-205acc55cfaf404ea3d7808ca7e638a8.md, go/docs_test.go, go/example_test.go.
- 2026-12-02T21:21:40Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-205acc55cfaf404ea3d7808ca7e638a8.md, go/docs_test.go, go/example_test.go.
- 2026-12-02T21:22:40Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-205acc55cfaf404ea3d7808ca7e638a8.md, go/docs_test.go, go/example_test.go.
- 2026-12-02T21:23:40Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-205acc55cfaf404ea3d7808ca7e638a8.md, go/docs_test.go, go/example_test.go.
- 2026-12-02T21:24:40Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-205acc55cfaf404ea3d7808ca7e638a8.md, go/docs_test.go, go/example_test.go.
All five examples and two document tests pass with -race. Gate passed Rust and C checks, then hit a read-only staticcheck cache.
Rerun uses temporary XDG and golangci caches without changing repository configuration.
Output mutation test completed: a changed catalog output line must fail with its exact line number; original guide is restored.
Gate rerun passes Go formatting, vet, staticcheck, golangci-lint (zero issues), and all race tests; cross builds are running.
Cross-target Go builds still running; all host checks passed. No remaining source changes planned.
Finished: tools/gate.sh exited 0 and ended GATE GREEN, including all five cross builds. Focused examples/document tests and exact-line output mutation check passed; 240 Go lines added.
