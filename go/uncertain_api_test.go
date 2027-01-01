package finitemath

import (
	"errors"
	"math"
	"testing"
)

type ucase struct {
	name  string
	x     []float64
	plain func(x []float64) (float64, error)
	u     func(m []Measured) (Uncertain, error)
	prop  func(x, sd []float64, corr [][]float64) (Propagated, error)
	bad   []float64 // inputs that the plain call rejects
	// rate is the index of an input with a corner at 0, or -1
	rate int
}

func ucases() []ucase { //nolint:funlen // one table row per scoped function
	w := WhenEnd
	return []ucase{
		{
			"AnnuityPv",
			[]float64{0.05, 10, 100},
			func(x []float64) (float64, error) { return AnnuityPv(x[0], x[1], x[2], w) },
			func(m []Measured) (Uncertain, error) { return AnnuityPvU(m[0], m[1], m[2], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return AnnuityPvPropagate(x, s, c, w) },
			[]float64{-1, 10, 100},
			0,
		},
		{
			"AnnuityFv",
			[]float64{0.05, 10, 100},
			func(x []float64) (float64, error) { return AnnuityFv(x[0], x[1], x[2], WhenBegin) },
			func(m []Measured) (Uncertain, error) { return AnnuityFvU(m[0], m[1], m[2], WhenBegin) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return AnnuityFvPropagate(x, s, c, WhenBegin) },
			[]float64{0.05, -1, 100},
			0,
		},
		{
			"GrowingAnnuityPv",
			[]float64{0.07, 0.02, 10, 100},
			func(x []float64) (float64, error) { return GrowingAnnuityPv(x[0], x[1], x[2], x[3]) },
			func(m []Measured) (Uncertain, error) { return GrowingAnnuityPvU(m[0], m[1], m[2], m[3]) },
			GrowingAnnuityPvPropagate,
			[]float64{-1, 0.02, 10, 100},
			-1,
		},
		{
			"Perpetuity",
			[]float64{0.05, 100},
			func(x []float64) (float64, error) { return Perpetuity(x[0], x[1], w) },
			func(m []Measured) (Uncertain, error) { return PerpetuityU(m[0], m[1], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return PerpetuityPropagate(x, s, c, w) },
			[]float64{-1, 100},
			-1,
		},
		{
			"GrowingPerpetuity",
			[]float64{0.07, 0.02, 100},
			func(x []float64) (float64, error) { return GrowingPerpetuity(x[0], x[1], x[2]) },
			func(m []Measured) (Uncertain, error) { return GrowingPerpetuityU(m[0], m[1], m[2]) },
			GrowingPerpetuityPropagate,
			[]float64{-1, 0.02, 100},
			-1,
		},
		{
			"SinkingFundPayment",
			[]float64{0.05, 10, 1000},
			func(x []float64) (float64, error) { return SinkingFundPayment(x[0], x[1], x[2], w) },
			func(m []Measured) (Uncertain, error) { return SinkingFundPaymentU(m[0], m[1], m[2], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) {
				return SinkingFundPaymentPropagate(x, s, c, w)
			},
			[]float64{-1, 10, 1000},
			0,
		},
		{
			"BalanceAfter",
			[]float64{0.05, 1000},
			func(x []float64) (float64, error) { return BalanceAfter(x[0], 12, x[1], 5) },
			func(m []Measured) (Uncertain, error) { return BalanceAfterU(m[0], 12, m[1], 5) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return BalanceAfterPropagate(x, s, c, 12, 5) },
			[]float64{-1, 1000},
			0,
		},
		{
			"TotalInterest",
			[]float64{0.05, 1000},
			func(x []float64) (float64, error) { return TotalInterest(x[0], 12, x[1]) },
			func(m []Measured) (Uncertain, error) { return TotalInterestU(m[0], 12, m[1]) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return TotalInterestPropagate(x, s, c, 12) },
			[]float64{-1, 1000},
			0,
		},
		{
			"TotalPaid",
			[]float64{0.05, 1000},
			func(x []float64) (float64, error) { return TotalPaid(x[0], 12, x[1]) },
			func(m []Measured) (Uncertain, error) { return TotalPaidU(m[0], 12, m[1]) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return TotalPaidPropagate(x, s, c, 12) },
			[]float64{-1, 1000},
			0,
		},
		{
			"StraightLine",
			[]float64{1000, 100},
			func(x []float64) (float64, error) { return StraightLine(x[0], x[1], 5) },
			func(m []Measured) (Uncertain, error) { return StraightLineU(m[0], m[1], 5) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return StraightLinePropagate(x, s, c, 5) },
			[]float64{-1, 100},
			-1,
		},
		{
			"DecliningBalance",
			[]float64{1000, 100},
			func(x []float64) (float64, error) { return DecliningBalance(x[0], x[1], 5, 2) },
			func(m []Measured) (Uncertain, error) { return DecliningBalanceU(m[0], m[1], 5, 2) },
			func(x, s []float64, c [][]float64) (Propagated, error) {
				return DecliningBalancePropagate(x, s, c, 5, 2)
			},
			[]float64{-1, 100},
			-1,
		},
		{
			"DoubleDecliningBalance",
			[]float64{1000, 100},
			func(x []float64) (float64, error) { return DoubleDecliningBalance(x[0], x[1], 5, 2) },
			func(m []Measured) (Uncertain, error) { return DoubleDecliningBalanceU(m[0], m[1], 5, 2) },
			func(x, s []float64, c [][]float64) (Propagated, error) {
				return DoubleDecliningBalancePropagate(x, s, c, 5, 2)
			},
			[]float64{-1, 100},
			-1,
		},
		{
			"SumOfYearsDigits",
			[]float64{1000, 100},
			func(x []float64) (float64, error) { return SumOfYearsDigits(x[0], x[1], 5, 2) },
			func(m []Measured) (Uncertain, error) { return SumOfYearsDigitsU(m[0], m[1], 5, 2) },
			func(x, s []float64, c [][]float64) (Propagated, error) {
				return SumOfYearsDigitsPropagate(x, s, c, 5, 2)
			},
			[]float64{-1, 100},
			-1,
		},
		{
			"SimpleInterest",
			[]float64{1000, 0.05, 2},
			func(x []float64) (float64, error) { return SimpleInterest(x[0], x[1], x[2]) },
			func(m []Measured) (Uncertain, error) { return SimpleInterestU(m[0], m[1], m[2]) },
			SimpleInterestPropagate,
			[]float64{1000, 0.05, -1},
			-1,
		},
		{
			"CompoundAmount",
			[]float64{1000, 0.05, 2},
			func(x []float64) (float64, error) { return CompoundAmount(x[0], x[1], 12, x[2]) },
			func(m []Measured) (Uncertain, error) { return CompoundAmountU(m[0], m[1], 12, m[2]) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return CompoundAmountPropagate(x, s, c, 12) },
			[]float64{1000, 0.05, -1},
			-1,
		},
		{
			"ContinuousAmount",
			[]float64{1000, 0.05, 2},
			func(x []float64) (float64, error) { return ContinuousAmount(x[0], x[1], x[2]) },
			func(m []Measured) (Uncertain, error) { return ContinuousAmountU(m[0], m[1], m[2]) },
			ContinuousAmountPropagate,
			[]float64{1000, 0.05, -1},
			-1,
		},
		{
			"EffectiveRate",
			[]float64{0.05},
			func(x []float64) (float64, error) { return EffectiveRate(x[0], 12) },
			func(m []Measured) (Uncertain, error) { return EffectiveRateU(m[0], 12) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return EffectiveRatePropagate(x, s, c, 12) },
			[]float64{-13},
			-1,
		},
		{
			"NominalRate",
			[]float64{0.05},
			func(x []float64) (float64, error) { return NominalRate(x[0], 12) },
			func(m []Measured) (Uncertain, error) { return NominalRateU(m[0], 12) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return NominalRatePropagate(x, s, c, 12) },
			[]float64{-2},
			-1,
		},
		{
			"TimeToMultiple",
			[]float64{0.07, 2},
			func(x []float64) (float64, error) { return TimeToMultiple(x[0], x[1]) },
			func(m []Measured) (Uncertain, error) { return TimeToMultipleU(m[0], m[1]) },
			TimeToMultiplePropagate,
			[]float64{0.07, -2},
			-1,
		},
		{
			"Nper",
			[]float64{0.05, -100, 500, 0},
			func(x []float64) (float64, error) { return Nper(x[0], x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return NperU(m[0], m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return NperPropagate(x, s, c, w) },
			[]float64{-1, -100, 500, 0},
			-1,
		},
		{
			"Rate",
			[]float64{10, -100, 700, 0},
			func(x []float64) (float64, error) { return Rate(x[0], x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return RateU(m[0], m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return RatePropagate(x, s, c, w) },
			[]float64{-1, -100, 700, 0},
			-1,
		},
		{
			"Fv",
			[]float64{0.05, 10, -100, -50},
			func(x []float64) (float64, error) { return Fv(x[0], x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return FvU(m[0], m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return FvPropagate(x, s, c, w) },
			[]float64{-1, 10, -100, -50},
			0,
		},
		{
			"Pv",
			[]float64{0.05, 10, -100, 50},
			func(x []float64) (float64, error) { return Pv(x[0], x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return PvU(m[0], m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return PvPropagate(x, s, c, w) },
			[]float64{-1, 10, -100, 50},
			0,
		},
		{
			"Pmt",
			[]float64{0.05, 10, 1000, 0},
			func(x []float64) (float64, error) { return Pmt(x[0], x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return PmtU(m[0], m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return PmtPropagate(x, s, c, w) },
			[]float64{-1, 10, 1000, 0},
			0,
		},
		{
			"Ipmt",
			[]float64{0.05, 10, 1000, 0},
			func(x []float64) (float64, error) { return Ipmt(x[0], 3, x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return IpmtU(m[0], 3, m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return IpmtPropagate(x, s, c, 3, w) },
			[]float64{-1, 10, 1000, 0},
			0,
		},
		{
			"Ppmt",
			[]float64{0.05, 10, 1000, 0},
			func(x []float64) (float64, error) { return Ppmt(x[0], 3, x[1], x[2], x[3], w) },
			func(m []Measured) (Uncertain, error) { return PpmtU(m[0], 3, m[1], m[2], m[3], w) },
			func(x, s []float64, c [][]float64) (Propagated, error) { return PpmtPropagate(x, s, c, 3, w) },
			[]float64{-1, 10, 1000, 0},
			0,
		},
	}
}

func measured(x, sd []float64) []Measured {
	m := make([]Measured, len(x))
	for i := range x {
		m[i] = Measured{x[i], sd[i]}
	}
	return m
}

// Nominal bits and native gradients: the value has the bits of the plain call,
// and the gradient matches central differences of the plain call.
func TestUncertainNominalBitsAndGradients(t *testing.T) {
	for _, c := range ucases() {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatalf("%s plain: %v", c.name, err)
		}
		zero := make([]float64, len(c.x))
		u, err := c.u(measured(c.x, zero))
		if err != nil || math.Float64bits(u.Value) != math.Float64bits(want) || u.StdDev != 0 || u.Warning != nil {
			t.Fatalf("%s U exact: %v %v", c.name, u, err)
		}
		p, err := c.prop(c.x, zero, nil)
		if err != nil || len(p.Gradient) != len(c.x) || math.Float64bits(p.Output.Value) != math.Float64bits(want) {
			t.Fatalf("%s Propagate: %v %v", c.name, p, err)
		}
		for i := range c.x {
			h := 1e-6 * math.Max(1, math.Abs(c.x[i]))
			a, b := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
			a[i] += h
			b[i] -= h
			fa, ea := c.plain(a)
			fb, eb := c.plain(b)
			if ea != nil || eb != nil {
				continue
			}
			num := (fa - fb) / (2 * h)
			if math.Abs(p.Gradient[i]-num) > 1e-4*math.Max(1, math.Abs(num)) {
				t.Errorf("%s gradient %d: %g, central difference %g", c.name, i, p.Gradient[i], num)
			}
		}
		sd := make([]float64, len(c.x))
		sd[len(sd)-1] = 0.01
		u, err = c.u(measured(c.x, sd))
		if err != nil || u.StdDev < 0 || math.IsNaN(u.StdDev) {
			t.Fatalf("%s U with sd: %v %v", c.name, u, err)
		}
	}
}

// Rust error parity: the plain error comes back, errors.As finds it, and a bad
// std_dev, correlation or length is reported with its own type.
func TestUncertainErrors(t *testing.T) {
	for _, c := range ucases() {
		_, want := c.plain(c.bad)
		if want == nil {
			t.Fatalf("%s: bad inputs %v are accepted", c.name, c.bad)
		}
		zero := make([]float64, len(c.bad))
		if _, err := c.u(measured(c.bad, zero)); err == nil || err.Error() != want.Error() {
			t.Errorf("%s U: %v, want %v", c.name, err, want)
		}
		if _, err := c.prop(c.bad, zero, nil); err == nil || err.Error() != want.Error() {
			t.Errorf("%s Propagate: %v, want %v", c.name, err, want)
		}
		var ie *InvalidInputError
		if _, err := c.prop(c.bad, zero, nil); errors.As(want, &ie) && !errors.As(err, &ie) {
			t.Errorf("%s: errors.As does not find InvalidInputError in %v", c.name, err)
		}
		n := len(c.x)
		sd := make([]float64, n)
		sd[0] = -1
		var bs *BadStdDevError
		if _, err := c.prop(c.x, sd, nil); !errors.As(err, &bs) {
			t.Errorf("%s negative std_dev: %v", c.name, err)
		}
		var lm *LengthMismatchError
		if _, err := c.prop(c.x[:n-1], sd[:n-1], nil); !errors.As(err, &lm) {
			t.Errorf("%s short slice: %v", c.name, err)
		}
		bad := make([][]float64, n)
		for i := range bad {
			bad[i] = make([]float64, n)
			bad[i][i] = 1
		}
		if n > 1 {
			bad[0][1] = 0.5
			var bc *BadCorrelationError
			if _, err := c.prop(c.x, make([]float64, n), bad); !errors.As(err, &bc) {
				t.Errorf("%s asymmetric matrix: %v", c.name, err)
			}
		}
	}
}

// Rust warning parity: a rate within 2 standard deviations of the corner gives
// the near_limit warning with a nil error and a finite standard deviation.
func TestUncertainWarnings(t *testing.T) {
	for _, c := range ucases() {
		if c.rate < 0 {
			continue
		}
		x := append([]float64(nil), c.x...)
		x[0] = 0.001
		if _, err := c.plain(x); err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		sd := make([]float64, len(x))
		sd[0] = 0.01
		p, err := c.prop(x, sd, nil)
		if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != WarningNearLimit || p.Output.Warning.Input != "rate" ||
			math.IsNaN(p.Output.StdDev) || len(p.Gradient) != len(x) {
			t.Errorf("%s near rate 0: %v %v", c.name, p.Output, err)
		}
	}
	// A salvage close to cost, and an input within 2 sd of its limit.
	u, err := StraightLineU(Measured{1000, 10}, Measured{995, 10}, 5)
	if err != nil || u.Warning == nil || u.Warning.Input != "salvage" {
		t.Errorf("salvage near cost: %v %v", u, err)
	}
	u, err = AnnuityPvU(Measured{0.05, 0.01}, Measured{0.01, 0.02}, Exact(100), WhenEnd)
	if err != nil || u.Warning == nil || u.Warning.Input != "nper" {
		t.Errorf("nper near 0: %v %v", u, err)
	}
	u, err = DoubleDecliningBalanceU(Measured{1000, 5}, Measured{100, 5}, 5, 2)
	if err != nil || math.IsNaN(u.StdDev) {
		t.Errorf("double declining: %v %v", u, err)
	}
}

// Rust unavailable output parity: no output gives NaN and an ErrUnavailable error.
func TestUncertainUnavailable(t *testing.T) {
	cases := map[string]func() (Uncertain, error){
		"declining salvage 0": func() (Uncertain, error) {
			return DecliningBalanceU(Exact(1000), Measured{0, 1}, 5, 2)
		},
		"time to multiple pole": func() (Uncertain, error) {
			return TimeToMultipleU(Measured{0.001, 0.01}, Exact(2))
		},
		"nper pole": func() (Uncertain, error) {
			return NperU(Measured{0.05, 0}, Measured{-30, 5}, Measured{500, 0}, Measured{0, 0}, WhenEnd)
		},
	}
	for name, f := range cases {
		u, err := f()
		if !errors.Is(err, ErrUnavailable) || !math.IsNaN(u.StdDev) || !errors.Is(u.Err, ErrUnavailable) {
			t.Errorf("%s: %v %v", name, u, err)
		}
	}
	// An exact input with a promised gradient is also unavailable when it has none.
	p, err := DecliningBalancePropagate([]float64{1000, 0}, []float64{0, 0}, nil, 5, 2)
	if !errors.Is(err, ErrUnavailable) || !math.IsNaN(p.Gradient[1]) {
		t.Errorf("propagate salvage 0: %v %v", p, err)
	}
	// Salvage 0 with an exact salvage is fine in U.
	if u, err := DecliningBalanceU(Measured{1000, 5}, Exact(0), 5, 2); err != nil || math.IsNaN(u.StdDev) {
		t.Errorf("exact salvage 0: %v %v", u, err)
	}
}

func TestUncertaintyVarianceOverflowDoesNotBecomeZero(t *testing.T) {
	p, err := SimpleInterestPropagate([]float64{1e200, 1e-200, 1}, []float64{0, 0, 1}, nil)
	if err != nil || p.Output.StdDev != 1 {
		t.Fatalf("zero-deviation overflow case: result=%+v err=%v", p, err)
	}
	corr := [][]float64{{1, 0, 0}, {0, 1, -0.5}, {0, -0.5, 1}}
	p, err = SimpleInterestPropagate([]float64{1e200, 1, 1}, []float64{0, 1, 1}, corr)
	if err != nil || math.Abs(p.Output.StdDev/1e200-1) > 1e-15 {
		t.Fatalf("correlated overflow case: result=%+v err=%v", p, err)
	}
	p, err = SimpleInterestPropagate([]float64{100, 0.05, 2}, []float64{1, 0.01, 0}, nil)
	if err != nil || math.Abs(p.Output.StdDev-math.Sqrt(5.21)) > 1e-15 {
		t.Fatalf("ordinary case: result=%+v err=%v", p, err)
	}
}
