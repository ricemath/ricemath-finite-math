//go:build cgo

package finitemathcgo

import (
 "errors"
 "testing"
 fm "github.com/ricemath/ricemath-finite-math-rust/go"
)

// Given an invalid rate, when Fv calls C, then the Go error retains its field.
func TestInvalidRate(t *testing.T) {
 _, err := Fv(-2, 12, -100, 0, fm.WhenEnd)
 var invalid *fm.InvalidInputError
 if !errors.As(err, &invalid) || invalid.Name != "rate" || invalid.Reason == "" { t.Fatalf("error: %v", err) }
}
