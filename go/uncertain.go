package finitemath

import (
	"fmt"
	"math"
)

// Measured is a value with its standard deviation. An exact number has StdDev 0.
type Measured struct {
	Value, StdDev float64
}

// NewMeasured makes a measured number. It returns a *BadStdDevError when
// stdDev is negative, infinite or NaN. The value is not checked here.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if badSD(stdDev) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// Exact makes a measured number with standard deviation 0.
func Exact(value float64) Measured { return Measured{Value: value} }

func badSD(s float64) bool { return math.IsNaN(s) || math.IsInf(s, 0) || s < 0 }

// WarningNearLimit is the only kind of warning.
const WarningNearLimit = "near_limit"

// Warning names the input that is near a limit or a seam.
type Warning struct{ Kind, Input string }

// String shows the warning as "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a result with an uncertainty. When the output is unavailable,
// Value keeps the plain result, StdDev is NaN and Err explains why.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
	Err           error
}

// String shows "value +/- std_dev", then the warning or the error when there is one.
func (u Uncertain) String() string {
	s := fmt.Sprintf("%g +/- %g", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	if u.Err != nil {
		s += " (" + u.Err.Error() + ")"
	}
	return s
}

// Propagated is the result of a propagate call: the output and the complete
// gradient, also for exact inputs.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// Range limits an input. Use math.Inf for a side that has no limit.
type Range struct {
	Min, Max             float64
	MinStrict, MaxStrict bool
}

// Unlimited is a range without limits.
func Unlimited() Range { return Range{Min: math.Inf(-1), Max: math.Inf(1)} }

func (r Range) outside(x float64) bool {
	return x < r.Min || (r.MinStrict && x <= r.Min) || x > r.Max || (r.MaxStrict && x >= r.Max)
}

// Seam is a place where the formula changes branch. Near is true when the input
// is within two standard deviations of it. Step is the runtime jump of the
// output across the seam.
type Seam struct {
	Input string
	Near  bool
	Step  float64
}

// Probe is what a function says about a point.
type Probe struct {
	// Grad holds the partial derivatives, one for each input.
	Grad []float64
	// Seams lists the seams of the formula at this point.
	Seams []Seam
	// SideGrad gives the complete gradient when the near seams (in the order of
	// Seams, only those with Near) are on the sides chosen by sides (false or true).
	SideGrad func(sides []bool) []float64
	// Corner names an input near a corner that has no jump; it gives a warning only.
	Corner string
}

// Call holds the inputs of one shared propagation.
type Call struct {
	Plain  float64     // the plain result
	X, SD  []float64   // values and standard deviations
	Corr   [][]float64 // nil means the identity
	Names  []string
	Ranges []Range // nil or one for each input
	// Promise asks for a finite gradient also for an exact input.
	Promise bool
}

const maxNearSeams = 16

// jumpFactor is the largest step, relative to u, that is still a warning.
const jumpFactor = 0.01

func checkCorrelation(r [][]float64, n int) error {
	if len(r) != n {
		return &LengthMismatchError{Name: "corr", Expected: n, Found: len(r)}
	}
	for i := range r {
		if len(r[i]) != n {
			return &LengthMismatchError{Name: "corr", Expected: n, Found: len(r[i])}
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return &BadCorrelationError{"has a diagonal other than 1"}
		}
		for j := 0; j < i; j++ {
			if math.IsNaN(r[i][j]) || r[i][j] != r[j][i] {
				return &BadCorrelationError{"is not symmetric"}
			}
		}
	}
	const tol = 1e-12
	low := make([][]float64, n)
	for i := range low {
		low[i] = make([]float64, n)
	}
	piv := make([]float64, n)
	for j := 0; j < n; j++ {
		pj := r[j][j]
		for k := 0; k < j; k++ {
			pj -= low[j][k] * low[j][k] * piv[k]
		}
		if pj < -tol {
			return &BadCorrelationError{"is not positive semidefinite"}
		}
		if pj >= tol {
			piv[j] = pj
		}
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= low[i][k] * low[j][k] * piv[k]
			}
			if piv[j] <= 0 {
				if math.Abs(s) > 1e-9 {
					return &BadCorrelationError{"is not positive semidefinite"}
				}
			} else {
				low[i][j] = s / piv[j]
			}
		}
	}
	return nil
}

// standardDeviation evaluates the direct sum first, then scales only if it overflowed.
func standardDeviation(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range u {
		if u[i] <= 0 {
			continue
		}
		for j := range u {
			if u[j] > 0 && r[i][j] != 0 {
				v += g[i] * g[j] * u[i] * u[j] * r[i][j]
			}
		}
	}
	if !math.IsInf(v, 0) && !math.IsNaN(v) {
		return math.Sqrt(math.Max(v, 0))
	}
	m := 0.0
	for i := range u {
		p := g[i] * u[i]
		if math.IsInf(p, 0) || math.IsNaN(p) {
			return math.Inf(1)
		}
		m = math.Max(m, math.Abs(p))
	}
	if m == 0 {
		return 0
	}
	s := 0.0
	for i := range u {
		if u[i] <= 0 {
			continue
		}
		for j := range u {
			if u[j] > 0 && r[i][j] != 0 {
				s += (g[i] * u[i] / m) * (g[j] * u[j] / m) * r[i][j]
			}
		}
	}
	if math.IsInf(s, 0) || math.IsNaN(s) {
		return math.Inf(1)
	}
	return m * math.Sqrt(math.Max(s, 0))
}

func unavailable(plain float64, reason string, w *Warning, n int) Propagated {
	g := make([]float64, n)
	for i := range g {
		g[i] = math.NaN()
	}
	return Propagated{
		Output:   Uncertain{Value: plain, StdDev: math.NaN(), Warning: w, Err: &UnavailableError{reason}},
		Gradient: g,
	}
}

func gradOK(g, u []float64, promise bool) (string, bool) {
	for i := range u {
		if (u[i] > 0 || promise) && (i >= len(g) || math.IsNaN(g[i]) || math.IsInf(g[i], 0)) {
			return fmt.Sprint("input ", i), false
		}
	}
	return "", true
}

func nameOf(c *Call, i int) string {
	if i < len(c.Names) {
		return c.Names[i]
	}
	return fmt.Sprint("x", i)
}

// validate checks lengths, std_dev values, ranges and the correlation matrix,
// and returns the matrix in use (the identity when none is given).
func validate(c *Call) ([][]float64, error) {
	n := len(c.X)
	if len(c.SD) != n {
		return nil, &LengthMismatchError{Name: "std_dev", Expected: n, Found: len(c.SD)}
	}
	for i, s := range c.SD {
		if badSD(s) {
			return nil, &BadStdDevError{Input: nameOf(c, i)}
		}
	}
	if c.Ranges != nil && len(c.Ranges) != n {
		return nil, &LengthMismatchError{Name: "ranges", Expected: n, Found: len(c.Ranges)}
	}
	for i, rg := range c.Ranges {
		if rg.outside(c.X[i]) {
			return nil, &InvalidInputError{Name: nameOf(c, i), Reason: "outside its range"}
		}
	}
	if c.Corr != nil {
		if err := checkCorrelation(c.Corr, n); err != nil {
			return nil, err
		}
		return c.Corr, nil
	}
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	return r, nil
}

// rangeWarning names the first input whose 2 sigma interval leaves its range.
func rangeWarning(c *Call) *Warning {
	for i, rg := range c.Ranges {
		lo, hi := c.X[i]-2*c.SD[i], c.X[i]+2*c.SD[i]
		if c.SD[i] > 0 && (lo < rg.Min || (rg.MinStrict && lo <= rg.Min) || hi > rg.Max || (rg.MaxStrict && hi >= rg.Max)) {
			return &Warning{Kind: WarningNearLimit, Input: nameOf(c, i)}
		}
	}
	return nil
}

// seamResult compares all side combinations of the near seams with complete
// gradients. It returns the selected gradient and the standard deviation u + s,
// or a reason when the output is unavailable.
func seamResult(c *Call, p Probe, r [][]float64, near []Seam, grad []float64, std float64) (selected []float64, sd float64, reason string) {
	if len(near) > maxNearSeams || p.SideGrad == nil {
		return nil, 0, "too many seams"
	}
	step := 0.0
	for _, s := range near {
		step += math.Abs(s.Step)
	}
	best, bestU := grad, std
	sides := make([]bool, len(near))
	for mask := 0; mask < 1<<len(near); mask++ {
		for k := range sides {
			sides[k] = mask>>k&1 == 1
		}
		g := p.SideGrad(sides)
		if why, ok := gradOK(g, c.SD, c.Promise); !ok {
			return nil, 0, why + " has no finite derivative at a seam"
		}
		if u := standardDeviation(g, c.SD, r); u > bestU {
			best, bestU = append([]float64(nil), g...), u
		}
	}
	if math.IsNaN(step) || step > jumpFactor*bestU {
		return nil, 0, "the output jumps at a seam"
	}
	total := bestU + step
	if bestU > 0 {
		scaled := make([]float64, len(best))
		for i := range best {
			scaled[i] = best[i] * total / bestU
		}
		best = scaled
	}
	return best, total, ""
}

// Propagate is the shared calculation of a call with one output. It returns an
// error for bad inputs (std_dev, correlation, range, lengths). An output that
// has no correct standard deviation is not an error here: its Err field is set,
// its StdDev is NaN, and Assemble decides whether the whole call fails.
func Propagate(c Call, probe func(x, u []float64, r [][]float64) Probe) (Propagated, error) {
	r, err := validate(&c)
	if err != nil {
		return Propagated{}, err
	}
	n := len(c.X)
	warn := rangeWarning(&c)
	p := probe(c.X, c.SD, r)
	if warn == nil && p.Corner != "" {
		warn = &Warning{Kind: WarningNearLimit, Input: p.Corner}
	}
	if why, ok := gradOK(p.Grad, c.SD, c.Promise); !ok {
		return unavailable(c.Plain, why+" has no finite derivative", warn, n), nil
	}
	grad := append([]float64(nil), p.Grad...)
	std := standardDeviation(grad, c.SD, r)

	var near []Seam
	for _, s := range p.Seams {
		if s.Near {
			near = append(near, s)
		}
	}
	if len(near) > 0 {
		if warn == nil {
			warn = &Warning{Kind: WarningNearLimit, Input: near[0].Input}
		}
		var why string
		if grad, std, why = seamResult(&c, p, r, near, grad, std); why != "" {
			return unavailable(c.Plain, why, warn, n), nil
		}
	}
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return unavailable(c.Plain, "the standard deviation is not finite", warn, n), nil
	}
	return Propagated{Output: Uncertain{Value: c.Plain, StdDev: std, Warning: warn}, Gradient: grad}, nil
}

// Assemble returns the outputs of a call with more than one output. An
// unavailable output stays in the list with NaN and its Err. When no output is
// available, it returns an *UnavailableError.
func Assemble(outs []Uncertain) ([]Uncertain, error) {
	for _, o := range outs {
		if o.Err == nil {
			return outs, nil
		}
	}
	return nil, &UnavailableError{"no output is available"}
}
