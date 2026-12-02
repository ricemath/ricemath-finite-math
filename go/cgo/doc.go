// Package finitemathcgo calls the float64 Rust implementation through the C ABI.
// It requires cgo, a C compiler, and the release static library built from capi/.
// The pure Go finitemath package is the default and also supports float32.
package finitemathcgo
