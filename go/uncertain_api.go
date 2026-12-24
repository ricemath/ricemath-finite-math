package finitemath

import "math"

// uform describes one uncertain call: the names and ranges of its inputs.
type uform struct {
	names  []string
	ranges []Range
}

// lower is a range with only a lower limit.
func lower(at float64, strict bool) Range {
	return Range{Min: at, Max: math.Inf(1), MinStrict: strict}
}

// run is the shared body of every U and Propagate form. The plain error comes
// first. A call whose only output is unavailable fails with its Err.
func (f uform) run(x, sd []float64, corr [][]float64, promise bool, plain func(x []float64) (float64, error),
	probe func(v, u []float64, r [][]float64) Probe,
) (Propagated, error) {
	n := len(f.names)
	if len(x) != n {
		return Propagated{}, &LengthMismatchError{Name: "values", Expected: n, Found: len(x)}
	}
	if len(sd) != n {
		return Propagated{}, &LengthMismatchError{Name: "std_dev", Expected: n, Found: len(sd)}
	}
	pl, perr := plain(x)
	if perr != nil {
		return Propagated{}, perr
	}
	p, err := Propagate(Call{Plain: pl, X: x, SD: sd, Corr: corr, Names: f.names, Ranges: f.ranges, Promise: promise}, probe)
	if err != nil {
		return Propagated{}, err
	}
	return p, p.Output.Err
}

// runU is run for a U form: measured inputs, no matrix, no promise of a full gradient.
func (f uform) runU(m []Measured, plain func(x []float64) (float64, error),
	probe func(v, u []float64, r [][]float64) Probe,
) (Uncertain, error) {
	x, sd := make([]float64, len(m)), make([]float64, len(m))
	for i, v := range m {
		x[i], sd[i] = v.Value, v.StdDev
	}
	p, err := f.run(x, sd, nil, false, plain, probe)
	return p.Output, err
}

// splitM splits measured numbers into values and standard deviations.
func splitM(m ...Measured) (x, sd []float64) {
	x, sd = make([]float64, len(m)), make([]float64, len(m))
	for i, v := range m {
		x[i], sd[i] = v.Value, v.StdDev
	}
	return x, sd
}

// outOf keeps the output of a propagated call for a U form.
func outOf(p Propagated, err error) (Uncertain, error) { return p.Output, err }

// zeroCorner is "rate" when 0 is within 2 standard deviations of the rate.
func zeroCorner(r, u float64) string {
	if u > 0 && math.Abs(r) <= 2*u {
		return "rate"
	}
	return ""
}

// ordinaryA is (1-(1+r)^-n)/r with its derivatives in r and n.
func ordinaryA(r, n float64) (a, ar, an float64) {
	if r == 0 {
		return n, -n * (n + 1) / 2, 1
	}
	x := math.Log1p(r)
	e := math.Exp(-n * x)
	a = -math.Expm1(-n*x) / r
	return a, (n*e/(1+r) - a) / r, x * e / r
}

// accumulationB is ((1+r)^n-1)/r with its derivatives in r and n.
func accumulationB(r, n float64) (b, br, bn float64) {
	if r == 0 {
		return n, n * (n - 1) / 2, 1
	}
	x := math.Log1p(r)
	e := math.Exp(n * x)
	b = math.Expm1(n*x) / r
	return b, (n*e/(1+r) - b) / r, x * e / r
}

// sdDiff is the standard deviation of a-b for inputs i and j with correlation rho.
func sdDiff(u []float64, i, j int, rho float64) float64 {
	return math.Sqrt(math.Max(u[i]*u[i]+u[j]*u[j]-2*rho*u[i]*u[j], 0))
}
