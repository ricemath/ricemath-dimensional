Reduce the existing Go flow and forces implementation to the 400-line budget.
Preserve all public functions, fixture replays, error checks, and property coverage.
Inspect the current implementation, consolidate repetition, then run focused tests and the project gate.
Inspected the 492-line implementation; consolidating replay setup and repeated property assertions while preserving coverage.
Consolidated replay tables, shared input-error tests, and scaling assertions; no property coverage removed. Focused race tests are running.
The Go files now total 389 lines, down from 492; the first focused race run passed. Running the project gate next.
Focused race tests passed; the gate reached staticcheck but its cache was read-only. Rerunning with writable caches under /tmp.
Complete: 390 Go lines plus 8 worker-note lines (398 total); all existing coverage retained, focused race tests passed, and tools/gate.sh ended GATE GREEN with writable cache paths.
