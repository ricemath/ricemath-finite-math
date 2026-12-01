package finitemath

import (
	"errors"
	"testing"
)

func split[T Float](a []T, at int) ([]T, []T) {
	at = min(at, len(a))
	return a[:at], a[at:]
}

func checkMatrixReplays[T Float](t *testing.T) {
	t.Helper()
	items := []struct {
		name       string
		rows, errs int
		call       func([]T, *When) ([]T, error)
	}{
		{"add", 6, 4, func(a []T, _ *When) ([]T, error) {
			r, c := sizeArg(float64(a[0])), sizeArg(float64(a[1]))
			x, y := split(a[2:], r*c)
			out := make([]T, r*c)
			return out, Add(r, c, x, y, out)
		}},
		{"multiply", 7, 2, func(a []T, _ *When) ([]T, error) {
			m, k, p := sizeArg(float64(a[0])), sizeArg(float64(a[1])), sizeArg(float64(a[2]))
			x, y := split(a[3:], m*k)
			out := make([]T, m*p)
			return out, Multiply(m, k, p, x, y, out)
		}},
		{"power", 9, 2, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			out, work := make([]T, n*n), make([]T, 2*n*n)
			return out, Power(n, a[2:], intArg(float64(a[1])), out, work)
		}},
		{"determinant", 10, 3, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			d, err := Determinant(n, a[1:], make([]T, n*n))
			return []T{d}, err
		}},
		{"solve", 10, 5, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			x, y := split(a[1:], n*n)
			out := make([]T, n)
			return out, Solve(n, x, y, out, make([]T, n*n))
		}},
		{"inverse", 9, 4, func(a []T, _ *When) ([]T, error) {
			n := sizeArg(float64(a[0]))
			out := make([]T, n*n)
			return out, Inverse(n, a[1:], out, make([]T, n*n))
		}},
	}
	for _, it := range items {
		r := replay(t, it.name, it.call)
		if r.rows != it.rows || r.errors != it.errs {
			t.Errorf("%s: got %d rows, %d errors; want %d, %d", it.name, r.rows, r.errors, it.rows, it.errs)
		}
	}
}

func TestMatrixReplayFloat64(t *testing.T) { checkMatrixReplays[float64](t) }
func TestMatrixReplayFloat32(t *testing.T) { checkMatrixReplays[float32](t) }

func checkMatrixEdges[T Float](t *testing.T) {
	t.Helper()
	var le *LengthMismatchError
	var ie *InvalidInputError
	work := make([]T, 3)
	out := []T{7, 7, 7, 7}
	err := Inverse(2, []T{2, 0, 0, 2}, out, work)
	if !errors.As(err, &le) || le.Name != "work" || le.Expected != 4 || le.Found != 3 {
		t.Errorf("Inverse short work: %v", err)
	}
	for _, v := range out {
		if v != 7 {
			t.Errorf("Inverse wrote out: %v", out)
		}
	}
	if err := Add[T](-1, 1, nil, nil, nil); !errors.As(err, &ie) || ie.Name != "rows" {
		t.Errorf("Add negative: %v", err)
	}
	if err := Multiply[T](1, -2, 1, nil, nil, nil); !errors.As(err, &ie) || ie.Name != "k" {
		t.Errorf("Multiply negative: %v", err)
	}
	if err := Power(2, []T{1, 0, 0, 1}, 1, make([]T, 4), make([]T, 7)); !errors.As(err, &le) || le.Name != "work" || le.Expected != 8 {
		t.Errorf("Power short work: %v", err)
	}
	if err := Inverse(2, []T{1, 2, 2, 4}, make([]T, 4), make([]T, 4)); !errors.Is(err, ErrSingular) {
		t.Errorf("Inverse singular: %v", err)
	}
	if err := Solve(2, []T{1, 2, 2, 4}, []T{1, 1}, make([]T, 2), make([]T, 4)); !errors.Is(err, ErrSingular) {
		t.Errorf("Solve singular: %v", err)
	}
	checkIdentityCases[T](t)
}

func checkIdentityCases[T Float](t *testing.T) {
	t.Helper()
	b, x := []T{0.1, 3.3, -7.25}, make([]T, 3)
	id := []T{1, 0, 0, 0, 1, 0, 0, 0, 1}
	if err := Solve(3, id, b, x, make([]T, 9)); err != nil {
		t.Fatal(err)
	}
	for i := range b {
		if x[i] != b[i] {
			t.Errorf("Solve identity: %v vs %v", x, b)
		}
	}
	p := make([]T, 4)
	if err := Power(2, []T{2, 3, 5, 7}, 0, p, make([]T, 8)); err != nil {
		t.Fatal(err)
	}
	if p[0] != 1 || p[1] != 0 || p[2] != 0 || p[3] != 1 {
		t.Errorf("Power e=0: %v", p)
	}
}

func TestMatrixEdgesFloat64(t *testing.T) { checkMatrixEdges[float64](t) }
func TestMatrixEdgesFloat32(t *testing.T) { checkMatrixEdges[float32](t) }
