package finitemath

import (
	"math"
	"testing"
)

func TestNperReplay(t *testing.T) {
	nperReplay[float64](t)
	nperReplay[float32](t)
}

func nperReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "nper", func(a []T, w *When) ([]T, error) {
		return scalar(Nper(a[0], a[1], a[2], a[3], whenArg(w)))
	})
	if r.rows != 75 || r.errors != 11 {
		t.Fatalf("nper rows %d errors %d, want 75 and 11", r.rows, r.errors)
	}
}

func TestRateReplay(t *testing.T) {
	rateReplay[float64](t)
	rateReplay[float32](t)
}

func rateReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "rate", func(a []T, w *When) ([]T, error) {
		return scalar(Rate(a[0], a[1], a[2], a[3], whenArg(w)))
	})
	if r.rows != 22 || r.errors != 6 {
		t.Fatalf("rate rows %d errors %d, want 22 and 6", r.rows, r.errors)
	}
}

func TestNpvReplay(t *testing.T) {
	npvReplay[float64](t)
	npvReplay[float32](t)
}

func npvReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "npv", func(a []T, _ *When) ([]T, error) {
		return scalar(Npv(a[0], a[1:]))
	})
	if r.rows != 34 || r.errors != 4 {
		t.Fatalf("npv rows %d errors %d, want 34 and 4", r.rows, r.errors)
	}
}

func TestIrrReplay(t *testing.T) {
	irrReplay[float64](t)
	irrReplay[float32](t)
}

func irrReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "irr", func(a []T, _ *When) ([]T, error) {
		return scalar(Irr(a))
	})
	if r.rows != 39 || r.errors != 5 {
		t.Fatalf("irr rows %d errors %d, want 39 and 5", r.rows, r.errors)
	}
}

func TestMirrReplay(t *testing.T) {
	mirrReplay[float64](t)
	mirrReplay[float32](t)
}

func mirrReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "mirr", func(a []T, _ *When) ([]T, error) {
		return scalar(Mirr(a[2:], a[0], a[1]))
	})
	if r.rows != 31 || r.errors != 4 {
		t.Fatalf("mirr rows %d errors %d, want 31 and 4", r.rows, r.errors)
	}
}

func TestNperProperty(t *testing.T) {
	nperProperty[float64](t)
	nperProperty[float32](t)
}

func nperProperty[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "nper", func(a []T, w *When) ([]T, error) {
		return scalar(Nper(a[0], a[1], a[2], a[3], whenArg(w)))
	})
	if len(r.values) != 64 {
		t.Fatalf("nper values %d", len(r.values))
	}
	eps := float64(epsilon[T]())
	for index := range r.values {
		item := &r.values[index]
		a, y := item.row.args, item.y[0]
		var back T
		if y >= 0 {
			var err error
			back, err = Fv(T(a[0]), T(y), T(a[1]), T(a[2]), whenArg(item.row.when))
			if err != nil {
				t.Fatalf("case %d: %v", item.row.caseID, err)
			}
		} else {
			// Negative solutions satisfy the equation outside Fv's input domain.
			rate, periods := T(a[0]), T(y)
			x := T(periods * ln1pT(rate))
			annuity := periods
			if rate != 0 {
				annuity = expm1T(x) / rate
			}
			c := T(1) + T(rate*T(whenFactor(whenArg(item.row.when))))
			payments := T(T(a[1])*c) * annuity
			back = -(T(T(a[2])*expT(x)) + payments)
		}
		bound := 4 * item.row.k * eps * nperScale(a[0], a[1], a[2], a[3], y, whenArg(item.row.when))
		if math.Abs(float64(back)-a[3]) > bound {
			t.Fatalf("nper P case %d: %v vs %v bound %v", item.row.caseID, float64(back), a[3], bound)
		}
	}
}

func nperScale(rate, pmt, pv, fv, nper float64, when When) float64 {
	x := nper * math.Log1p(rate)
	annuity := nper
	if rate != 0 {
		annuity = math.Expm1(x) / rate
	}
	c := 1 + rate*whenFactor(when)
	return math.Abs(fv) + math.Abs(pv*math.Exp(x)) + math.Abs(pmt*c*annuity)
}

func whenFactor(when When) float64 {
	if when == WhenBegin {
		return 1
	}
	return 0
}

func TestRateProperty(t *testing.T) {
	rateProperty[float64](t)
	rateProperty[float32](t)
}

func rateProperty[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "rate", func(a []T, w *When) ([]T, error) {
		return scalar(Rate(a[0], a[1], a[2], a[3], whenArg(w)))
	})
	if len(r.values) != 16 {
		t.Fatalf("rate values %d", len(r.values))
	}
	eps := float64(epsilon[T]())
	for index := range r.values {
		item := &r.values[index]
		a := item.row.args
		wh := whenArg(item.row.when)
		back, err := Pmt(T(item.y[0]), T(a[0]), T(a[2]), T(a[3]), wh)
		if err != nil {
			t.Fatalf("case %d: %v", item.row.caseID, err)
		}
		derivative, scale := paymentSensitivity(a[0], item.row.o[0], a[2], a[3], wh)
		bound := eps * (4*item.row.k*item.row.scaleAt(0)*derivative + 16*scale)
		if math.Abs(float64(back)-a[1]) > bound {
			t.Fatalf("rate P case %d: %v vs %v bound %v", item.row.caseID, float64(back), a[1], bound)
		}
	}
}

func paymentSensitivity(n, rate, pv, fv float64, when When) (rateSensitivity, scale float64) {
	w := whenFactor(when)
	l := math.Log1p(rate)
	g := math.Exp(n * l)
	a, da, an := n, n*(n-1)/2, 1.0
	if rate != 0 {
		a = math.Expm1(n*l) / rate
		da = (n*g/(1+rate) - a) / rate
		an = g * l / rate
	}
	c := 1 + rate*w
	h := c * a
	p := -(fv + pv*g) / h
	dr := -(pv*n*g/(1+rate) + p*(w*a+c*da)) / h
	dn := -(pv*g*l + p*c*an) / h
	scale = math.Abs(p) + math.Abs(rate*dr) + math.Abs(n*dn) + math.Abs(pv*g/h) + math.Abs(fv/h)
	return math.Abs(dr), scale
}

func TestIrrDocExample(t *testing.T) {
	r, err := Irr([]float64{-200, 220})
	if err != nil || math.Abs(r-0.1) > 1e-14 {
		t.Fatalf("%v %v", r, err)
	}
}

func TestIrrOneSignIsNoSolution(t *testing.T) {
	_, err := Irr([]float64{1, 2, 3})
	reason, ok := noSolution(err)
	if !ok || reason != "cash flows must contain both positive and negative values" {
		t.Fatalf("%v", err)
	}
}
