package finitemath

import "math"

// SimpleInterestU is SimpleInterest with an uncertainty on principal, rate and time.
func SimpleInterestU(principal, rate, time Measured) (Uncertain, error) {
	x, sd := splitM(principal, rate, time)
	return outOf(simpleInterestCore(x, sd, nil, false))
}

// SimpleInterestPropagate is SimpleInterestU with slices, a correlation matrix and the full gradient.
func SimpleInterestPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return simpleInterestCore(values, stdDevs, corr, true)
}

func simpleInterestCore(x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	f := uform{[]string{"principal", "rate", "time"}, []Range{Unlimited(), Unlimited(), lower(0, false)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return SimpleInterest(x[0], x[1], x[2])
	}, func(v, _ []float64, _ [][]float64) Probe {
		return Probe{Grad: []float64{v[1] * v[2], v[0] * v[2], v[0] * v[1]}}
	})
}

// CompoundAmountU is CompoundAmount with an uncertainty on principal, annualRate and years.
func CompoundAmountU(principal, annualRate Measured, periodsPerYear uint32, years Measured) (Uncertain, error) {
	x, sd := splitM(principal, annualRate, years)
	return outOf(compoundAmountCore(periodsPerYear, x, sd, nil, false))
}

// CompoundAmountPropagate is CompoundAmountU with slices (principal, annualRate, years), a correlation matrix and the full gradient.
func CompoundAmountPropagate(values, stdDevs []float64, corr [][]float64, periodsPerYear uint32) (Propagated, error) {
	return compoundAmountCore(periodsPerYear, values, stdDevs, corr, true)
}

func compoundAmountCore(ppy uint32, x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	m := float64(ppy)
	f := uform{[]string{"principal", "annual_rate", "years"}, []Range{Unlimited(), lower(-m, true), lower(0, false)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return CompoundAmount(x[0], x[1], ppy, x[2])
	}, func(v, _ []float64, _ [][]float64) Probe {
		g := math.Exp(m * v[2] * math.Log1p(v[1]/m))
		return Probe{Grad: []float64{g, v[0] * g * v[2] / (1 + v[1]/m), v[0] * g * m * math.Log1p(v[1]/m)}}
	})
}

// ContinuousAmountU is ContinuousAmount with an uncertainty on principal, annualRate and years.
func ContinuousAmountU(principal, annualRate, years Measured) (Uncertain, error) {
	x, sd := splitM(principal, annualRate, years)
	return outOf(continuousAmountCore(x, sd, nil, false))
}

// ContinuousAmountPropagate is ContinuousAmountU with slices, a correlation matrix and the full gradient.
func ContinuousAmountPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return continuousAmountCore(values, stdDevs, corr, true)
}

func continuousAmountCore(x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	f := uform{[]string{"principal", "annual_rate", "years"}, []Range{Unlimited(), Unlimited(), lower(0, false)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return ContinuousAmount(x[0], x[1], x[2])
	}, func(v, _ []float64, _ [][]float64) Probe {
		g := math.Exp(v[1] * v[2])
		return Probe{Grad: []float64{g, v[0] * g * v[2], v[0] * g * v[1]}}
	})
}

// EffectiveRateU is EffectiveRate with an uncertainty on nominalRate.
func EffectiveRateU(nominalRate Measured, periodsPerYear uint32) (Uncertain, error) {
	x, sd := splitM(nominalRate)
	return outOf(effectiveRateCore(periodsPerYear, x, sd, nil, false))
}

// EffectiveRatePropagate is EffectiveRateU with slices of length 1, a correlation matrix and the full gradient.
func EffectiveRatePropagate(values, stdDevs []float64, corr [][]float64, periodsPerYear uint32) (Propagated, error) {
	return effectiveRateCore(periodsPerYear, values, stdDevs, corr, true)
}

func effectiveRateCore(ppy uint32, x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	m := float64(ppy)
	f := uform{[]string{"nominal_rate"}, []Range{lower(-m, true)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return EffectiveRate(x[0], ppy)
	}, func(v, _ []float64, _ [][]float64) Probe {
		return Probe{Grad: []float64{math.Exp(m*math.Log1p(v[0]/m)) / (1 + v[0]/m)}}
	})
}

// NominalRateU is NominalRate with an uncertainty on effectiveRate.
func NominalRateU(effectiveRate Measured, periodsPerYear uint32) (Uncertain, error) {
	x, sd := splitM(effectiveRate)
	return outOf(nominalRateCore(periodsPerYear, x, sd, nil, false))
}

// NominalRatePropagate is NominalRateU with slices of length 1, a correlation matrix and the full gradient.
func NominalRatePropagate(values, stdDevs []float64, corr [][]float64, periodsPerYear uint32) (Propagated, error) {
	return nominalRateCore(periodsPerYear, values, stdDevs, corr, true)
}

func nominalRateCore(ppy uint32, x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	m := float64(ppy)
	f := uform{[]string{"effective_rate"}, []Range{lower(-1, true)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return NominalRate(x[0], ppy)
	}, func(v, _ []float64, _ [][]float64) Probe {
		return Probe{Grad: []float64{math.Exp(math.Log1p(v[0])/m) / (1 + v[0])}}
	})
}

// TimeToMultipleU is TimeToMultiple with an uncertainty on rate and multiple.
// A rate within 2 standard deviations of the pole at 0 makes the output unavailable.
func TimeToMultipleU(rate, multiple Measured) (Uncertain, error) {
	x, sd := splitM(rate, multiple)
	return outOf(timeToMultipleCore(x, sd, nil, false))
}

// TimeToMultiplePropagate is TimeToMultipleU with slices, a correlation matrix and the full gradient.
func TimeToMultiplePropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return timeToMultipleCore(values, stdDevs, corr, true)
}

func timeToMultipleCore(x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "multiple"}, []Range{lower(-1, true), lower(0, true)}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return TimeToMultiple(x[0], x[1])
	}, func(v, u []float64, _ [][]float64) Probe {
		if u[0] > 0 && math.Abs(v[0]) <= 2*u[0] {
			// Pole at rate 0: the value changes sign there, so no output is given.
			return inf4(2)
		}
		l := math.Log1p(v[0])
		return Probe{Grad: []float64{-math.Log(v[1]) / (l * l * (1 + v[0])), 1 / (v[1] * l)}}
	})
}
