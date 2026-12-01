package finitemath

import (
	"math"
	"testing"
)

func TestFvPvPmtIpmtPpmt(t *testing.T) {
	t.Run("float64", func(t *testing.T) { checkTVM[float64](t, [6]int{726, 33, 726, 32, 721, 152}) })
	t.Run("float32", func(t *testing.T) { checkTVM[float32](t, [6]int{722, 65, 716, 40, 711, 152}) })
}

func checkTVM[T Float](t *testing.T, counts [6]int) {
	t.Helper()
	functions := []func(T, T, T, T, When) (T, error){Fv[T], Pv[T], Pmt[T]}
	inverses := []func([]T, T, When) (T, error){
		func(a []T, y T, w When) (T, error) { return Pv(a[0], a[1], a[2], y, w) },
		func(a []T, y T, w When) (T, error) { return Fv(a[0], a[1], a[2], y, w) },
		func(a []T, y T, w When) (T, error) { return Fv(a[0], a[1], y, a[2], w) },
	}
	for i, name := range []string{"fv", "pv", "pmt"} {
		r := replay[T](t, name, func(a []T, w *When) ([]T, error) {
			y, err := functions[i](a[0], a[1], a[2], a[3], whenArg(w))
			return []T{y}, err
		})
		if r.rows != counts[2*i] || r.errors != counts[2*i+1] {
			t.Fatalf("%s counts: %d/%d", name, r.rows, r.errors)
		}
		checked := 0
		for _, v := range r.values {
			if v.row.pTol == nil {
				continue
			}
			back, err := inverses[i](typedArgs[T](v.row), T(v.y[0]), whenArg(v.row.when))
			if err != nil || !isFinite(back) || math.Abs(float64(back)-v.row.args[3]) > *v.row.pTol {
				t.Errorf("%s case %d P: %v, %v", name, v.row.caseID, back, err)
			}
			checked++
		}
		if checked == 0 {
			t.Fatal("no inverse checks")
		}
	}
	checkParts[T](t)
}

func checkParts[T Float](t *testing.T) {
	t.Helper()
	var reports [2]report
	for i, f := range []func(T, uint32, T, T, T, When) (T, error){Ipmt[T], Ppmt[T]} {
		reports[i] = replay[T](t, []string{"ipmt", "ppmt"}[i], func(a []T, w *When) ([]T, error) {
			y, err := f(a[0], intArg(float64(a[1])), a[2], a[3], a[4], whenArg(w))
			return []T{y}, err
		})
		if reports[i].rows != 68 || reports[i].errors != 4 {
			t.Fatal("payment parts counts")
		}
	}
	if len(reports[0].values) != 64 || len(reports[1].values) != 64 {
		t.Fatal("payment value counts")
	}
	principalChecks := 0
	for i, v := range reports[0].values {
		other := reports[1].values[i]
		if v.row.caseID != other.row.caseID {
			t.Fatal("unmatched payment rows")
		}
		a, w := typedArgs[T](v.row), whenArg(v.row.when)
		payment, err := Pmt(a[0], a[2], a[3], a[4], w)
		sum := T(v.y[0]) + T(other.y[0])
		bound := 4 * math.Max(v.row.k, other.row.k) * float64(epsilon[T]()) * (v.row.scaleAt(0) + other.row.scaleAt(0))
		if err != nil || !isFinite(sum) || math.Abs(float64(sum-payment)) > bound {
			t.Errorf("case %d parts: %v", v.row.caseID, err)
		}
		if a[4] != 0 {
			continue
		}
		var principal T
		for per := uint32(1); per <= intArg(v.row.args[2]); per++ {
			p, err := Ppmt(a[0], per, a[2], a[3], a[4], w)
			if err != nil {
				t.Fatal(err)
			}
			principal += p
		}
		bound = 4 * other.row.k * float64(epsilon[T]()) * v.row.args[2] * math.Abs(float64(payment))
		if !isFinite(principal) || math.Abs(float64(principal+a[3])) > bound {
			t.Errorf("case %d principal", v.row.caseID)
		}
		principalChecks++
	}
	if principalChecks == 0 {
		t.Fatal("no principal checks")
	}
}

func TestFvDocExample(t *testing.T) {
	y, err := Fv(0.05/12, 120, -100, -100, WhenEnd)
	if err != nil || math.Abs(y-15692.92889433575) > 1e-9 {
		t.Fatal(y, err)
	}
}
