# Methods: loan comparison with measured inputs

## loan_compare_u

Calculates standard deviations for the six real output fields of `loan_compare`.
The principals, rates in percent per year and fees of both loans are independent measured inputs;
payment counts and frequencies are exact. The plain classification is retained at the nominal inputs.

Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2.

Steps: call `loan_compare` in the caller type for the nominal values. Build its loan terms from
six real inputs in a closure and use `numeric_slope::std_devs` for the standard deviations.
The slopes are evaluated in f64 and rounded once to the caller type. Plain errors are preserved;
a missing single finite slope makes propagation unavailable. The classifier is excluded from the slopes.

Derivation: a first-order Taylor expansion gives f_j(x + e) = f_j(x) + sum_i df_j/dx_i e_i.
For independent zero-mean input errors, the variance of the sum is the sum of the squared
coefficients times the input variances. Apply this separately to payments, total costs and
the two differences. Output covariances are not returned, so these output fields must not
be reused as independent measured inputs. The standard deviation of a difference is computed
from the difference itself, before any correlations between output fields could be discarded.
