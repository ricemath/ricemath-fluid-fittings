# Contributing

The Go code is a port. Behaviour comes from the Rust crate and spec/ of this repository.
A change starts there.

## Test

Run `go test ./...` in this folder. Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

The gate runs gofumpt, goimports, go vet, staticcheck and golangci-lint.
The golangci-lint settings are in .golangci.yml.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this.
Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-fluid-fittings/issues.
