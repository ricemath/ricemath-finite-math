package finitemath

import "errors"

// Sentinel errors of the uncertainty calls.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError says that a standard deviation is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// Is reports whether target is the sentinel of BadStdDevError.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError says that the correlation matrix is not usable.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is the sentinel of BadCorrelationError.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError says that an output has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is the sentinel of UnavailableError.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }
