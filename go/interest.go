package finitemath

import "math"

// SimpleInterest returns principal * rate * time.
// Errors: InvalidInput for invalid inputs (finite values, time >= 0), or NoValue on overflow.
func SimpleInterest[T Float](principal, rate, time T) (T, error) {
	if err := checkFinite("principal", principal); err != nil {
		return 0, err
	}
	if err := checkFinite("rate", rate); err != nil {
		return 0, err
	}
	if err := checkNonNegative("time", time); err != nil {
		return 0, err
	}
	return value(principal * rate * time)
}

// CompoundAmount returns principal * exp(m * years * ln(1 + annualRate/m)), where m is periodsPerYear.
// Errors: InvalidInput (finite inputs, years >= 0, m >= 1, annualRate/m > -1; the rate name is annual_rate), or NoValue.
func CompoundAmount[T Float](principal, annualRate T, periodsPerYear uint32, years T) (T, error) {
	if err := checkFinite("principal", principal); err != nil {
		return 0, err
	}
	if err := checkFinite("annual_rate", annualRate); err != nil {
		return 0, err
	}
	if err := checkCount("periods_per_year", periodsPerYear, 1, math.MaxUint32); err != nil {
		return 0, err
	}
	if err := checkNonNegative("years", years); err != nil {
		return 0, err
	}
	m := T(periodsPerYear)
	if err := checkRate("annual_rate", annualRate/m); err != nil {
		return 0, err
	}
	return value(principal * expT(m*years*ln1pT(annualRate/m)))
}

// ContinuousAmount returns principal * exp(annualRate * years).
// Errors: InvalidInput (finite inputs, years >= 0), or NoValue on overflow.
func ContinuousAmount[T Float](principal, annualRate, years T) (T, error) {
	if err := checkFinite("principal", principal); err != nil {
		return 0, err
	}
	if err := checkFinite("annual_rate", annualRate); err != nil {
		return 0, err
	}
	if err := checkNonNegative("years", years); err != nil {
		return 0, err
	}
	return value(principal * expT(annualRate*years))
}

// EffectiveRate returns expm1(m * ln(1 + nominalRate/m)), where m is periodsPerYear.
// Errors: InvalidInput (nominalRate finite, m >= 1, nominalRate/m > -1), or NoValue on overflow.
func EffectiveRate[T Float](nominalRate T, periodsPerYear uint32) (T, error) {
	if err := checkFinite("nominal_rate", nominalRate); err != nil {
		return 0, err
	}
	if err := checkCount("periods_per_year", periodsPerYear, 1, math.MaxUint32); err != nil {
		return 0, err
	}
	m := T(periodsPerYear)
	if err := checkRate("nominal_rate", nominalRate/m); err != nil {
		return 0, err
	}
	return value(expm1T(m * ln1pT(nominalRate/m)))
}

// NominalRate returns m * expm1(ln(1 + effectiveRate) / m), where m is periodsPerYear.
// Errors: InvalidInput (effectiveRate finite and greater than -1, m >= 1), or NoValue on overflow.
func NominalRate[T Float](effectiveRate T, periodsPerYear uint32) (T, error) {
	if err := checkRate("effective_rate", effectiveRate); err != nil {
		return 0, err
	}
	if err := checkCount("periods_per_year", periodsPerYear, 1, math.MaxUint32); err != nil {
		return 0, err
	}
	m := T(periodsPerYear)
	return value(m * expm1T(ln1pT(effectiveRate)/m))
}

// TimeToMultiple returns ln(multiple) / ln(1 + rate), the periods needed to reach multiple.
// Errors: InvalidInput (rate finite and greater than -1, multiple finite and positive), or NoValue when rate == 0 or the result is not finite.
func TimeToMultiple[T Float](rate, multiple T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkPositive("multiple", multiple); err != nil {
		return 0, err
	}
	return value(lnT(multiple) / ln1pT(rate))
}
