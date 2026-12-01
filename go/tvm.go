package finitemath

// Fv returns the future value; cash received is positive and cash paid is negative.
func Fv[T Float](rate, nper, pmt, pv T, when When) (T, error) {
	if err := checkTVMInputs(rate, nper, pmt, pv, "pmt", "pv", false); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(-(T(pmt*nper) + pv))
	}
	c, x := T(rate*T(when))+1, nper*ln1pT(rate)
	return value(-(T(pv*expT(x)) + T(pmt*c*(expm1T(x)/rate))))
}

// Pv returns the present value of payments and a future value.
func Pv[T Float](rate, nper, pmt, fv T, when When) (T, error) {
	if err := checkTVMInputs(rate, nper, pmt, fv, "pmt", "fv", false); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(-(T(pmt*nper) + fv))
	}
	c, x := T(rate*T(when))+1, nper*ln1pT(rate)
	if x > 0 {
		return value(T(-(fv * expT(-x))) + T(pmt*c*(expm1T(-x)/rate)))
	}
	return value(-(T(pmt*c*(expm1T(x)/rate)) + fv) / expT(x))
}

// Pmt returns the level payment that takes pv to fv in nper periods.
func Pmt[T Float](rate, nper, pv, fv T, when When) (T, error) {
	if err := checkTVMInputs(rate, nper, pv, fv, "pv", "fv", true); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(-(fv + pv) / nper)
	}
	c, x := T(rate*T(when))+1, nper*ln1pT(rate)
	if x > 0 {
		return value(-(T(fv*expT(-x)) + pv) * rate / (c * -expm1T(-x)))
	}
	return value(-(T(pv*expT(x)) + fv) * rate / (c * expm1T(x)))
}

func checkTVMInputs[T Float](rate, nper, a, b T, an, bn string, positive bool) error {
	if err := checkRate("rate", rate); err != nil {
		return err
	}
	checkNper := checkNonNegative[T]
	if positive {
		checkNper = checkPositive[T]
	}
	if err := checkNper("nper", nper); err != nil {
		return err
	}
	if err := checkFinite(an, a); err != nil {
		return err
	}
	return checkFinite(bn, b)
}
