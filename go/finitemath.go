// Package finitemath ports the public API of the Rust crate ricemath-finite-math to Go,
// with the standard library only. It works on floats (float32 and float64); it has no
// money type and does no rounding to a currency unit.
package finitemath

import "math"

// Version is the version of the port; it equals the version of the Rust crate.
const Version = "0.1.0"

// Float is the set of float types of the library.
type Float interface{ ~float32 | ~float64 }

// When says when a payment is made in its period.
type When int

// The values are those of RM_FINITE_WHEN_*.
const (
	WhenEnd   When = 0
	WhenBegin When = 1
)

// String returns "end" or "begin".
func (w When) String() string {
	if w == WhenBegin {
		return "begin"
	}
	return "end"
}

func epsilon[T Float]() T {
	tiny := 1.0 / float64(uint64(1)<<30)
	one := T(1)
	if one+T(tiny) == one {
		return T(1.0 / float64(uint64(1)<<23)) // float32
	}
	return T(1.0 / float64(uint64(1)<<52))
}

func isFinite[T Float](v T) bool {
	f := float64(v)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

func lnT[T Float](v T) T    { return T(math.Log(float64(v))) }
func ln1pT[T Float](v T) T  { return T(math.Log1p(float64(v))) }
func expT[T Float](v T) T   { return T(math.Exp(float64(v))) }
func expm1T[T Float](v T) T { return T(math.Expm1(float64(v))) }

func invalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

func checkRate[T Float](name string, v T) error {
	if isFinite(v) && v > -1 {
		return nil
	}
	return invalid(name, "must be finite and greater than -1")
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return invalid(name, "must be finite and at least 0")
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return invalid(name, "must be finite and greater than 0")
}

func checkCount(name string, v, lo, hi uint32) error {
	if v >= lo && v <= hi {
		return nil
	}
	return invalid(name, "is outside its range")
}

func checkDim(name string, n int) error {
	if n >= 1 {
		return nil
	}
	return invalid(name, "must be at least 1")
}

func checkLen[T any](name string, s []T, expected int) error {
	if len(s) == expected {
		return nil
	}
	return &LengthMismatchError{Name: name, Expected: expected, Found: len(s)}
}

func checkValues[T Float](name string, s []T, least int) error {
	if len(s) < least {
		return invalid(name, "has too few values")
	}
	for _, v := range s {
		if !isFinite(v) {
			return invalid(name, "must hold only finite values")
		}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return v, &NoValueError{Reason: "the formula gives no finite value for these inputs"}
}
