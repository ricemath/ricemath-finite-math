package finitemath

import (
	"errors"
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/finite-math/internal/fixture"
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
	tab, err := fixture.Read("testdata/fixtures/finite.tsv")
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
	rust := repoDir(t, "src")
	source, err := fs.ReadFile(rust, "lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	// Generated number forms follow their plain functions in separate binding tasks.
	generated := map[string]bool{}
	files, err := fs.ReadDir(rust, "generated")
	if err != nil {
		t.Fatal(err)
	}
	for _, file := range files {
		if file.IsDir() || !strings.HasSuffix(file.Name(), ".rs") {
			continue
		}
		forms, err := fs.ReadFile(rust, "generated/"+file.Name())
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range regexp.MustCompile(`(?m)^pub fn (\w+)[<(]`).FindAllStringSubmatch(string(forms), -1) {
			generated[match[1]] = true
		}
	}
	names := map[string]bool{}
	for _, match := range regexp.MustCompile(`(?s)pub use \w+::([^;]+);`).FindAllStringSubmatch(string(source), -1) {
		for _, item := range strings.Split(strings.Trim(match[1], "{} \n\t"), ",") {
			name := strings.TrimSpace(item)
			if name == "" || name[0] < 'a' || name[0] > 'z' || generated[name] {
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

// pendingGo lists each Rust function with uncertain numbers (`_u` and `_propagate`) that Go does not
// have yet. The Go row for uncertain numbers empties it.
var pendingGo = []string{
	"annuity_pv_u",
	"annuity_pv_propagate",
	"annuity_fv_u",
	"annuity_fv_propagate",
	"growing_annuity_pv_u",
	"growing_annuity_pv_propagate",
	"perpetuity_u",
	"perpetuity_propagate",
	"growing_perpetuity_u",
	"growing_perpetuity_propagate",
	"sinking_fund_payment_u",
	"sinking_fund_payment_propagate",
	"simple_interest_u",
	"simple_interest_propagate",
	"compound_amount_u",
	"compound_amount_propagate",
	"continuous_amount_u",
	"continuous_amount_propagate",
	"effective_rate_u",
	"effective_rate_propagate",
	"nominal_rate_u",
	"nominal_rate_propagate",
	"time_to_multiple_u",
	"time_to_multiple_propagate",
	"nper_u",
	"nper_propagate",
	"rate_u",
	"rate_propagate",
	"fv_u",
	"fv_propagate",
	"pv_u",
	"pv_propagate",
	"pmt_u",
	"pmt_propagate",
	"ipmt_u",
	"ipmt_propagate",
	"ppmt_u",
	"ppmt_propagate",
}

func TestPendingGoMatchesRust(t *testing.T) {
	rust := map[string]bool{}
	for _, file := range []string{"annuity_u.rs", "finance_u.rs"} {
		source, err := fs.ReadFile(repoDir(t, "src"), file)
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range regexp.MustCompile(`(?m)^pub fn (\w+)<`).FindAllStringSubmatch(string(source), -1) {
			rust[match[1]] = true
		}
	}
	pending := map[string]bool{}
	for _, name := range pendingGo {
		pending[name] = true
		if !rust[name] {
			t.Errorf("pendingGo name %s is no longer in Rust", name)
		}
		if goFunctions[name] != nil {
			t.Errorf("pendingGo name %s has a Go function: remove it from the list", name)
		}
	}
	for name := range rust {
		if goFunctions[name] == nil && !pending[name] {
			t.Errorf("no Go function for Rust %s", name)
		}
	}
}
