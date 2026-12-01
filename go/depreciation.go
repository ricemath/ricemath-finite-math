package finitemath

import "math"

func checkAsset[T Float](cost, salvage T, life uint32) error {
	if err := checkPositive("cost", cost); err != nil {
		return err
	}
	if err := checkNonNegative("salvage", salvage); err != nil {
		return err
	}
	if salvage > cost {
		return &InvalidInputError{Name: "salvage", Reason: "must not exceed cost"}
	}
	return checkCount("life", life, 1, math.MaxUint32)
}

// StraightLine returns the constant depreciation (cost - salvage) / life.
// Errors: InvalidInput if cost is not finite and positive, salvage is not finite or
// outside 0..=cost, or life is zero. NoValue if the result is not finite.
func StraightLine[T Float](cost, salvage T, life uint32) (T, error) {
	if err := checkAsset(cost, salvage, life); err != nil {
		return 0, err
	}
	return value((cost - salvage) / T(life))
}

// DecliningBalance returns cost * exp((period-1) * x) * (-expm1(x)), with x = ln(salvage/cost) / life.
// Zero salvage gives cost in period 1 and zero after. Equal cost and salvage give zero.
// Errors: InvalidInput if cost is not finite and positive, salvage is not finite or outside
// 0..=cost, life is zero, or period is outside 1..=life. NoValue if the result is not finite.
func DecliningBalance[T Float](cost, salvage T, life, period uint32) (T, error) {
	if err := checkAsset(cost, salvage, life); err != nil {
		return 0, err
	}
	if err := checkCount("period", period, 1, life); err != nil {
		return 0, err
	}
	if salvage == 0 {
		if period == 1 {
			return value(cost)
		}
		return value(T(0))
	}
	// log_ratio branch of the Rust function: ln1p keeps a salvage near cost, and
	// ln(salvage) - ln(cost) covers a ratio that underflows to zero.
	two := T(2)
	ratio := salvage / cost
	var logRatio T
	if salvage > cost/two {
		logRatio = ln1pT((salvage - cost) / cost)
	} else if ratio == 0 {
		logRatio = lnT(salvage) - lnT(cost)
	} else {
		logRatio = lnT(ratio)
	}
	x := logRatio / T(life)
	return value(cost * expT(T(period-1)*x) * -expm1T(x))
}

// DoubleDecliningBalance returns the period depreciation at rate 2/life, capped at the amount still above salvage.
// Starting from book = cost, each period takes min(book * (2/life), max(book-salvage, 0)). There is no straight-line switch.
// Errors: InvalidInput if cost is not finite and positive, salvage is not finite or outside
// 0..=cost, life is zero, or period is outside 1..=life. NoValue if the result is not finite.
func DoubleDecliningBalance[T Float](cost, salvage T, life, period uint32) (T, error) {
	if err := checkAsset(cost, salvage, life); err != nil {
		return 0, err
	}
	if err := checkCount("period", period, 1, life); err != nil {
		return 0, err
	}
	rate := T(2) / T(life)
	book := cost
	var depreciation T
	for range period {
		remaining := book - salvage
		if remaining <= 0 {
			return value(T(0))
		}
		// For life 1, the cap is selected before book * 2 can overflow.
		if rate >= 1 {
			depreciation = remaining
		} else {
			candidate := book * rate
			if candidate < remaining {
				depreciation = candidate
			} else {
				depreciation = remaining
			}
		}
		book = book - depreciation
	}
	return value(depreciation)
}

// SumOfYearsDigits returns (cost - salvage) * 2 * (life - period + 1) / (life * (life + 1)).
// Errors: InvalidInput if cost is not finite and positive, salvage is not finite or outside
// 0..=cost, life is zero, or period is outside 1..=life. NoValue if the result is not finite.
func SumOfYearsDigits[T Float](cost, salvage T, life, period uint32) (T, error) {
	if err := checkAsset(cost, salvage, life); err != nil {
		return 0, err
	}
	if err := checkCount("period", period, 1, life); err != nil {
		return 0, err
	}
	n := T(life)
	weight := (T(life-period+1) / n) * (T(2) / (n + 1))
	return value((cost - salvage) * weight)
}
