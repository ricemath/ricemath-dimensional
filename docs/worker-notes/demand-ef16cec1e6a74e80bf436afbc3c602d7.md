Continue the retained Go heat and mass implementation.
Check the reported formatting failure and preserve existing acceptance tests.
Run focused Go race tests, then the full project gate.
Confirmed both Go formatters reject the one-line bitsEqual helper; applied gofumpt to heat_test.go.
