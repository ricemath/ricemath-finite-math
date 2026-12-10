# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from spec/ of this repository. A change starts there.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` in the repository root for everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs gofumpt, goimports, `go vet`, staticcheck and golangci-lint. The settings of golangci-lint are in .golangci.yml.

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-finite-math/issues.
