package finitemath

import (
	"errors"
	"testing"
)

// A closedForm names one fixture, the row count from the Rust tests, the f64 and
// f32 error counts, and the call that maps fixture args in spec order.
type closedForm[T Float] struct {
	name string
	rows int
	errs [2]int
	call func([]T, *When) ([]T, error)
}

func scalar[T Float](y T, err error) ([]T, error) { return []T{y}, err }

func u32arg[T Float](v T) uint32 { return intArg(float64(v)) }

func closedFormItems[T Float]() []closedForm[T] {
	return []closedForm[T]{
		{"simple_interest", 26, [2]int{2, 2}, func(a []T, _ *When) ([]T, error) { return scalar(SimpleInterest(a[0], a[1], a[2])) }},
		{"compound_amount", 99, [2]int{3, 7}, func(a []T, _ *When) ([]T, error) { return scalar(CompoundAmount(a[0], a[1], u32arg(a[2]), a[3])) }},
		{"continuous_amount", 22, [2]int{2, 3}, func(a []T, _ *When) ([]T, error) { return scalar(ContinuousAmount(a[0], a[1], a[2])) }},
		{"effective_rate", 40, [2]int{2, 2}, func(a []T, _ *When) ([]T, error) { return scalar(EffectiveRate(a[0], u32arg(a[1]))) }},
		{"nominal_rate", 37, [2]int{2, 2}, func(a []T, _ *When) ([]T, error) { return scalar(NominalRate(a[0], u32arg(a[1]))) }},
		{"time_to_multiple", 23, [2]int{3, 3}, func(a []T, _ *When) ([]T, error) { return scalar(TimeToMultiple(a[0], a[1])) }},
		{"annuity_pv", 39, [2]int{3, 3}, func(a []T, w *When) ([]T, error) { return scalar(AnnuityPv(a[0], a[1], a[2], whenArg(w))) }},
		{"annuity_fv", 39, [2]int{3, 5}, func(a []T, w *When) ([]T, error) { return scalar(AnnuityFv(a[0], a[1], a[2], whenArg(w))) }},
		{"growing_annuity_pv", 20, [2]int{2, 2}, func(a []T, _ *When) ([]T, error) { return scalar(GrowingAnnuityPv(a[0], a[1], a[2], a[3])) }},
		{"perpetuity", 31, [2]int{5, 5}, func(a []T, w *When) ([]T, error) { return scalar(Perpetuity(a[0], a[1], whenArg(w))) }},
		{"growing_perpetuity", 26, [2]int{3, 3}, func(a []T, _ *When) ([]T, error) { return scalar(GrowingPerpetuity(a[0], a[1], a[2])) }},
		{"sinking_fund_payment", 32, [2]int{2, 2}, func(a []T, w *When) ([]T, error) { return scalar(SinkingFundPayment(a[0], a[1], a[2], whenArg(w))) }},
		{"straight_line", 26, [2]int{3, 3}, func(a []T, _ *When) ([]T, error) { return scalar(StraightLine(a[0], a[1], u32arg(a[2]))) }},
		{"declining_balance", 25, [2]int{5, 5}, func(a []T, _ *When) ([]T, error) {
			return scalar(DecliningBalance(a[0], a[1], u32arg(a[2]), u32arg(a[3])))
		}},
		{"double_declining_balance", 25, [2]int{5, 5}, func(a []T, _ *When) ([]T, error) {
			return scalar(DoubleDecliningBalance(a[0], a[1], u32arg(a[2]), u32arg(a[3])))
		}},
		{"sum_of_years_digits", 27, [2]int{5, 5}, func(a []T, _ *When) ([]T, error) {
			return scalar(SumOfYearsDigits(a[0], a[1], u32arg(a[2]), u32arg(a[3])))
		}},
	}
}

// prec 0 is f64 and prec 1 is f32, selecting the error count of that Rust test.
func checkClosedForms[T Float](t *testing.T, prec int) {
	t.Helper()
	zeroSalvage := 0
	for _, it := range closedFormItems[T]() {
		r := replay(t, it.name, it.call)
		if r.rows != it.rows || r.errors != it.errs[prec] {
			t.Errorf("%s: rows %d errors %d, want %d and %d", it.name, r.rows, r.errors, it.rows, it.errs[prec])
		}
		if it.name != "declining_balance" {
			continue
		}
		for index := range r.values {
			v := &r.values[index]
			if v.row.args[1] == 0 {
				zeroSalvage++
			}
		}
	}
	if zeroSalvage == 0 {
		t.Error("declining_balance: no zero-salvage value row")
	}
}

func TestClosedFormsReplayF64(t *testing.T) { checkClosedForms[float64](t, 0) }

func TestClosedFormsReplayF32(t *testing.T) { checkClosedForms[float32](t, 1) }

func TestClosedFormsCountBounds(t *testing.T) {
	// Closed forms require positive counts; the shared range check also supports zero.
	for _, lo := range []uint32{0, 1} {
		if err := checkCount("period", lo, lo, 3); err != nil {
			t.Fatal(err)
		}
		wantInvalid(t, checkCount("period", 4, lo, 3), "period", "is outside its range")
	}
	wantInvalid(t, checkCount("period", 0, 1, 3), "period", "is outside its range")
}

func TestTimeToMultipleRateBelowMinusOne(t *testing.T) {
	assertRateBelow[float64](t)
	assertRateBelow[float32](t)
}

func assertRateBelow[T Float](t *testing.T) {
	t.Helper()
	_, err := TimeToMultiple(T(-2), T(2))
	want := checkRate("rate", T(-2))
	var got, src *InvalidInputError
	if !errors.As(err, &got) || !errors.As(want, &src) || got.Name != "rate" || got.Reason != src.Reason {
		t.Fatalf("%T: got %v, want %v", T(0), err, want)
	}
}
