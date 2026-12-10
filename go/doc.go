// Package finitemath calculates finite mathematics: time value of money, interest, annuities,
// loan schedules, depreciation, matrices, linear systems and Markov chains.
//
// It is a port of the public API of the Rust crate ricemath-finite-math to Go.
// It is pure Go and uses the standard library only. It has no cgo.
// It works on floats and has no money type. It does no rounding to a currency unit.
//
// # Types
//
// Every function is generic over [Float], which is float32 or float64.
// [When] says if a payment is made at the end or at the start of its period.
// [NewSchedule] returns a [*Schedule] that gives one [Period] for each payment.
//
// # Errors
//
// A function returns a last error result. Each kind of error has a sentinel:
// [ErrInvalidInput], [ErrLengthMismatch], [ErrSingular], [ErrNoValue] and [ErrNoSolution].
// Use [errors.Is] to test the kind. Use [errors.As] with [*InvalidInputError],
// [*LengthMismatchError], [*NoValueError] or [*NoSolutionError] to read the details.
//
// # Examples
//
// The examples of this package show the main functions. See [Fv] and [Pmt].
package finitemath
