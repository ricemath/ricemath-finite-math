//go:build cgo

package finitemathcgo

import (
	"errors"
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

func choose[F any](native, pure F, useCgo bool) F {
	if useCgo {
		return native
	}
	return pure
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
func split(a []float64, n int) ([]float64, []float64) { n = min(n, len(a)); return a[:n], a[n:] }

type replay func(bool, []float64, *fm.When) ([]float64, error)

func scalarReplay(f func(bool, []float64, *fm.When) (float64, error)) replay {
	return func(c bool, a []float64, w *fm.When) ([]float64, error) { return scalar(f(c, a, w)) }
}

var replays = map[string]replay{
	"simple_interest": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(SimpleInterest, fm.SimpleInterest[float64], useCgo)(a[0], a[1], a[2]))
	},
	"compound_amount": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(CompoundAmount, fm.CompoundAmount[float64], useCgo)(a[0], a[1], uint32(a[2]), a[3]))
	},
	"continuous_amount": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(ContinuousAmount, fm.ContinuousAmount[float64], useCgo)(a[0], a[1], a[2]))
	},
	"effective_rate": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(EffectiveRate, fm.EffectiveRate[float64], useCgo)(a[0], uint32(a[1])))
	},
	"nominal_rate": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(NominalRate, fm.NominalRate[float64], useCgo)(a[0], uint32(a[1])))
	},
	"time_to_multiple": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(TimeToMultiple, fm.TimeToMultiple[float64], useCgo)(a[0], a[1]))
	},
	"annuity_pv": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(AnnuityPv, fm.AnnuityPv[float64], useCgo)(a[0], a[1], a[2], *w))
	},
	"annuity_fv": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(AnnuityFv, fm.AnnuityFv[float64], useCgo)(a[0], a[1], a[2], *w))
	},
	"growing_annuity_pv": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(GrowingAnnuityPv, fm.GrowingAnnuityPv[float64], useCgo)(a[0], a[1], a[2], a[3]))
	},
	"perpetuity": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Perpetuity, fm.Perpetuity[float64], useCgo)(a[0], a[1], *w))
	},
	"growing_perpetuity": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(GrowingPerpetuity, fm.GrowingPerpetuity[float64], useCgo)(a[0], a[1], a[2]))
	},
	"sinking_fund_payment": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(SinkingFundPayment, fm.SinkingFundPayment[float64], useCgo)(a[0], a[1], a[2], *w))
	},
	"straight_line": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(StraightLine, fm.StraightLine[float64], useCgo)(a[0], a[1], uint32(a[2])))
	},
	"declining_balance": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(DecliningBalance, fm.DecliningBalance[float64], useCgo)(a[0], a[1], uint32(a[2]), uint32(a[3])))
	},
	"double_declining_balance": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(DoubleDecliningBalance, fm.DoubleDecliningBalance[float64], useCgo)(a[0], a[1], uint32(a[2]), uint32(a[3])))
	},
	"sum_of_years_digits": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(SumOfYearsDigits, fm.SumOfYearsDigits[float64], useCgo)(a[0], a[1], uint32(a[2]), uint32(a[3])))
	},
	"add": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		r, c := int(a[0]), int(a[1])
		x, y := split(a[2:], r*c)
		out := make([]float64, r*c)
		return out, choose(Add, fm.Add[float64], useCgo)(r, c, x, y, out)
	},
	"multiply": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		m, k, p := int(a[0]), int(a[1]), int(a[2])
		x, y := split(a[3:], m*k)
		out := make([]float64, m*p)
		return out, choose(Multiply, fm.Multiply[float64], useCgo)(m, k, p, x, y, out)
	},
	"power": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		out, work := make([]float64, n*n), make([]float64, 2*n*n)
		return out, choose(Power, fm.Power[float64], useCgo)(n, a[2:], uint32(a[1]), out, work)
	},
	"determinant": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		d, err := choose(Determinant, fm.Determinant[float64], useCgo)(n, a[1:], make([]float64, n*n))
		return []float64{d}, err
	},
	"solve": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		x, y := split(a[1:], n*n)
		out := make([]float64, n)
		return out, choose(Solve, fm.Solve[float64], useCgo)(n, x, y, out, make([]float64, n*n))
	},
	"inverse": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		out := make([]float64, n*n)
		return out, choose(Inverse, fm.Inverse[float64], useCgo)(n, a[1:], out, make([]float64, n*n))
	},
	"is_row_stochastic": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		b, err := choose(IsRowStochastic, fm.IsRowStochastic[float64], useCgo)(int(a[0]), a[2:], a[1])
		v := float64(0)
		if b {
			v = 1
		}
		return []float64{v}, err
	},
	"distribution_after": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		p, start := split(a[2:], n*n)
		out := make([]float64, n)
		return out, choose(DistributionAfter, fm.DistributionAfter[float64], useCgo)(n, p, start, uint32(a[1]), out, make([]float64, n))
	},
	"stationary_distribution": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		out := make([]float64, n)
		return out, choose(StationaryDistribution, fm.StationaryDistribution[float64], useCgo)(n, a[1:], out, make([]float64, 2*n*n+n))
	},
	"fundamental_matrix": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		out := make([]float64, n*n)
		return out, choose(FundamentalMatrix, fm.FundamentalMatrix[float64], useCgo)(n, a[1:], out, make([]float64, 2*n*n))
	},
	"expected_steps": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n := int(a[0])
		out := make([]float64, n)
		return out, choose(ExpectedSteps, fm.ExpectedSteps[float64], useCgo)(n, a[1:], out, make([]float64, 2*n*n+n))
	},
	"absorption_probabilities": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		n, m := int(a[0]), int(a[1])
		q, r := split(a[2:], n*n)
		out := make([]float64, n*m)
		return out, choose(AbsorptionProbabilities, fm.AbsorptionProbabilities[float64], useCgo)(n, m, q, r, out, make([]float64, 3*n*n))
	},
	"balance_after": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(BalanceAfter, fm.BalanceAfter[float64], useCgo)(a[0], uint32(a[1]), a[2], uint32(a[3])))
	},
	"total_interest": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(TotalInterest, fm.TotalInterest[float64], useCgo)(a[0], uint32(a[1]), a[2]))
	},
	"total_paid": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(TotalPaid, fm.TotalPaid[float64], useCgo)(a[0], uint32(a[1]), a[2]))
	},
	"fv": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Fv, fm.Fv[float64], useCgo)(a[0], a[1], a[2], a[3], *w))
	},
	"pv": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Pv, fm.Pv[float64], useCgo)(a[0], a[1], a[2], a[3], *w))
	},
	"pmt": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Pmt, fm.Pmt[float64], useCgo)(a[0], a[1], a[2], a[3], *w))
	},
	"nper": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Nper, fm.Nper[float64], useCgo)(a[0], a[1], a[2], a[3], *w))
	},
	"rate": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Rate, fm.Rate[float64], useCgo)(a[0], a[1], a[2], a[3], *w))
	},
	"ipmt": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Ipmt, fm.Ipmt[float64], useCgo)(a[0], uint32(a[1]), a[2], a[3], a[4], *w))
	},
	"ppmt": func(useCgo bool, a []float64, w *fm.When) ([]float64, error) {
		return scalar(choose(Ppmt, fm.Ppmt[float64], useCgo)(a[0], uint32(a[1]), a[2], a[3], a[4], *w))
	},
	"npv": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(Npv, fm.Npv[float64], useCgo)(a[0], a[1:]))
	},
	"irr": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(Irr, fm.Irr[float64], useCgo)(a))
	},
	"mirr": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		return scalar(choose(Mirr, fm.Mirr[float64], useCgo)(a[2:], a[0], a[1]))
	},
	"schedule": func(useCgo bool, a []float64, _ *fm.When) ([]float64, error) {
		periods, err := choose(Schedule, pureSchedule, useCgo)(a[0], uint32(a[1]), a[2])
		if err != nil {
			return nil, err
		}
		p := periods[int(a[3])-1]
		return []float64{p.Payment, p.Interest, p.Principal, p.Balance}, nil
	},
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
		if replays[r[0]] == nil {
			t.Fatalf("unmapped function %s", r[0])
		}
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
			x, ex := replays[r[0]](false, a, &w)
			y, ey := replays[r[0]](true, a, &w)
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
			same := compareValues(t, x, y, scale, k)
			valid++
			if same {
				equal++
			}
			matrix := map[string]bool{"add": true, "multiply": true, "power": true, "determinant": true, "solve": true, "inverse": true}
			if matrix[r[0]] && !same {
				t.Error("matrix bits differ")
			}
		})
	}
	if len(seen) != 42 {
		t.Fatalf("covered %d functions", len(seen))
	}
	t.Logf("equal-bit rows: %d/%d successful rows; total rows: %d", equal, valid, len(tab.Rows))
}

func compareValues(t *testing.T, x, y, scale []float64, k float64) bool {
	t.Helper()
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
	return same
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
