# Methods of src/uncertain.rs

Symbols: v the nominal value, s the standard deviation of a `Measured` number. These four functions are plain
accessors and constructors; the propagation formula is in the module text of `src/uncertain.rs` and belongs to
the `_u` and `_propagate` functions, which are same-as entries of their plain functions.

## Measured::new

Definition: makes a `Measured` number from v and s. It returns `UncertainError::BadStdDev` when s is NaN, infinite or
negative (`s.is_nan() || !s.is_finite() || s < 0`), else the pair (v, s). v is not checked here: the function that
gets the number checks its range.

## Measured::exact

Definition: makes the `Measured` number (v, 0): a number without uncertainty. There is no check.

## Measured::value

Definition: returns v, the nominal value, unchanged.

## Measured::std_dev

Definition: returns s, the standard deviation, unchanged.
