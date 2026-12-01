package finitemath

// AnnuityPv returns payment * (1 + rate*w) * (1 - (1+rate)^(-nper)) / rate.
// At rate 0 the value is payment * nper. w is 1 for Begin and 0 for End.
// Errors: InvalidInput for a nonfinite input, rate <= -1, or nper < 0; NoValue for a nonfinite result.
func AnnuityPv[T Float](rate, nper, payment T, when When) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkNonNegative("nper", nper); err != nil {
		return 0, err
	}
	if err := checkFinite("payment", payment); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(payment * nper)
	}
	c := T(rate*T(when)) + 1
	return value(payment * c * (-expm1T(-nper*ln1pT(rate)) / rate))
}

// AnnuityFv returns payment * (1 + rate*w) * ((1+rate)^nper - 1) / rate.
// At rate 0 the value is payment * nper. w is 1 for Begin and 0 for End.
// Errors: InvalidInput for a nonfinite input, rate <= -1, or nper < 0; NoValue for a nonfinite result.
func AnnuityFv[T Float](rate, nper, payment T, when When) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkNonNegative("nper", nper); err != nil {
		return 0, err
	}
	if err := checkFinite("payment", payment); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(payment * nper)
	}
	c := T(rate*T(when)) + 1
	return value(payment * c * (expm1T(nper*ln1pT(rate)) / rate))
}

// GrowingAnnuityPv returns payment * (1 - ((1+growth)/(1+rate))^nper) / (rate - growth).
// The first payment is at period 1. At equal rates the value is payment * nper / (1+rate).
// Errors: InvalidInput for a nonfinite input, either rate at or below -1, or nper < 0; NoValue for a nonfinite result.
func GrowingAnnuityPv[T Float](rate, growth, nper, payment T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkRate("growth", growth); err != nil {
		return 0, err
	}
	if err := checkNonNegative("nper", nper); err != nil {
		return 0, err
	}
	if err := checkFinite("payment", payment); err != nil {
		return 0, err
	}
	if rate == growth {
		return value(payment * nper / (1 + rate))
	}
	d := ln1pT((growth - rate) / (1 + rate))
	return value(payment * -expm1T(nper*d) / (rate - growth))
}

// Perpetuity returns payment * (1 + rate*w) / rate.
// w is 1 for Begin and 0 for End.
// Errors: InvalidInput for a nonfinite input or rate <= -1; NoValue for rate <= 0 or a nonfinite result.
func Perpetuity[T Float](rate, payment T, when When) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkFinite("payment", payment); err != nil {
		return 0, err
	}
	if rate <= 0 {
		return 0, &NoValueError{Reason: "perpetuity requires a positive rate"}
	}
	return value(payment * (T(rate*T(when)) + 1) / rate)
}

// GrowingPerpetuity returns payment / (rate - growth).
// The first payment is at the end of period 1.
// Errors: InvalidInput for a nonfinite input or either rate at or below -1; NoValue for rate <= growth or a nonfinite result.
func GrowingPerpetuity[T Float](rate, growth, payment T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkRate("growth", growth); err != nil {
		return 0, err
	}
	if err := checkFinite("payment", payment); err != nil {
		return 0, err
	}
	if rate <= growth {
		return 0, &NoValueError{Reason: "rate must exceed growth for a growing perpetuity"}
	}
	return value(payment / (rate - growth))
}

// SinkingFundPayment returns futureValue * rate / ((1 + rate*w) * ((1+rate)^nper - 1)).
// At rate 0 the value is futureValue / nper. w is 1 for Begin and 0 for End.
// Errors: InvalidInput for a nonfinite input, rate <= -1, or nper <= 0; NoValue for a nonfinite result.
func SinkingFundPayment[T Float](rate, nper, futureValue T, when When) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkPositive("nper", nper); err != nil {
		return 0, err
	}
	if err := checkFinite("future_value", futureValue); err != nil {
		return 0, err
	}
	if rate == 0 {
		return value(futureValue / nper)
	}
	c := T(rate*T(when)) + 1
	x := nper * ln1pT(rate)
	if x > 0 {
		return value(futureValue * expT(-x) * rate / (c * -expm1T(-x)))
	}
	return value(futureValue * rate / (c * expm1T(x)))
}
