//go:build cgo

package finitemathcgo

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"sync"
	"testing"

	fm "github.com/ricemath/ricemath-finite-math-rust/go"
	"github.com/ricemath/ricemath-finite-math-rust/go/internal/fixture"
)

// Given an invalid rate, when Fv calls C, then the Go error retains its field.
func TestInvalidRate(t *testing.T) {
	_, err := Fv(-2, 12, -100, 0, fm.WhenEnd)
	var invalid *fm.InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "rate" || invalid.Reason == "" {
		t.Fatalf("error: %v", err)
	}
}

type backend struct {
	Fv                      func(rate float64, nper float64, pmt float64, pv float64, when fm.When) (float64, error)
	Pv                      func(rate float64, nper float64, pmt float64, fv float64, when fm.When) (float64, error)
	Pmt                     func(rate float64, nper float64, pv float64, fv float64, when fm.When) (float64, error)
	Nper                    func(rate float64, pmt float64, pv float64, fv float64, when fm.When) (float64, error)
	Rate                    func(nper float64, pmt float64, pv float64, fv float64, when fm.When) (float64, error)
	Ipmt                    func(rate float64, per uint32, nper float64, pv float64, fv float64, when fm.When) (float64, error)
	Ppmt                    func(rate float64, per uint32, nper float64, pv float64, fv float64, when fm.When) (float64, error)
	SimpleInterest          func(principal float64, rate float64, time float64) (float64, error)
	CompoundAmount          func(principal float64, annual_rate float64, periods_per_year uint32, years float64) (float64, error)
	ContinuousAmount        func(principal float64, annual_rate float64, years float64) (float64, error)
	EffectiveRate           func(nominal_rate float64, periods_per_year uint32) (float64, error)
	NominalRate             func(effective_rate float64, periods_per_year uint32) (float64, error)
	TimeToMultiple          func(rate float64, multiple float64) (float64, error)
	AnnuityPv               func(rate float64, nper float64, payment float64, when fm.When) (float64, error)
	AnnuityFv               func(rate float64, nper float64, payment float64, when fm.When) (float64, error)
	GrowingAnnuityPv        func(rate float64, growth float64, nper float64, payment float64) (float64, error)
	Perpetuity              func(rate float64, payment float64, when fm.When) (float64, error)
	GrowingPerpetuity       func(rate float64, growth float64, payment float64) (float64, error)
	SinkingFundPayment      func(rate float64, nper float64, future_value float64, when fm.When) (float64, error)
	StraightLine            func(cost float64, salvage float64, life uint32) (float64, error)
	DecliningBalance        func(cost float64, salvage float64, life uint32, period uint32) (float64, error)
	DoubleDecliningBalance  func(cost float64, salvage float64, life uint32, period uint32) (float64, error)
	SumOfYearsDigits        func(cost float64, salvage float64, life uint32, period uint32) (float64, error)
	BalanceAfter            func(rate float64, nper uint32, principal float64, k uint32) (float64, error)
	TotalInterest           func(rate float64, nper uint32, principal float64) (float64, error)
	TotalPaid               func(rate float64, nper uint32, principal float64) (float64, error)
	Npv                     func(rate float64, values []float64) (float64, error)
	Irr                     func(values []float64) (float64, error)
	Mirr                    func(values []float64, finance_rate float64, reinvest_rate float64) (float64, error)
	Add                     func(rows int, cols int, a []float64, b []float64, out []float64) error
	Multiply                func(m int, k int, p int, a []float64, b []float64, out []float64) error
	Power                   func(n int, a []float64, e uint32, out []float64, work []float64) error
	Determinant             func(n int, a []float64, work []float64) (float64, error)
	Solve                   func(n int, a []float64, b []float64, x []float64, work []float64) error
	Inverse                 func(n int, a []float64, out []float64, work []float64) error
	IsRowStochastic         func(n int, p []float64, tol float64) (bool, error)
	DistributionAfter       func(n int, p []float64, start []float64, steps uint32, out []float64, work []float64) error
	StationaryDistribution  func(n int, p []float64, out []float64, work []float64) error
	FundamentalMatrix       func(t int, q []float64, out []float64, work []float64) error
	ExpectedSteps           func(t int, q []float64, out []float64, work []float64) error
	AbsorptionProbabilities func(t int, a int, q []float64, r []float64, out []float64, work []float64) error
	Schedule                func(rate float64, nper uint32, principal float64) ([]fm.Period[float64], error)
}

var implementations = []backend{
	{
		Fv:                      fm.Fv[float64],
		Pv:                      fm.Pv[float64],
		Pmt:                     fm.Pmt[float64],
		Nper:                    fm.Nper[float64],
		Rate:                    fm.Rate[float64],
		Ipmt:                    fm.Ipmt[float64],
		Ppmt:                    fm.Ppmt[float64],
		SimpleInterest:          fm.SimpleInterest[float64],
		CompoundAmount:          fm.CompoundAmount[float64],
		ContinuousAmount:        fm.ContinuousAmount[float64],
		EffectiveRate:           fm.EffectiveRate[float64],
		NominalRate:             fm.NominalRate[float64],
		TimeToMultiple:          fm.TimeToMultiple[float64],
		AnnuityPv:               fm.AnnuityPv[float64],
		AnnuityFv:               fm.AnnuityFv[float64],
		GrowingAnnuityPv:        fm.GrowingAnnuityPv[float64],
		Perpetuity:              fm.Perpetuity[float64],
		GrowingPerpetuity:       fm.GrowingPerpetuity[float64],
		SinkingFundPayment:      fm.SinkingFundPayment[float64],
		StraightLine:            fm.StraightLine[float64],
		DecliningBalance:        fm.DecliningBalance[float64],
		DoubleDecliningBalance:  fm.DoubleDecliningBalance[float64],
		SumOfYearsDigits:        fm.SumOfYearsDigits[float64],
		BalanceAfter:            fm.BalanceAfter[float64],
		TotalInterest:           fm.TotalInterest[float64],
		TotalPaid:               fm.TotalPaid[float64],
		Npv:                     fm.Npv[float64],
		Irr:                     fm.Irr[float64],
		Mirr:                    fm.Mirr[float64],
		Add:                     fm.Add[float64],
		Multiply:                fm.Multiply[float64],
		Power:                   fm.Power[float64],
		Determinant:             fm.Determinant[float64],
		Solve:                   fm.Solve[float64],
		Inverse:                 fm.Inverse[float64],
		IsRowStochastic:         fm.IsRowStochastic[float64],
		DistributionAfter:       fm.DistributionAfter[float64],
		StationaryDistribution:  fm.StationaryDistribution[float64],
		FundamentalMatrix:       fm.FundamentalMatrix[float64],
		ExpectedSteps:           fm.ExpectedSteps[float64],
		AbsorptionProbabilities: fm.AbsorptionProbabilities[float64],
		Schedule:                pureSchedule,
	},
	{
		Fv:                      Fv,
		Pv:                      Pv,
		Pmt:                     Pmt,
		Nper:                    Nper,
		Rate:                    Rate,
		Ipmt:                    Ipmt,
		Ppmt:                    Ppmt,
		SimpleInterest:          SimpleInterest,
		CompoundAmount:          CompoundAmount,
		ContinuousAmount:        ContinuousAmount,
		EffectiveRate:           EffectiveRate,
		NominalRate:             NominalRate,
		TimeToMultiple:          TimeToMultiple,
		AnnuityPv:               AnnuityPv,
		AnnuityFv:               AnnuityFv,
		GrowingAnnuityPv:        GrowingAnnuityPv,
		Perpetuity:              Perpetuity,
		GrowingPerpetuity:       GrowingPerpetuity,
		SinkingFundPayment:      SinkingFundPayment,
		StraightLine:            StraightLine,
		DecliningBalance:        DecliningBalance,
		DoubleDecliningBalance:  DoubleDecliningBalance,
		SumOfYearsDigits:        SumOfYearsDigits,
		BalanceAfter:            BalanceAfter,
		TotalInterest:           TotalInterest,
		TotalPaid:               TotalPaid,
		Npv:                     Npv,
		Irr:                     Irr,
		Mirr:                    Mirr,
		Add:                     Add,
		Multiply:                Multiply,
		Power:                   Power,
		Determinant:             Determinant,
		Solve:                   Solve,
		Inverse:                 Inverse,
		IsRowStochastic:         IsRowStochastic,
		DistributionAfter:       DistributionAfter,
		StationaryDistribution:  StationaryDistribution,
		FundamentalMatrix:       FundamentalMatrix,
		ExpectedSteps:           ExpectedSteps,
		AbsorptionProbabilities: AbsorptionProbabilities,
		Schedule:                Schedule,
	},
}

func pureSchedule(rate float64, n uint32, principal float64) ([]fm.Period[float64], error) {
	s, err := fm.NewSchedule(rate, n, principal)
	if err != nil {
		return nil, err
	}
	out := make([]fm.Period[float64], 0, n)
	for p := range s.All() {
		out = append(out, p)
	}
	return out, nil
}
func scalar(v float64, err error) ([]float64, error)  { return []float64{v}, err }
func u32arg(v float64) uint32                         { return uint32(v) }
func intArg(v float64) uint32                         { return uint32(v) }
func sizeArg(v float64) int                           { return int(v) }
func whenArg(w *fm.When) fm.When                      { return *w }
func split(a []float64, n int) ([]float64, []float64) { n = min(n, len(a)); return a[:n], a[n:] }

func call(api backend, name string, a []float64, w *fm.When) ([]float64, error) {
	switch name {
	case "simple_interest":
		return scalar(api.SimpleInterest(a[0], a[1], a[2]))
	case "compound_amount":
		return scalar(api.CompoundAmount(a[0], a[1], u32arg(a[2]), a[3]))
	case "continuous_amount":
		return scalar(api.ContinuousAmount(a[0], a[1], a[2]))
	case "effective_rate":
		return scalar(api.EffectiveRate(a[0], u32arg(a[1])))
	case "nominal_rate":
		return scalar(api.NominalRate(a[0], u32arg(a[1])))
	case "time_to_multiple":
		return scalar(api.TimeToMultiple(a[0], a[1]))
	case "annuity_pv":
		return scalar(api.AnnuityPv(a[0], a[1], a[2], whenArg(w)))
	case "annuity_fv":
		return scalar(api.AnnuityFv(a[0], a[1], a[2], whenArg(w)))
	case "growing_annuity_pv":
		return scalar(api.GrowingAnnuityPv(a[0], a[1], a[2], a[3]))
	case "perpetuity":
		return scalar(api.Perpetuity(a[0], a[1], whenArg(w)))
	case "growing_perpetuity":
		return scalar(api.GrowingPerpetuity(a[0], a[1], a[2]))
	case "sinking_fund_payment":
		return scalar(api.SinkingFundPayment(a[0], a[1], a[2], whenArg(w)))
	case "straight_line":
		return scalar(api.StraightLine(a[0], a[1], u32arg(a[2])))
	case "declining_balance":
		return scalar(api.DecliningBalance(a[0], a[1], u32arg(a[2]), u32arg(a[3])))

	case "double_declining_balance":
		return scalar(api.DoubleDecliningBalance(a[0], a[1], u32arg(a[2]), u32arg(a[3])))

	case "sum_of_years_digits":
		return scalar(api.SumOfYearsDigits(a[0], a[1], u32arg(a[2]), u32arg(a[3])))

	case "add":
		r, c := sizeArg(float64(a[0])), sizeArg(float64(a[1]))
		x, y := split(a[2:], r*c)
		out := make([]float64, r*c)
		return out, api.Add(r, c, x, y, out)

	case "multiply":
		m, k, p := sizeArg(float64(a[0])), sizeArg(float64(a[1])), sizeArg(float64(a[2]))
		x, y := split(a[3:], m*k)
		out := make([]float64, m*p)
		return out, api.Multiply(m, k, p, x, y, out)

	case "power":
		n := sizeArg(float64(a[0]))
		out, work := make([]float64, n*n), make([]float64, 2*n*n)
		return out, api.Power(n, a[2:], intArg(float64(a[1])), out, work)

	case "determinant":
		n := sizeArg(float64(a[0]))
		d, err := api.Determinant(n, a[1:], make([]float64, n*n))
		return []float64{d}, err

	case "solve":
		n := sizeArg(float64(a[0]))
		x, y := split(a[1:], n*n)
		out := make([]float64, n)
		return out, api.Solve(n, x, y, out, make([]float64, n*n))

	case "inverse":
		n := sizeArg(float64(a[0]))
		out := make([]float64, n*n)
		return out, api.Inverse(n, a[1:], out, make([]float64, n*n))

	case "is_row_stochastic":
		b, err := api.IsRowStochastic(sizeArg(float64(a[0])), a[2:], a[1])
		v := float64(0)
		if b {
			v = 1
		}
		return []float64{v}, err

	case "distribution_after":
		n := sizeArg(float64(a[0]))
		p, start := split(a[2:], n*n)
		out := make([]float64, n)
		return out, api.DistributionAfter(n, p, start, intArg(float64(a[1])), out, make([]float64, n))

	case "stationary_distribution":
		n := sizeArg(float64(a[0]))
		out := make([]float64, n)
		return out, api.StationaryDistribution(n, a[1:], out, make([]float64, 2*n*n+n))

	case "fundamental_matrix":
		n := sizeArg(float64(a[0]))
		out := make([]float64, n*n)
		return out, api.FundamentalMatrix(n, a[1:], out, make([]float64, 2*n*n))

	case "expected_steps":
		n := sizeArg(float64(a[0]))
		out := make([]float64, n)
		return out, api.ExpectedSteps(n, a[1:], out, make([]float64, 2*n*n+n))

	case "absorption_probabilities":
		n, m := sizeArg(float64(a[0])), sizeArg(float64(a[1]))
		q, r := split(a[2:], n*n)
		out := make([]float64, n*m)
		return out, api.AbsorptionProbabilities(n, m, q, r, out, make([]float64, 3*n*n))

	case "balance_after":
		return scalar(api.BalanceAfter(a[0], u32arg(a[1]), a[2], u32arg(a[3])))

	case "total_interest":
		return scalar(api.TotalInterest(a[0], u32arg(a[1]), a[2]))

	case "total_paid":
		return scalar(api.TotalPaid(a[0], u32arg(a[1]), a[2]))

	case "fv":
		return scalar(api.Fv(a[0], a[1], a[2], a[3], whenArg(w)))
	case "pv":
		return scalar(api.Pv(a[0], a[1], a[2], a[3], whenArg(w)))
	case "pmt":
		return scalar(api.Pmt(a[0], a[1], a[2], a[3], whenArg(w)))
	case "nper":
		return scalar(api.Nper(a[0], a[1], a[2], a[3], whenArg(w)))
	case "rate":
		return scalar(api.Rate(a[0], a[1], a[2], a[3], whenArg(w)))
	case "ipmt":
		return scalar(api.Ipmt(a[0], u32arg(a[1]), a[2], a[3], a[4], whenArg(w)))
	case "ppmt":
		return scalar(api.Ppmt(a[0], u32arg(a[1]), a[2], a[3], a[4], whenArg(w)))
	case "npv":
		return scalar(api.Npv(a[0], a[1:]))
	case "irr":
		return scalar(api.Irr(a))
	case "mirr":
		return scalar(api.Mirr(a[2:], a[0], a[1]))
	case "schedule":
		periods, err := api.Schedule(a[0], u32arg(a[1]), a[2])
		if err != nil {
			return nil, err
		}
		p := periods[int(a[3])-1]
		return []float64{p.Payment, p.Interest, p.Principal, p.Balance}, nil
	default:
		return nil, fmt.Errorf("unmapped function %s", name)
	}
}

func tag(err error) string {
	var invalid *fm.InvalidInputError
	var length *fm.LengthMismatchError
	switch {
	case err == nil:
		return ""
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &length):
		return "LengthMismatch:" + length.Name
	case errors.Is(err, fm.ErrSingular):
		return "Singular"
	case errors.Is(err, fm.ErrNoValue):
		return "NoValue"
	case errors.Is(err, fm.ErrNoSolution):
		return "NoSolution"
	default:
		return err.Error()
	}
}

// Given every generated row, when both backends run, then error tags or values
// agree within twice the fixture bound. Matrix results have equal bits.
func TestFixtureAgreement(t *testing.T) {
	tab, err := fixture.Read("../../tests/fixtures/finite.tsv")
	if err != nil {
		t.Fatal(err)
	}
	equal, valid := 0, 0
	seen := map[string]bool{}
	for _, r := range tab.Rows {
		seen[r[0]] = true
		t.Run(r[0]+"/"+r[1], func(t *testing.T) {
			a, err := fixture.Floats(r[3])
			if err != nil {
				t.Fatal(err)
			}
			w := fm.WhenEnd
			if r[2] == "begin" {
				w = fm.WhenBegin
			}
			x, ex := call(implementations[0], r[0], a, &w)
			y, ey := call(implementations[1], r[0], a, &w)
			if tag(ex) != tag(ey) {
				t.Fatalf("Go %v; C %v", ex, ey)
			}
			if strings.HasPrefix(r[4], "err:") {
				if tag(ey) != strings.TrimPrefix(r[4], "err:") {
					t.Fatalf("want %s, got %v", r[4], ey)
				}
				return
			}
			if ex != nil {
				t.Fatal(ex)
			}
			if len(x) != len(y) {
				t.Fatalf("lengths %d vs %d", len(x), len(y))
			}
			scale, err := fixture.Floats(r[5])
			if err != nil {
				t.Fatal(err)
			}
			k, _, err := fixture.Float(r[6])
			if err != nil {
				t.Fatal(err)
			}
			same := true
			for i := range x {
				unit := scale[0]
				if len(scale) > 1 {
					unit = scale[i]
				}
				if math.IsNaN(y[i]) || math.IsInf(y[i], 0) || math.Abs(x[i]-y[i]) > 2*k*0x1p-52*unit {
					t.Errorf("element %d: Go %g C %g", i, x[i], y[i])
				}
				same = same && math.Float64bits(x[i]) == math.Float64bits(y[i])
			}
			valid++
			if same {
				equal++
			}
			if strings.Contains(" add multiply power determinant solve inverse ", " "+r[0]+" ") && !same {
				t.Error("matrix bits differ")
			}
		})
	}
	if len(seen) != 42 {
		t.Fatalf("covered %d functions", len(seen))
	}
	t.Logf("equal-bit rows: %d/%d successful rows; total rows: %d", equal, valid, len(tab.Rows))
}

// Given concurrent errors and invalid buffers, when wrappers run, then details
// remain per call and invalid lengths are rejected before C reads memory.
func TestBoundaryErrors(t *testing.T) {
	var wg sync.WaitGroup
	for range 16 {
		wg.Add(1)
		go func() { defer wg.Done(); TestInvalidRate(t) }()
	}
	wg.Wait()
	err := Add(2, 2, []float64{1}, make([]float64, 4), make([]float64, 4))
	var length *fm.LengthMismatchError
	if !errors.As(err, &length) || length.Name != "a" || length.Expected != 4 || length.Found != 1 {
		t.Fatalf("length: %v", err)
	}
	for _, n := range []int{-1, 0, int(^uint(0) >> 1)} {
		if err := Inverse(n, nil, nil, nil); !errors.Is(err, fm.ErrInvalidInput) {
			t.Errorf("dimension %d: %v", n, err)
		}
	}
	for _, f := range []func([]float64) (float64, error){Irr, func(v []float64) (float64, error) { return Npv(0, v) }, func(v []float64) (float64, error) { return Mirr(v, 0, 0) }} {
		if _, err := f(nil); !errors.Is(err, fm.ErrInvalidInput) {
			t.Errorf("empty: %v", err)
		}
	}
}

func benchmarkIrr(b *testing.B, f func([]float64) (float64, error)) {
	values := make([]float64, 24)
	values[0] = -1000
	for i := 1; i < len(values); i++ {
		values[i] = 100
	}
	b.ResetTimer()
	for range b.N {
		if _, err := f(values); err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkSolve(b *testing.B, f func(int, []float64, []float64, []float64, []float64) error) {
	a, rhs, x, work := make([]float64, 64), make([]float64, 8), make([]float64, 8), make([]float64, 64)
	for i := range 8 {
		rhs[i] = float64(i + 1)
		for j := range 8 {
			a[i*8+j] = 1
		}
		a[i*8+i] = 10
	}
	b.ResetTimer()
	for range b.N {
		if err := f(8, a, rhs, x, work); err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkFv(b *testing.B, f func(float64, float64, float64, float64, fm.When) (float64, error)) {
	for range b.N {
		if _, err := f(0.05/12, 120, -100, 0, fm.WhenEnd); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkIrrGo(b *testing.B)    { benchmarkIrr(b, fm.Irr[float64]) }
func BenchmarkIrrCgo(b *testing.B)   { benchmarkIrr(b, Irr) }
func BenchmarkSolveGo(b *testing.B)  { benchmarkSolve(b, fm.Solve[float64]) }
func BenchmarkSolveCgo(b *testing.B) { benchmarkSolve(b, Solve) }
func BenchmarkFvGo(b *testing.B)     { benchmarkFv(b, fm.Fv[float64]) }
func BenchmarkFvCgo(b *testing.B)    { benchmarkFv(b, Fv) }
