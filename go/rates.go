package finitemath

import "math"

// Nper returns the number of periods that takes pv to fv with payment pmt.
// At rate 0 the result is -(fv+pv)/pmt. Otherwise it is
// ln1p(-rate*(fv+pv)/denominator) / ln1p(rate), where denominator is pmt*(1+rate*w)+pv*rate
// and w is 1 for Begin and 0 for End.
// Errors: InvalidInput when an input is not finite or rate <= -1; NoValue when the formula has none.
func Nper[T Float](rate, pmt, pv, fv T, when When) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkThree("pmt", pmt, "pv", pv, "fv", fv); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(-(fv + pv) / pmt)
	}
	return nperAtRate(rate, pmt, pv, fv, when)
}

func checkThree[T Float](n1 string, v1 T, n2 string, v2 T, n3 string, v3 T) error {
	if err := checkFinite(n1, v1); err != nil {
		return err
	}
	if err := checkFinite(n2, v2); err != nil {
		return err
	}
	return checkFinite(n3, v3)
}

func nperAtRate[T Float](rate, pmt, pv, fv T, when When) (T, error) {
	c := T(rate*T(when)) + 1
	denominator := T(pmt*c) + T(pv*rate)
	if denominator == 0 {
		return 0, &NoValueError{Reason: "the period formula has a zero denominator"}
	}
	argument := -rate * (fv + pv) / denominator
	if argument <= -1 {
		return 0, &NoValueError{Reason: "the period formula has no real logarithm"}
	}
	return value(ln1pT(argument) / ln1pT(rate))
}

// Rate returns the rate per period that takes pv to fv in nper payments of pmt.
// The result is the root of smallest magnitude on the log-rate grid.
// Errors: InvalidInput when an input is not finite or nper <= 0; NoSolution when the grid has no root; NoValue when that root is not finite.
func Rate[T Float](nper, pmt, pv, fv T, when When) (T, error) {
	if err := checkPositive("nper", nper); err != nil {
		return 0, err
	}
	if err := checkThree("pmt", pmt, "pv", pv, "fv", fv); err != nil {
		return 0, err
	}
	root, err := nearestRoot(func(r T) T {
		return rateResidual(nper, pmt, pv, fv, r, when)
	})
	if err != nil {
		return 0, &NoSolutionError{Reason: "the equation has no sign change on the search grid"}
	}
	return value(root)
}

func rateResidual[T Float](nper, pmt, pv, fv, r T, when When) T {
	x := nper * ln1pT(r)
	annuity := nper
	if r != 0 {
		annuity = expm1T(x) / r
	}
	c := T(r*T(when)) + 1
	return fv + T(pv*expT(x)) + T(pmt*c*annuity)
}

// Npv returns the net present value of values. The first value is at time zero.
// Each term is values[t] * exp(-t*ln1p(rate)), summed with a cancellation correction.
// Errors: InvalidInput when rate <= -1 or values is empty or holds a non-finite value; NoValue when the sum is not finite.
func Npv[T Float](rate T, values []T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkValues("values", values, 1); err != nil {
		return 0, err
	}
	logRate := ln1pT(rate)
	var sum, correction T
	for t, v := range values {
		if v == 0 {
			continue
		}
		term := v * expT(-T(t)*logRate)
		sum, correction = kahanAdd(sum, correction, term)
	}
	return value(sum + correction)
}

func kahanAdd[T Float](sum, correction, term T) (total, corrected T) {
	next := sum + term
	var lost T
	if absT(sum) >= absT(term) {
		lost = (sum - next) + term
	} else {
		lost = (term - next) + sum
	}
	return next, correction + lost
}

// Irr returns the root r > -1 of Npv with the smallest magnitude on the log-rate grid.
// Errors: InvalidInput when fewer than two values are given or a value is not finite;
// NoSolution when the values have one sign or the grid has no root; NoValue when the root is not finite.
func Irr[T Float](values []T) (T, error) {
	if err := checkValues("values", values, 2); err != nil {
		return 0, err
	}
	if err := bothSigns(values); err != nil {
		return 0, err
	}
	root, err := nearestRoot(func(r T) T {
		y, npvErr := Npv(r, values)
		if npvErr != nil {
			return T(math.NaN())
		}
		return y
	})
	if err != nil {
		return 0, &NoSolutionError{Reason: "the cash flows have no root on the search grid"}
	}
	return value(root)
}

// Mirr returns the modified internal rate of return of values.
// The power uses logarithms and expm1: inflows are discounted at reinvestRate and outflows at financeRate.
// Errors: InvalidInput for a short or non-finite series or a rate <= -1; NoSolution when the series has one sign; NoValue when the result is not finite.
func Mirr[T Float](values []T, financeRate, reinvestRate T) (T, error) {
	if err := checkValues("values", values, 2); err != nil {
		return 0, err
	}
	if err := checkRate("finance_rate", financeRate); err != nil {
		return 0, err
	}
	if err := checkRate("reinvest_rate", reinvestRate); err != nil {
		return 0, err
	}
	if err := bothSigns(values); err != nil {
		return 0, err
	}
	return mirrValue(values, financeRate, reinvestRate)
}

func mirrValue[T Float](values []T, financeRate, reinvestRate T) (T, error) {
	financeLog, reinvestLog := ln1pT(financeRate), ln1pT(reinvestRate)
	var positive, negative T
	for t, v := range values {
		time := T(t)
		switch {
		case v > 0:
			positive += T(v * expT(-time*reinvestLog))
		case v < 0:
			negative -= T(v * expT(-time*financeLog))
		}
	}
	periods := T(len(values) - 1)
	power := (lnT(positive)-lnT(negative))/periods + reinvestLog
	return value(expm1T(power))
}

func bothSigns[T Float](values []T) error {
	pos, neg := false, false
	for _, v := range values {
		pos = pos || v > 0
		neg = neg || v < 0
	}
	if pos && neg {
		return nil
	}
	return &NoSolutionError{Reason: "cash flows must contain both positive and negative values"}
}
