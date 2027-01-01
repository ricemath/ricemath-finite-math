package finitemath

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// The standalone module cannot reach ../tests, so it replays a copy of the canonical table.
func TestWholeTaskCopyEqual(t *testing.T) {
	canon, err := os.ReadFile("../tests/fixtures/whole_task.tsv")
	if err != nil {
		t.Skip("canonical table not present (standalone module)")
	}
	cp, err := os.ReadFile("testdata/whole_task.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canon, cp) {
		t.Fatal("go/testdata/whole_task.tsv differs from tests/fixtures/whole_task.tsv")
	}
}

type wtRow []string

func (r wtRow) f(t *testing.T, i int) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(r[i], 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func (r wtRow) u(t *testing.T, i int) uint32 {
	t.Helper()
	v, err := strconv.ParseUint(r[i], 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return uint32(v)
}

func wtFixture(t *testing.T, kind string) []wtRow {
	t.Helper()
	data, err := os.ReadFile("testdata/whole_task.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var out []wtRow
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		if !strings.HasPrefix(line, "#") && f[0] == kind {
			out = append(out, f[1:])
		}
	}
	if len(out) == 0 {
		t.Fatalf("no rows of kind %s", kind)
	}
	return out
}

func wtClose(t *testing.T, got, want, tol float64, what string) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Max(math.Abs(want), 1e-300) {
		t.Fatalf("%s: got %v, want %v", what, got, want)
	}
}

// Given the reference rows, when LoanSummary runs, then each field matches.
func TestLoanSummaryReplay(t *testing.T) {
	for _, v := range wtFixture(t, "loan_summary") {
		s, err := LoanSummary(v.f(t, 0), v.f(t, 1), v.u(t, 2), v.u(t, 3), Date{2027, 1, 1})
		if err != nil {
			t.Fatal(err)
		}
		wtClose(t, s.Payment, v.f(t, 4), 1e-12, "payment")
		wtClose(t, s.TotalPaid, v.f(t, 5), 1e-12, "total_paid")
		if v.f(t, 6) > 0 {
			wtClose(t, s.TotalInterest, v.f(t, 6), 1e-9, "total_interest")
			wtClose(t, s.FirstInterest, v.f(t, 7), 1e-12, "first_interest")
		}
		wtClose(t, s.FirstPrincipal, v.f(t, 8), 1e-12, "first_principal")
	}
}

// Given a month-end start and weekly loans, when LoanSummary runs, then the dates follow the rule.
func TestLoanSummaryDates(t *testing.T) {
	s, err := LoanSummary(1200.0, 0.0, 12, 12, Date{2027, 1, 1})
	if err != nil || s.Payment != 100 || s.LastPayment != (Date{2027, 12, 1}) {
		t.Fatalf("got %+v %v", s, err)
	}
	s, err = LoanSummary(1200.0, 0.0, 12, 2, Date{2027, 1, 31})
	if err != nil || s.LastPayment != (Date{2027, 2, 28}) {
		t.Fatalf("got %+v %v", s, err)
	}
	s, err = LoanSummary(1200.0, 0.0, 52, 3, Date{2027, 12, 25})
	if err != nil || s.LastPayment != (Date{2028, 1, 8}) {
		t.Fatalf("got %+v %v", s, err)
	}
	if _, err = LoanSummary(1200.0, 0.0, 12, 12, Date{9999, 6, 1}); err == nil {
		t.Fatal("want NoValue after year 9999")
	}
}

// Given the reference rows, when LoanCompare runs, then payments and costs match.
func TestLoanCompareReplay(t *testing.T) {
	for _, v := range wtFixture(t, "loan_compare") {
		a := LoanTerms[float64]{v.f(t, 0), v.f(t, 1), v.u(t, 2), v.u(t, 3), v.f(t, 4)}
		b := LoanTerms[float64]{v.f(t, 5), v.f(t, 6), v.u(t, 7), v.u(t, 8), v.f(t, 9)}
		c, err := LoanCompare(a, b)
		if err != nil {
			t.Fatal(err)
		}
		wtClose(t, c.PaymentA, v.f(t, 10), 1e-12, "payment_a")
		wtClose(t, c.PaymentB, v.f(t, 11), 1e-12, "payment_b")
		wtClose(t, c.TotalCostA, v.f(t, 12), 1e-12, "cost_a")
		wtClose(t, c.TotalCostB, v.f(t, 13), 1e-12, "cost_b")
	}
	a := LoanTerms[float64]{1200, 0, 12, 12, 0}
	b := a
	b.Fees = 10
	if c, _ := LoanCompare(a, b); c.Cheaper != CheaperFirst {
		t.Fatal("first should be cheaper")
	}
	if c, _ := LoanCompare(b, a); c.Cheaper != CheaperSecond {
		t.Fatal("second should be cheaper")
	}
	if c, _ := LoanCompare(a, a); c.Cheaper != CheaperEqual {
		t.Fatal("equal expected")
	}
	b.Fees = -1
	if _, err := LoanCompare(a, b); !isInvalid(err) {
		t.Fatalf("want invalid fees, got %v", err)
	}
}

func isInvalid(err error) bool {
	var invalid *InvalidInputError
	return errors.As(err, &invalid)
}

// Given the reference rows, when ExtraPaymentEffect runs, then the counts and savings match.
func TestExtraPaymentEffectReplay(t *testing.T) {
	for _, v := range wtFixture(t, "extra_payment_effect") {
		e, err := ExtraPaymentEffect(v.f(t, 0), v.f(t, 1), v.u(t, 2), v.u(t, 3), v.f(t, 4))
		if err != nil {
			t.Fatal(err)
		}
		if e.PaymentsAfter != v.u(t, 5) {
			t.Fatalf("payments_after %d want %d", e.PaymentsAfter, v.u(t, 5))
		}
		wtClose(t, e.InterestSaved, v.f(t, 6), 1e-8, "interest_saved")
		wtClose(t, e.LastPaymentAmount, v.f(t, 7), 1e-7, "last")
	}
	e, err := ExtraPaymentEffect(1200.0, 0.0, 12, 12, 100.0)
	if err != nil || e.PaymentsAfter != 6 || e.PaymentsSaved != 6 {
		t.Fatalf("got %+v %v", e, err)
	}
	if _, err = ExtraPaymentEffect(1200.0, 0.0, 12, 12, -1.0); !isInvalid(err) {
		t.Fatalf("want invalid extra_payment, got %v", err)
	}
}

// Given the reference rows, when SavingsGoal runs, then the deposit and the start value match.
func TestSavingsGoalReplay(t *testing.T) {
	for _, v := range wtFixture(t, "savings_goal") {
		when := WhenEnd
		if v.u(t, 5) == 1 {
			when = WhenBegin
		}
		g, err := SavingsGoal(v.f(t, 0), v.f(t, 1), v.f(t, 2), v.u(t, 3), v.u(t, 4), when)
		if err != nil {
			t.Fatal(err)
		}
		wtClose(t, g.Deposit, v.f(t, 6), 1e-12, "deposit")
		wtClose(t, g.ValueOfStart, v.f(t, 9), 1e-12, "value_of_start")
		if g.ReachedWithoutDeposits != (v.u(t, 10) == 1) {
			t.Fatal("reached_without_deposits")
		}
		if math.Abs(v.f(t, 8)) > 1 {
			wtClose(t, g.InterestEarned, v.f(t, 8), 1e-9, "interest_earned")
		}
	}
	if _, err := SavingsGoal(0.0, 0.0, 1.0, 12, 12, WhenEnd); !isInvalid(err) {
		t.Fatalf("want invalid target, got %v", err)
	}
}

// Given an error code with an argument position, when the kind is read, then only the kind stays.
func TestErrorKind(t *testing.T) {
	if ErrorKind(513) != 1 || ErrorKind(0) != 0 {
		t.Fatal("kind")
	}
	want := []string{
		"ok", "invalid_input", "length_mismatch", "singular", "no_value",
		"no_solution", "null_pointer", "panic", "unknown_error",
	}
	for k, name := range want {
		if ErrorKindName(int32(k)) != name || ErrorKindName(int32(k)+256) != name {
			t.Fatalf("kind %d: %s", k, ErrorKindName(int32(k)))
		}
	}
	if ErrorKindName(99) != "unknown" {
		t.Fatal("unknown")
	}
}
