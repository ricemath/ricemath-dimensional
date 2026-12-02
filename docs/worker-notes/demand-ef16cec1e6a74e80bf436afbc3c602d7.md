Continue the retained Go heat and mass implementation.
Check the reported formatting failure and preserve existing acceptance tests.
Run focused Go race tests, then the full project gate.
Confirmed both Go formatters reject the one-line bitsEqual helper; applied gofumpt to heat_test.go.
Both gofumpt and goimports now report no changes; diff whitespace checks pass. Focused race tests and the full gate are running.
Focused Go race tests passed, including float32/float64 primary and generated fixture replays. The full gate is still running.
The gate passed default Rust tests and documentation tests; no_std checks are in progress. No further source change is needed so far.
