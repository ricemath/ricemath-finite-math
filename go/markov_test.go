package finitemath

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-math-rust/go/internal/fixture"
)

func checkMarkovReplays[T Float](t *testing.T) {
	items := []struct {
		name        string
		count, errs int
		call        func([]T, *When) ([]T, error)
	}{
		{"is_row_stochastic", 30, 2, func(a []T, _ *When) ([]T, error) {
			b, err := IsRowStochastic(sizeArg(float64(a[0])), a[2:], a[1])
			v := T(0)
			if b {
				v = 1
			}
			return []T{v}, err
		}},
		{"distribution_after", 29, 2, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			p, start := split(a[2:], n*n)
			out := make([]T, n)
			return out, DistributionAfter(n, p, start, intArg(float64(a[1])), out, make([]T, n))
		}},
		{"stationary_distribution", 27, 3, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			out := make([]T, n)
			return out, StationaryDistribution(n, a[1:], out, make([]T, 2*n*n+n))
		}},
		{"fundamental_matrix", 26, 3, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			out := make([]T, n*n)
			return out, FundamentalMatrix(n, a[1:], out, make([]T, 2*n*n))
		}},
		{"expected_steps", 26, 3, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			out := make([]T, n)
			return out, ExpectedSteps(n, a[1:], out, make([]T, 2*n*n+n))
		}},
		{"absorption_probabilities", 26, 3, func(a []T, _ *When) ([]T, error) {
			n, m := sizeArg(float64(a[0])), sizeArg(float64(a[1]))
			q, r := split(a[2:], n*n)
			out := make([]T, n*m)
			return out, AbsorptionProbabilities(n, m, q, r, out, make([]T, 3*n*n))
		}},
	}
	for _, it := range items {
		r := replay(t, it.name, it.call)
		if r.rows != it.count || r.errors != it.errs {
			t.Errorf("%s: rows/errors %d/%d, want %d/%d", it.name, r.rows, r.errors, it.count, it.errs)
		}
	}
}

func TestStochasticDistributionStationaryFundamentalExpectedStepsAbsorptionFloat64(t *testing.T) {
	checkMarkovReplays[float64](t)
	checkMarkovEdges[float64](t)
}

func TestStochasticDistributionStationaryFundamentalExpectedStepsAbsorptionFloat32(t *testing.T) {
	checkMarkovReplays[float32](t)
	checkMarkovEdges[float32](t)
}

var goFunctions = map[string]any{
	"fv": Fv[float64], "pv": Pv[float64], "pmt": Pmt[float64], "nper": Nper[float64], "rate": Rate[float64],
	"ipmt": Ipmt[float64], "ppmt": Ppmt[float64], "npv": Npv[float64], "irr": Irr[float64], "mirr": Mirr[float64],
	"simple_interest": SimpleInterest[float64], "compound_amount": CompoundAmount[float64], "continuous_amount": ContinuousAmount[float64],
	"effective_rate": EffectiveRate[float64], "nominal_rate": NominalRate[float64], "time_to_multiple": TimeToMultiple[float64],
	"annuity_pv": AnnuityPv[float64], "annuity_fv": AnnuityFv[float64], "growing_annuity_pv": GrowingAnnuityPv[float64],
	"perpetuity": Perpetuity[float64], "growing_perpetuity": GrowingPerpetuity[float64], "sinking_fund_payment": SinkingFundPayment[float64],
	"schedule": NewSchedule[float64], "balance_after": BalanceAfter[float64], "total_interest": TotalInterest[float64], "total_paid": TotalPaid[float64],
	"straight_line": StraightLine[float64], "declining_balance": DecliningBalance[float64], "double_declining_balance": DoubleDecliningBalance[float64], "sum_of_years_digits": SumOfYearsDigits[float64],
	"add": Add[float64], "multiply": Multiply[float64], "power": Power[float64], "determinant": Determinant[float64], "solve": Solve[float64], "inverse": Inverse[float64],
	"is_row_stochastic": IsRowStochastic[float64], "distribution_after": DistributionAfter[float64], "stationary_distribution": StationaryDistribution[float64],
	"fundamental_matrix": FundamentalMatrix[float64], "expected_steps": ExpectedSteps[float64], "absorption_probabilities": AbsorptionProbabilities[float64],
}

func TestEveryFixtureFunctionHasAGoFunction(t *testing.T) {
	tab, err := fixture.Read("../tests/fixtures/finite.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range tab.Rows {
		if goFunctions[row[0]] == nil {
			t.Errorf("no Go function for %s", row[0])
		}
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	source, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	names := map[string]bool{}
	for _, match := range regexp.MustCompile(`(?s)pub use \w+::([^;]+);`).FindAllStringSubmatch(string(source), -1) {
		for _, item := range strings.Split(strings.Trim(match[1], "{} \n\t"), ",") {
			name := strings.TrimSpace(item)
			if name == "" || name[0] < 'a' || name[0] > 'z' {
				continue
			}
			names[name] = true
			if goFunctions[name] == nil {
				t.Errorf("no Go function for Rust %s", name)
			}
		}
	}
	if len(names) != 42 || len(goFunctions) != len(names) {
		t.Errorf("Rust/Go counts %d/%d, want 42", len(names), len(goFunctions))
	}
	for name := range goFunctions {
		if !names[name] {
			t.Errorf("no Rust function for %s", name)
		}
	}
}

func checkMarkovEdges[T Float](t *testing.T) {
	t.Helper()
	limit := float64(math.MaxFloat64)
	nan, huge := T(math.NaN()), T(limit)
	if epsilon[T]() == T(0x1p-23) {
		huge = T(math.MaxFloat32)
	}
	for _, n := range []int{-1, 0, int(^uint(0) >> 1)} {
		_, err := IsRowStochastic[T](n, nil, 0)
		for _, err := range []error{err, DistributionAfter[T](n, nil, nil, 0, nil, nil), StationaryDistribution[T](n, nil, nil, nil), FundamentalMatrix[T](n, nil, nil, nil), ExpectedSteps[T](n, nil, nil, nil), AbsorptionProbabilities[T](n, 1, nil, nil, nil, nil)} {
			if !errors.Is(err, ErrInvalidInput) {
				t.Errorf("dimension %d: %v", n, err)
			}
		}
	}
	_, badTol := IsRowStochastic(1, []T{1}, nan)
	for _, err := range []error{
		badTol,
		DistributionAfter(1, []T{1}, []T{nan}, 0, make([]T, 1), make([]T, 1)),
		StationaryDistribution(1, []T{nan}, make([]T, 1), make([]T, 3)),
		FundamentalMatrix(1, []T{nan}, make([]T, 1), make([]T, 2)),
		ExpectedSteps(1, []T{nan}, make([]T, 1), make([]T, 3)),
		AbsorptionProbabilities(1, 1, []T{0}, []T{nan}, make([]T, 1), make([]T, 3)),
	} {
		if !errors.Is(err, ErrInvalidInput) {
			t.Errorf("nonfinite input: %v", err)
		}
	}
	out := []T{nan}
	for _, err := range []error{
		DistributionAfter(1, []T{-1}, []T{2}, 0, out, []T{nan}),
		StationaryDistribution(1, []T{1}, out, []T{nan, nan, nan}),
		FundamentalMatrix(1, []T{0}, out, []T{nan, nan}),
		ExpectedSteps(1, []T{0}, out, []T{nan, nan, nan}),
		AbsorptionProbabilities(1, 1, []T{0}, []T{1}, out, []T{nan, nan, nan}),
	} {
		if err != nil {
			t.Errorf("dirty buffers: %v", err)
		}
	}
	if out[0] != 1 {
		t.Errorf("overwritten output: %v", out)
	}
	for _, err := range []error{
		DistributionAfter(1, []T{1}, []T{1}, 0, out, nil), StationaryDistribution(1, []T{1}, out, nil),
		FundamentalMatrix(1, []T{0}, out, nil), ExpectedSteps(1, []T{0}, out, nil), AbsorptionProbabilities(1, 1, []T{0}, []T{1}, out, nil),
	} {
		if !errors.Is(err, ErrLengthMismatch) {
			t.Errorf("short scratch: %v", err)
		}
	}
	for _, err := range []error{
		DistributionAfter(1, []T{huge}, []T{huge}, 1, out, make([]T, 1)),
		AbsorptionProbabilities(1, 1, []T{0.5}, []T{huge}, out, make([]T, 3)),
	} {
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("overflow: %v", err)
		}
	}
}
