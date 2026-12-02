Implement the optional Go cgo package over the existing C ABI within the assigned paths.
Read the repository plan and API contracts, then write fixture agreement and concurrency tests first.
Use compact wrappers with per-call error records; preserve pure Go behavior and no-cgo builds.
Run focused tests, benchmarks, and the declared gate; record results and limitations here.
Read the C header, ownership/error contract, pure Go API and fixture replay; wrote float fixture and concurrency tests before wrappers. Implementing the actual header coverage (24 float functions in two precisions plus exact adapters).
- 2026-12-02T21:56:59Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-08b5a15f2d9f4a5fa2b4cc5c87060bba.md, go/cgo/dimensionalcgo_test.go.
The test-first run failed on missing wrapper symbols as intended. Added C dispatch helpers, both float precisions, exact adapters, per-call error translation and package documentation; running focused tests now.
Built the required static library after the expected missing-library link failure. Focused fixture tests and lint are running; reviewing exact output buffer semantics and keeping the implementation under the row's source limit.
Both precision replays passed with 349 equal-bit value rows in each fixture file; concurrency passed. Shared Go Dimension/Rational aliases preserve public signatures and keep their existing methods; C-backed coverage follows the header's free functions. Split the replay error check to meet cyclomatic lint without exceptions.
Added exact adapter agreement probes, output comparisons and exact-size notation buffers. A test helper initially changed nil slices to empty slices; corrected the helper to preserve nil while independently cloning outputs. No fixture changed.
Race-mode float and concurrent tests passed. Exact probes caught Find returning a value while pure Go returns a pointer; corrected the wrapper signature. The 8 callers now alternate invalid argument fields to detect cross-call error contamination.
All focused race tests pass, including exact agreement. Recorded all four single-iteration benchmark results in docs/go.md, marked part 9 done, and documented C coverage and shared type methods. Starting the full declared gate with writable lint cache and two build CPUs.
The full gate is running. Final scope and whitespace checks cover only the three package files, docs/go.md and the launcher-required worker notes; Go source totals 792 lines, below the 800-line allowance.
The gate passed fixture, spec, formatting and lint steps and is building Rust tests. Tightened the benchmark decoder to use the first successful fixture row's output capacity as well as dimensions; refreshing benchmark numbers before the gate reaches Go.
All four benchmarks passed again using the exact fixture arguments; updated the documented run. The full gate is still compiling the repository's Rust test targets with two jobs; no gate failure reported.
