package finitemath

import "math"

// AnnuityPvU is AnnuityPv with an uncertainty on rate, nper and payment. The
// value has the bits of AnnuityPv. It warns when rate is within 2 standard
// deviations of -1 or 0, or nper of 0.
func AnnuityPvU(rate, nper, payment Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, payment)
	return outOf(annuityPvCore(x, sd, nil, when, false))
}

// AnnuityPvPropagate is AnnuityPvU with slices, an optional correlation matrix
// (nil is the identity) and the full gradient.
func AnnuityPvPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return annuityPvCore(values, stdDevs, corr, when, true)
}

var annuityForm = uform{[]string{"rate", "nper", "payment"}, []Range{lower(-1, true), lower(0, false), Unlimited()}}

func annuityPvCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	return annuityForm.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return AnnuityPv(x[0], x[1], x[2], w)
	}, func(v, u []float64, _ [][]float64) Probe {
		a, ar, an := ordinaryA(v[0], v[1])
		wf, cc := float64(w), 1+v[0]*float64(w)
		return Probe{Grad: []float64{v[2] * (wf*a + cc*ar), v[2] * cc * an, cc * a}, Corner: zeroCorner(v[0], u[0])}
	})
}

// AnnuityFvU is AnnuityFv with an uncertainty on rate, nper and payment.
func AnnuityFvU(rate, nper, payment Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, payment)
	return outOf(annuityFvCore(x, sd, nil, when, false))
}

// AnnuityFvPropagate is AnnuityFvU with slices, a correlation matrix and the full gradient.
func AnnuityFvPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return annuityFvCore(values, stdDevs, corr, when, true)
}

func annuityFvCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	return annuityForm.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return AnnuityFv(x[0], x[1], x[2], w)
	}, func(v, u []float64, _ [][]float64) Probe {
		b, br, bn := accumulationB(v[0], v[1])
		wf, cc := float64(w), 1+v[0]*float64(w)
		return Probe{Grad: []float64{v[2] * (wf*b + cc*br), v[2] * cc * bn, cc * b}, Corner: zeroCorner(v[0], u[0])}
	})
}

// GrowingAnnuityPvU is GrowingAnnuityPv with an uncertainty on every input.
func GrowingAnnuityPvU(rate, growth, nper, payment Measured) (Uncertain, error) {
	x, sd := splitM(rate, growth, nper, payment)
	return outOf(growingAnnuityPvCore(x, sd, nil, false))
}

// GrowingAnnuityPvPropagate is GrowingAnnuityPvU with slices, a correlation matrix and the full gradient.
func GrowingAnnuityPvPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return growingAnnuityPvCore(values, stdDevs, corr, true)
}

func growingAnnuityPvCore(x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "growth", "nper", "payment"}, []Range{lower(-1, true), lower(-1, true), lower(0, false), Unlimited()}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return GrowingAnnuityPv(x[0], x[1], x[2], x[3])
	}, func(v, u []float64, r [][]float64) Probe {
		rt, g, n, p := v[0], v[1], v[2], v[3]
		d := rt - g
		corner := ""
		if sdd := sdDiff(u, 0, 1, r[0][1]); sdd > 0 && math.Abs(d) <= 2*sdd {
			corner = "rate"
		}
		if d == 0 {
			k := 1 + rt
			return Probe{Grad: []float64{-p*n/(k*k) - p*n*(n-1)/(2*k*k), p * n * (n - 1) / (2 * k * k), p / k, n / k}, Corner: corner}
		}
		q := (1 + g) / (1 + rt)
		qn := math.Pow(q, n)
		fq := 1 - qn
		fr, fg, fn := n*qn/(1+rt), -n*qn/(1+g), -qn*math.Log(q)
		return Probe{Grad: []float64{p * (fr*d - fq) / (d * d), p * (fg*d + fq) / (d * d), p * fn / d, fq / d}, Corner: corner}
	})
}

// PerpetuityU is Perpetuity with an uncertainty on rate and payment.
func PerpetuityU(rate, payment Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, payment)
	return outOf(perpetuityCore(x, sd, nil, when, false))
}

// PerpetuityPropagate is PerpetuityU with slices, a correlation matrix and the full gradient.
func PerpetuityPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return perpetuityCore(values, stdDevs, corr, when, true)
}

func perpetuityCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "payment"}, []Range{lower(0, true), Unlimited()}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return Perpetuity(x[0], x[1], w)
	}, func(v, _ []float64, _ [][]float64) Probe {
		return Probe{Grad: []float64{-v[1] / (v[0] * v[0]), (1 + v[0]*float64(w)) / v[0]}}
	})
}

// GrowingPerpetuityU is GrowingPerpetuity with an uncertainty on rate, growth and payment.
func GrowingPerpetuityU(rate, growth, payment Measured) (Uncertain, error) {
	x, sd := splitM(rate, growth, payment)
	return outOf(growingPerpetuityCore(x, sd, nil, false))
}

// GrowingPerpetuityPropagate is GrowingPerpetuityU with slices, a correlation matrix and the full gradient.
func GrowingPerpetuityPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return growingPerpetuityCore(values, stdDevs, corr, true)
}

func growingPerpetuityCore(x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "growth", "payment"}, []Range{lower(-1, true), lower(-1, true), Unlimited()}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return GrowingPerpetuity(x[0], x[1], x[2])
	}, func(v, u []float64, r [][]float64) Probe {
		d := v[0] - v[1]
		corner := ""
		if sdd := sdDiff(u, 0, 1, r[0][1]); sdd > 0 && d-2*sdd <= 0 {
			corner = "rate"
		}
		return Probe{Grad: []float64{-v[2] / (d * d), v[2] / (d * d), 1 / d}, Corner: corner}
	})
}

// SinkingFundPaymentU is SinkingFundPayment with an uncertainty on rate, nper and futureValue.
func SinkingFundPaymentU(rate, nper, futureValue Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, futureValue)
	return outOf(sinkingFundCore(x, sd, nil, when, false))
}

// SinkingFundPaymentPropagate is SinkingFundPaymentU with slices, a correlation matrix and the full gradient.
func SinkingFundPaymentPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return sinkingFundCore(values, stdDevs, corr, when, true)
}

func sinkingFundCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "nper", "future_value"}, []Range{lower(-1, true), lower(0, true), Unlimited()}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return SinkingFundPayment(x[0], x[1], x[2], w)
	}, func(v, u []float64, _ [][]float64) Probe {
		b, br, bn := accumulationB(v[0], v[1])
		wf, cc := float64(w), 1+v[0]*float64(w)
		s2 := (cc * b) * (cc * b)
		return Probe{Grad: []float64{-v[2] * (wf*b + cc*br) / s2, -v[2] * cc * bn / s2, 1 / (cc * b)}, Corner: zeroCorner(v[0], u[0])}
	})
}
