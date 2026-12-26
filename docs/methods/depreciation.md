# Methods of src/depreciation.rs

Symbols: C cost, S salvage value, L life in periods, k the period (1 to L). Amounts are in one currency.

## straight_line

Calculates the same depreciation in each period.
Equation: (C - S)/L.
Steps: check inputs (C above 0, 0 <= S <= C, L at least 1); subtract; divide.
Definition: straight-line depreciation is defined as the depreciable amount C - S spread evenly over L periods.

## declining_balance

Calculates the depreciation of period k when a constant fraction of the book value is written off.
Equation: d = 1 - (S/C)^(1/L) = -exp_m1(ln(S/C)/L); depreciation of period k = C (S/C)^((k-1)/L) d. S = 0: C in
period 1 and 0 after. The rate d is not rounded (Excel DB rounds it to 3 digits; this crate does not).
Steps: check inputs (k in 1..=L); handle S = 0; compute d; compute the power for k - 1; multiply.
Derivation: the book value after k periods is B_k = B_(k-1) (1 - d) = C (1 - d)^k. Require B_L = S, so
(1 - d)^L = S/C and d = 1 - (S/C)^(1/L). The depreciation of period k is B_(k-1) - B_k = B_(k-1) d =
C (1 - d)^(k-1) d, and 1 - d = (S/C)^(1/L).

## double_declining_balance

Calculates the depreciation of period k at twice the straight-line rate, never below the salvage value.
Equation: book_0 = C; dep_k = min(book_(k-1) 2/L, max(book_(k-1) - S, 0)); book_k = book_(k-1) - dep_k. There is no
change to straight line in the later periods.
Steps: no loop over the periods. For rate 2/L below 1, book before period k is C (1 - 2/L)^(k-1), computed with ln_1p and exp; dep_k = min(book 2/L, book - S), and 0 when book is at most S. For L = 1 (and L = 2) the whole C - S in period 1 and 0 after. Any life up to 4294967295 takes constant time.
Definition: the method is defined by this recurrence (rate 2/L on the book value, bounded so that the book value
does not fall below S).

## sum_of_years_digits

Calculates the depreciation of period k with weights that fall by one each period.
Equation: dep_k = (C - S)(L - k + 1) 2/(L (L + 1)).
Steps: check inputs (k in 1..=L); multiply and divide.
Definition: the method is defined by the weights (L - k + 1) divided by their sum L (L + 1)/2, applied to C - S.
