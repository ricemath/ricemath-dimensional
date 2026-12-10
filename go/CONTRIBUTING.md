# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from the files in spec/ of this repository. A change starts there. Then change the Go code.

## Test

- Run `go test ./...` in this folder.
- Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

The gate runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in .golangci.yml. The Go code uses the standard library only.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository root. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-dimensional/issues.
