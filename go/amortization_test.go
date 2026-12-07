package finitemath

import (
	"errors"
	"math"
	"testing"
)

func checkAmortization[T Float](t *testing.T) {
	t.Helper()
	items := []closedForm[T]{
		{"schedule", 43, [2]int{3, 3}, func(a []T, _ *When) ([]T, error) {
			s, err := NewSchedule(a[0], u32arg(a[1]), a[2])
			if err != nil {
				return nil, err
			}
			var p Period[T]
			for range u32arg(a[3]) {
				p, _ = s.Next()
			}
			return []T{p.Payment, p.Interest, p.Principal, p.Balance}, nil
		}},
		{"balance_after", 48, [2]int{2, 2}, func(a []T, _ *When) ([]T, error) {
			return scalar(BalanceAfter(a[0], u32arg(a[1]), a[2], u32arg(a[3])))
		}},
		{"total_interest", 31, [2]int{1, 1}, func(a []T, _ *When) ([]T, error) {
			return scalar(TotalInterest(a[0], u32arg(a[1]), a[2]))
		}},
		{"total_paid", 31, [2]int{1, 1}, func(a []T, _ *When) ([]T, error) {
			return scalar(TotalPaid(a[0], u32arg(a[1]), a[2]))
		}},
	}
	for _, it := range items {
		r := replay(t, it.name, it.call)
		if r.rows != it.rows || r.errors != it.errs[0] {
			t.Errorf("%s: got %d rows, %d errors; want %d, %d", it.name, r.rows, r.errors, it.rows, it.errs[0])
		}
		for index := range r.values {
			v := &r.values[index]
			checkScheduleProperty[T](t, v, it.name)
		}
	}
}

func checkScheduleProperty[T Float](t *testing.T, v *replayValue, name string) {
	t.Helper()
	a := typedArgs[T](&v.row)
	n := u32arg(a[1])
	s, err := NewSchedule(a[0], n, a[2])
	if err != nil {
		t.Fatal(err)
	}
	other := *s
	var sum T
	var number uint32
	for p := range s.All() {
		number++
		q, ok := other.Next()
		if !ok || p != q || p.Number != number || s.Len() != int(n-number) {
			t.Fatalf("%s: iterator mismatch at %d", name, number)
		}
		sum += p.Principal
		if p.Number == n && p.Balance != 0 {
			t.Fatal("final balance is not zero")
		}
		if name == "balance_after" && p.Number == u32arg(a[3]) && float64(p.Balance) != v.y[0] {
			t.Fatal("BalanceAfter disagrees with schedule")
		}
	}
	if number != n || s.Len() != 0 {
		t.Fatal("wrong schedule length")
	}
	for range 2 {
		if _, ok := s.Next(); ok {
			t.Fatal("exhausted schedule returned a period")
		}
	}
	if name == "schedule" && u32arg(a[3]) == n {
		bound := v.row.k * float64(epsilon[T]()) * v.row.scaleAt(3)
		if math.Abs(float64(sum)-float64(a[2])) > bound {
			t.Fatalf("principal sum %v vs %v, bound %v", sum, a[2], bound)
		}
	}
}

func TestAmortizationReplayF64(t *testing.T) { checkAmortization[float64](t) }
func TestAmortizationReplayF32(t *testing.T) { checkAmortization[float32](t) }

func checkScheduleEdges[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		rate, principal T
		n               uint32
		name            string
	}{
		{0.01, 1000, 0, "nper"},
		{-1, 1000, 12, "rate"},
		{T(math.NaN()), 1000, 12, "rate"},
		{T(math.Inf(1)), 1000, 12, "rate"},
		{0.01, T(math.Inf(-1)), 12, "principal"},
	} {
		_, err := NewSchedule(c.rate, c.n, c.principal)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != c.name {
			t.Fatalf("got %v, want InvalidInput:%s", err, c.name)
		}
	}
	for _, principal := range []T{0, -1000, 1000} {
		for _, rate := range []T{-0.9, -1e-9, 0, 0.01, 0.5} {
			s, err := NewSchedule(rate, 12, principal)
			if err != nil || s.Len() != 12 {
				t.Fatalf("NewSchedule: %v", err)
			}
			for p := range s.All() {
				if p.Number == 3 {
					break
				}
			}
			if s.Len() != 9 {
				t.Fatal("All did not stop on break")
			}
			count := 0
			for range s.All() {
				count++
			}
			if count != 9 {
				t.Fatal("All did not resume")
			}
			for range s.All() {
				t.Fatal("All yielded after exhaustion")
			}
		}
	}
	// Extreme loans reject overflow before iteration begins.
	largest := T(math.MaxFloat32)
	if epsilon[T]() != T(0x1p-23) {
		f := math.MaxFloat64
		largest = T(f)
	}
	if _, err := NewSchedule(T(2), 1, largest/T(2)); !errors.Is(err, ErrNoValue) {
		t.Fatalf("payment overflow: %v", err)
	}
	if _, err := NewSchedule(T(0.5), 100, largest); err != nil {
		t.Fatal(err)
	}
	if _, err := NewSchedule(T(1.5), 100, largest); !errors.Is(err, ErrNoValue) {
		t.Fatalf("interest overflow: %v", err)
	}
}

func TestScheduleEdges(t *testing.T) {
	checkScheduleEdges[float64](t)
	checkScheduleEdges[float32](t)
}

func TestScheduleNoPeriodAllocations(t *testing.T) {
	s, err := NewSchedule(0.01, 12, 1000.0)
	if err != nil {
		t.Fatal(err)
	}
	if allocs := testing.AllocsPerRun(10, func() {
		s.completed = 0
		for range s.All() {
		}
	}); allocs != 0 {
		t.Fatalf("All allocated %v times", allocs)
	}
}

func TestAmortizationDocExamples(t *testing.T) {
	s, err := NewSchedule(0.0, 2, 100.0)
	if err != nil {
		t.Fatal(err)
	}
	var last Period[float64]
	for p := range s.All() {
		last = p
	}
	if last.Balance != 0 || last.Payment != 50 {
		t.Fatal(last)
	}
	b, err := BalanceAfter(0.0, 2, 100.0, 1)
	if err != nil || b != 50 {
		t.Fatalf("balance: %v, %v", b, err)
	}
	i, err := TotalInterest(0.0, 2, 100.0)
	if err != nil || i != 0 {
		t.Fatalf("interest: %v, %v", i, err)
	}
	p, err := TotalPaid(0.0, 2, 100.0)
	if err != nil || p != 100 {
		t.Fatalf("paid: %v, %v", p, err)
	}
}

func TestScheduleTwelvePayments(t *testing.T) {
	s, err := NewSchedule(0.01, 12, 1000.0)
	if err != nil {
		t.Fatal(err)
	}
	count := uint32(0)
	for p := range s.All() {
		count++
		if p.Number != count || (count == 12 && p.Balance != 0) {
			t.Fatal(p)
		}
	}
	if count != 12 {
		t.Fatalf("got %d payments", count)
	}
}
