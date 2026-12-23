package finitemath

import "math"

// inf4 is the gradient that marks a pole or a flat equation: no output.
func inf4(n int) Probe {
	g := make([]float64, n)
	for i := range g {
		g[i] = math.Inf(1)
	}
	return Probe{Grad: g}
}

func linSD(g, u []float64, r [][]float64) float64 {
	s := 0.0
	for i := range g {
		for j := range g {
			s += g[i] * g[j] * u[i] * u[j] * r[i][j]
		}
	}
	return math.Sqrt(math.Max(s, 0))
}

func fvGrad(v []float64, w float64) []float64 {
	r, n, pmt, pv := v[0], v[1], v[2], v[3]
	l := math.Log1p(r)
	g := math.Exp(n * l)
	b, br, bn := accumulationB(r, n)
	c := 1 + r*w
	return []float64{-(pv*n*g/(1+r) + pmt*(w*b+c*br)), -(pv*g*l + pmt*c*bn), -c * b, -g}
}

func pvGrad(v []float64, w float64) []float64 {
	r, n, pmt, fv := v[0], v[1], v[2], v[3]
	l := math.Log1p(r)
	e := math.Exp(-n * l)
	a, ar, an := ordinaryA(r, n)
	c := 1 + r*w
	return []float64{fv*n*e/(1+r) - pmt*(w*a+c*ar), fv*l*e - pmt*c*an, -c * a, -e}
}

func pmtGrad(v []float64, w float64) []float64 {
	r, n, pv, fv := v[0], v[1], v[2], v[3]
	l := math.Log1p(r)
	g := math.Exp(n * l)
	b, br, bn := accumulationB(r, n)
	c := 1 + r*w
	top, bottom := fv+pv*g, c*b
	dTop := []float64{pv * n * g / (1 + r), pv * g * l, g, 1}
	dBottom := []float64{w*b + c*br, c * bn, 0, 0}
	out := make([]float64, 4)
	for i := range out {
		out[i] = -(dTop[i]*bottom - top*dBottom[i]) / (bottom * bottom)
	}
	return out
}

func partsGrad(v []float64, per uint32, w float64, interest bool) []float64 {
	if w > 0.5 && per == 1 {
		// The plain call: no interest yet, the whole payment is principal.
		if interest {
			return make([]float64, 4)
		}
		return pmtGrad(v, w)
	}
	r, n, pv, fv := v[0], v[1], v[2], v[3]
	k := float64(per - 1)
	b, br, bn := accumulationB(r, n)
	c := 1 + r*w
	f := math.Exp(k*math.Log1p(r)) / b
	fr := f * (k/(1+r) - br/b)
	s := pv + fv
	principal := []float64{-s * (fr*c - f*w) / (c * c), s * f * bn / (c * b), -f / c, -f / c}
	if !interest {
		return principal
	}
	pay := pmtGrad(v, w)
	for i := range pay {
		pay[i] -= principal[i]
	}
	return pay
}

func rateGrad(v []float64, r, w float64) []float64 {
	n, pmt, pv := v[0], v[1], v[2]
	l := math.Log1p(r)
	g := math.Exp(n * l)
	b, br, bn := accumulationB(r, n)
	c := 1 + r*w
	fr := pv*n*g/(1+r) + pmt*(w*b+c*br)
	fn := pv*g*l + pmt*c*bn
	scale := math.Abs(pv*n*g) + math.Abs(pmt*c*b) + math.Abs(pmt*w*b)
	if math.IsNaN(fr) || math.IsInf(fr, 0) || math.Abs(fr) <= 1e-12*scale {
		// A double root or a flat equation: the slope of the root is not one finite number.
		return inf4(4).Grad
	}
	return []float64{-fn / fr, -(c * b) / fr, -g / fr, -1 / fr}
}

func nperProbe(v, u []float64, corr [][]float64, w float64) Probe {
	r, pmt, pv, fv := v[0], v[1], v[2], v[3]
	s, c := fv+pv, 1+r*w
	d := pmt*c + pv*r
	k := pmt*w + pv
	// Seam: the denominator d is 0 (a pole of the period formula).
	if sd := linSD([]float64{k, c, r, 0}, u, corr); sd > 0 && math.Abs(d) <= 2*sd {
		return inf4(4)
	}
	a := -r * s / d
	da := []float64{-s/d + r*s*k/(d*d), r * s * c / (d * d), -r/d + r*r*s/(d*d), -r / d}
	// Seam: the argument of the logarithm reaches -1 (no real logarithm).
	if sd := linSD(da, u, corr); sd > 0 && 1+a <= 2*sd {
		return inf4(4)
	}
	corner := zeroCorner(r, u[0])
	if r == 0 {
		p := pmt
		return Probe{Grad: []float64{s*k/(p*p) - s*s/(2*p*p) - s/(2*p), s / (p * p), -1 / p, -1 / p}, Corner: corner}
	}
	l, bigA, opa := math.Log1p(r), math.Log1p(a), 1+a
	return Probe{Grad: []float64{da[0]/(opa*l) - bigA/(l*l*(1+r)), da[1] / (opa * l), da[2] / (opa * l), da[3] / (opa * l)}, Corner: corner}
}

func tvmForm(names []string, nperRange Range) uform {
	return uform{names, []Range{lower(-1, true), nperRange, Unlimited(), Unlimited()}}
}

// Nper.

// NperU is Nper with an uncertainty on rate, pmt, pv and fv. A pole of the
// formula (zero denominator, or a logarithm argument of -1) within 2 standard
// deviations makes the output unavailable.
func NperU(rate, pmt, pv, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, pmt, pv, fv)
	return outOf(nperCore(x, sd, nil, when, false))
}

// NperPropagate is NperU with slices, a correlation matrix and the full gradient.
func NperPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return nperCore(values, stdDevs, corr, when, true)
}

func nperCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	f := uform{[]string{"rate", "pmt", "pv", "fv"}, []Range{lower(-1, true), Unlimited(), Unlimited(), Unlimited()}}
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		return Nper(x[0], x[1], x[2], x[3], w)
	}, func(v, u []float64, r [][]float64) Probe { return nperProbe(v, u, r, float64(w)) })
}

// RateU is Rate with an uncertainty on nper, pmt, pv and fv. The gradient is
// the implicit derivative of the equation that Rate solves.
func RateU(nper, pmt, pv, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(nper, pmt, pv, fv)
	return outOf(rateCore(x, sd, nil, when, false))
}

// RatePropagate is RateU with slices, a correlation matrix and the full gradient.
func RatePropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return rateCore(values, stdDevs, corr, when, true)
}

func rateCore(x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	f := uform{[]string{"nper", "pmt", "pv", "fv"}, []Range{lower(0, true), Unlimited(), Unlimited(), Unlimited()}}
	var root float64
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		var err error
		root, err = Rate(x[0], x[1], x[2], x[3], w)
		return root, err
	}, func(v, _ []float64, _ [][]float64) Probe { return Probe{Grad: rateGrad(v, root, float64(w))} })
}

// FvU is Fv with an uncertainty on rate, nper, pmt and pv.
func FvU(rate, nper, pmt, pv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, pmt, pv)
	return outOf(tvmCore(0, x, sd, nil, when, false))
}

// FvPropagate is FvU with slices, a correlation matrix and the full gradient.
func FvPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return tvmCore(0, values, stdDevs, corr, when, true)
}

// PvU is Pv with an uncertainty on rate, nper, pmt and fv.
func PvU(rate, nper, pmt, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, pmt, fv)
	return outOf(tvmCore(1, x, sd, nil, when, false))
}

// PvPropagate is PvU with slices, a correlation matrix and the full gradient.
func PvPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return tvmCore(1, values, stdDevs, corr, when, true)
}

// PmtU is Pmt with an uncertainty on rate, nper, pv and fv.
func PmtU(rate, nper, pv, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, pv, fv)
	return outOf(tvmCore(2, x, sd, nil, when, false))
}

// PmtPropagate is PmtU with slices, a correlation matrix and the full gradient.
func PmtPropagate(values, stdDevs []float64, corr [][]float64, when When) (Propagated, error) {
	return tvmCore(2, values, stdDevs, corr, when, true)
}

// tvmCore serves Fv (0), Pv (1) and Pmt (2).
func tvmCore(which int, x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	names := [][]string{{"rate", "nper", "pmt", "pv"}, {"rate", "nper", "pmt", "fv"}, {"rate", "nper", "pv", "fv"}}[which]
	nperRange := lower(0, which == 2)
	return tvmForm(names, nperRange).run(x, sd, corr, promise, func(x []float64) (float64, error) {
		switch which {
		case 0:
			return Fv(x[0], x[1], x[2], x[3], w)
		case 1:
			return Pv(x[0], x[1], x[2], x[3], w)
		}
		return Pmt(x[0], x[1], x[2], x[3], w)
	}, func(v, u []float64, _ [][]float64) Probe {
		var grad []float64
		switch which {
		case 0:
			grad = fvGrad(v, float64(w))
		case 1:
			grad = pvGrad(v, float64(w))
		default:
			grad = pmtGrad(v, float64(w))
		}
		return Probe{Grad: grad, Corner: zeroCorner(v[0], u[0])}
	})
}

// IpmtU is Ipmt with an uncertainty on rate, nper, pv and fv; per stays plain.
func IpmtU(rate Measured, per uint32, nper, pv, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, pv, fv)
	return outOf(partsCore(true, per, x, sd, nil, when, false))
}

// IpmtPropagate is IpmtU with slices (rate, nper, pv, fv), a correlation matrix and the full gradient.
func IpmtPropagate(values, stdDevs []float64, corr [][]float64, per uint32, when When) (Propagated, error) {
	return partsCore(true, per, values, stdDevs, corr, when, true)
}

// PpmtU is Ppmt with an uncertainty on rate, nper, pv and fv; per stays plain.
func PpmtU(rate Measured, per uint32, nper, pv, fv Measured, when When) (Uncertain, error) {
	x, sd := splitM(rate, nper, pv, fv)
	return outOf(partsCore(false, per, x, sd, nil, when, false))
}

// PpmtPropagate is PpmtU with slices (rate, nper, pv, fv), a correlation matrix and the full gradient.
func PpmtPropagate(values, stdDevs []float64, corr [][]float64, per uint32, when When) (Propagated, error) {
	return partsCore(false, per, values, stdDevs, corr, when, true)
}

func partsCore(interest bool, per uint32, x, sd []float64, corr [][]float64, w When, promise bool) (Propagated, error) {
	f := tvmForm([]string{"rate", "nper", "pv", "fv"}, lower(float64(per), false))
	return f.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		if interest {
			return Ipmt(x[0], per, x[1], x[2], x[3], w)
		}
		return Ppmt(x[0], per, x[1], x[2], x[3], w)
	}, func(v, u []float64, _ [][]float64) Probe {
		return Probe{Grad: partsGrad(v, per, float64(w), interest), Corner: zeroCorner(v[0], u[0])}
	})
}
