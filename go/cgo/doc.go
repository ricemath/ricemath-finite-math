// Package finitemathcgo calls the float64 Rust implementation through the C ABI.
// It requires cgo, a C compiler, and the release static library built from capi/.
// The pure Go finitemath package is the default and also supports float32.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in the go/ folder. It does not work from the module cache.
package finitemathcgo
