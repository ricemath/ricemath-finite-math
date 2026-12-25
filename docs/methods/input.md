# Methods of src/input.rs

## When::factor

Converts the timing of a payment to a number of the chosen float type.
Definition: 0 for `When::End` (payment at the end of the period) and 1 for `When::Begin` (at the start), as
the `when` argument of numpy-financial; the annuity formulas multiply the rate by this number.
