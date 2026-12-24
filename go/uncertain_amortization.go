package finitemath

type amortKind int

const (
	amortBalance amortKind = iota
	amortInterest
	amortPaid
)

var amortForm = uform{[]string{"rate", "principal"}, []Range{lower(-1, true), Unlimited()}}

func amortCore(kind amortKind, nper, k uint32, x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	return amortForm.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		switch kind {
		case amortBalance:
			return BalanceAfter(x[0], nper, x[1], k)
		case amortInterest:
			return TotalInterest(x[0], nper, x[1])
		case amortPaid:
			return TotalPaid(x[0], nper, x[1])
		}
		return TotalPaid(x[0], nper, x[1])
	}, func(v, u []float64, _ [][]float64) Probe {
		r, p := v[0], v[1]
		if kind == amortBalance {
			first, sf, _ := accumulationB(r, float64(k))
			total, st, _ := accumulationB(r, float64(nper))
			return Probe{Grad: []float64{-p * (sf*total - first*st) / (total * total), 1 - first/total}, Corner: zeroCorner(r, u[0])}
		}
		nf := float64(nper)
		a, ar, _ := ordinaryA(r, nf)
		minus := 0.0
		if kind == amortInterest {
			minus = 1
		}
		return Probe{Grad: []float64{-nf * p * ar / (a * a), nf/a - minus}, Corner: zeroCorner(r, u[0])}
	})
}

// BalanceAfterU is BalanceAfter with an uncertainty on rate and principal.
func BalanceAfterU(rate Measured, nper uint32, principal Measured, k uint32) (Uncertain, error) {
	x, sd := splitM(rate, principal)
	return outOf(amortCore(amortBalance, nper, k, x, sd, nil, false))
}

// BalanceAfterPropagate is BalanceAfterU with slices (rate, principal), a correlation matrix and the full gradient.
func BalanceAfterPropagate(values, stdDevs []float64, corr [][]float64, nper, k uint32) (Propagated, error) {
	return amortCore(amortBalance, nper, k, values, stdDevs, corr, true)
}

// TotalInterestU is TotalInterest with an uncertainty on rate and principal.
func TotalInterestU(rate Measured, nper uint32, principal Measured) (Uncertain, error) {
	x, sd := splitM(rate, principal)
	return outOf(amortCore(amortInterest, nper, 0, x, sd, nil, false))
}

// TotalInterestPropagate is TotalInterestU with slices (rate, principal), a correlation matrix and the full gradient.
func TotalInterestPropagate(values, stdDevs []float64, corr [][]float64, nper uint32) (Propagated, error) {
	return amortCore(amortInterest, nper, 0, values, stdDevs, corr, true)
}

// TotalPaidU is TotalPaid with an uncertainty on rate and principal.
func TotalPaidU(rate Measured, nper uint32, principal Measured) (Uncertain, error) {
	x, sd := splitM(rate, principal)
	return outOf(amortCore(amortPaid, nper, 0, x, sd, nil, false))
}

// TotalPaidPropagate is TotalPaidU with slices (rate, principal), a correlation matrix and the full gradient.
func TotalPaidPropagate(values, stdDevs []float64, corr [][]float64, nper uint32) (Propagated, error) {
	return amortCore(amortPaid, nper, 0, values, stdDevs, corr, true)
}
