package finitemath

import (
	"errors"
	"fmt"
)

// Sentinel errors, one for each variant of the Rust Error type.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrLengthMismatch = errors.New("length mismatch")
	ErrSingular       = errors.New("the matrix is singular")
	ErrNoValue        = errors.New("no value")
	ErrNoSolution     = errors.New("no solution")
)

// InvalidInputError says that an input is NaN, infinite or outside its domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string        { return "invalid input " + e.Name + ": " + e.Reason }
// Is reports whether target is the sentinel of InvalidInputError.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthMismatchError says that a slice does not have the length the dimensions need.
type LengthMismatchError struct {
	Name            string
	Expected, Found int
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("slice %s has length %d, the dimensions need %d", e.Name, e.Found, e.Expected)
}
// Is reports whether target is the sentinel of LengthMismatchError.
func (e *LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }

// NoValueError says that the inputs are valid but the formula has no finite value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string        { return "no value: " + e.Reason }
// Is reports whether target is the sentinel of NoValueError.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoSolutionError says that the equation has no root the function can return.
type NoSolutionError struct{ Reason string }

func (e *NoSolutionError) Error() string        { return "no solution: " + e.Reason }
// Is reports whether target is the sentinel of NoSolutionError.
func (e *NoSolutionError) Is(target error) bool { return target == ErrNoSolution }
