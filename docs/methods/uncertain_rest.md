# Methods: forms with a standard deviation (bonds, loans, savings, dated sums)

## bond_duration_u

Calculates the standard deviation of each real result of `bond_duration` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## bond_price_u

Calculates the standard deviation of each real result of `bond_price` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## bond_yield_u

Calculates the standard deviation of each real result of `bond_yield` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## extra_payment_effect_u

Calculates the standard deviation of each real result of `extra_payment_effect` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## loan_summary_u

Calculates the standard deviation of each real result of `loan_summary` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## npv_dated_u

Calculates the standard deviation of `npv_dated` for a measured rate and measured amounts. The value is the plain result.
Equation: s^2 = sum_k (d_k s_k)^2 + (dV/dr s_r)^2, with d_k = (1 + r)^(-t_k) and dV/dr = -sum_k t_k a_k (1 + r)^(-t_k - 1).
Steps: call the plain function; for each amount add the term (d_k s_k) with `hypot`; add the term of the rate; the times are exact.
Derivation: the value is V = sum_k a_k (1 + r)^(-t_k). For independent inputs the first-order variance is the sum of (partial derivative times standard deviation) squared. The partial derivative of V in a_k is (1 + r)^(-t_k), and in r it is -sum_k t_k a_k (1 + r)^(-t_k - 1). Putting them in the sum gives the equation.

## npv_u

Calculates the standard deviation of `npv` for a measured rate and measured amounts. The value is the plain result.
Equation: s^2 = sum_k (d_k s_k)^2 + (dV/dr s_r)^2, with d_k = (1 + r)^(-t_k) and dV/dr = -sum_k t_k a_k (1 + r)^(-t_k - 1).
Steps: call the plain function; for each amount add the term (d_k s_k) with `hypot`; add the term of the rate; the times are exact.
Derivation: the value is V = sum_k a_k (1 + r)^(-t_k). For independent inputs the first-order variance is the sum of (partial derivative times standard deviation) squared. The partial derivative of V in a_k is (1 + r)^(-t_k), and in r it is -sum_k t_k a_k (1 + r)^(-t_k - 1). Putting them in the sum gives the equation.

## savings_goal_u

Calculates the standard deviation of each real result of `savings_goal` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## schedule_u

Calculates the standard deviation of each real result of `schedule` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## xnpv_dates_u

Calculates the standard deviation of `xnpv_dates` for a measured rate and measured amounts. The value is the plain result.
Equation: s^2 = sum_k (d_k s_k)^2 + (dV/dr s_r)^2, with d_k = (1 + r)^(-t_k) and dV/dr = -sum_k t_k a_k (1 + r)^(-t_k - 1).
Steps: call the plain function; for each amount add the term (d_k s_k) with `hypot`; add the term of the rate; the times are exact.
Derivation: the value is V = sum_k a_k (1 + r)^(-t_k). For independent inputs the first-order variance is the sum of (partial derivative times standard deviation) squared. The partial derivative of V in a_k is (1 + r)^(-t_k), and in r it is -sum_k t_k a_k (1 + r)^(-t_k - 1). Putting them in the sum gives the equation.

## xnpv_with_u

Calculates the standard deviation of `xnpv_with` for a measured rate and measured amounts. The value is the plain result.
Equation: s^2 = sum_k (d_k s_k)^2 + (dV/dr s_r)^2, with d_k = (1 + r)^(-t_k) and dV/dr = -sum_k t_k a_k (1 + r)^(-t_k - 1).
Steps: call the plain function; for each amount add the term (d_k s_k) with `hypot`; add the term of the rate; the times are exact.
Derivation: the value is V = sum_k a_k (1 + r)^(-t_k). For independent inputs the first-order variance is the sum of (partial derivative times standard deviation) squared. The partial derivative of V in a_k is (1 + r)^(-t_k), and in r it is -sum_k t_k a_k (1 + r)^(-t_k - 1). Putting them in the sum gives the equation.

## zero_coupon_price_u

Calculates the standard deviation of each real result of `zero_coupon_price` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

## zero_coupon_yield_u

Calculates the standard deviation of each real result of `zero_coupon_yield` for measured real inputs. The value is the plain result.
Equation: s_j^2 = sum_i (df_j/dx_i s_i)^2 for independent inputs.
Steps: call the plain function; for each input with a standard deviation above 0 find the slope of each result by central differences at two step widths; accept it only if both sides and both widths agree; add the squared term; an input at a corner, a step or an infinite slope gives an error.
Derivation: the result f is a differentiable function of the inputs near the point. A first-order Taylor expansion gives f(x + e) = f(x) + sum_i (df/dx_i) e_i. For independent errors e_i with variance s_i^2 the variance of the sum is the sum of (df/dx_i)^2 s_i^2. The slope df/dx_i is the limit of the central difference (f(x + h) - f(x - h)) / (2 h), which Richardson extrapolation of two step widths brings to the accuracy of the check.

