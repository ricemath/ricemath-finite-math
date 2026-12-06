package finitemath

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-math-rust/go/internal/fixture"
)

type row struct {
	function          string
	caseID            uint32
	when              *When
	args, o, scale, x []float64
	errTag            string
	k                 float64
	pTol              *float64
}

func (r *row) scaleAt(i int) float64 {
	if len(r.scale) == 1 {
		return r.scale[0]
	}
	return r.scale[i]
}

func rows[T Float](t *testing.T, function string) []row {
	t.Helper()
	file := "finite.tsv"
	if epsilon[T]() == T(0x1p-23) {
		file = "finite_f32.tsv"
	}
	tab, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var out []row
	for _, f := range tab.Rows {
		if f[0] != function {
			continue
		}
		number := func(s string) float64 {
			v, _, err := fixture.Float(s)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		list := func(s string) []float64 {
			v, err := fixture.Floats(s)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		r := row{function: f[0], caseID: intArg(number(f[1])), args: list(f[3]), scale: list(f[5]), k: number(f[6]), x: list(f[8])}
		if f[2] == "end" || f[2] == "begin" {
			w := WhenEnd
			if f[2] == "begin" {
				w = WhenBegin
			}
			r.when = &w
		}
		if strings.HasPrefix(f[4], "err:") {
			r.errTag = strings.TrimPrefix(f[4], "err:")
		} else {
			r.o = list(f[4])
		}
		if f[7] != "-" {
			v := number(f[7])
			r.pTol = &v
		}
		out = append(out, r)
	}
	if len(out) == 0 {
		t.Fatalf("%s: no rows for %s", file, function)
	}
	return out
}

func tag(err error) string {
	var invalid *InvalidInputError
	var length *LengthMismatchError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &length):
		return "LengthMismatch:" + length.Name
	case errors.Is(err, ErrSingular):
		return "Singular"
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	case errors.Is(err, ErrNoSolution):
		return "NoSolution"
	default:
		return fmt.Sprint(err)
	}
}

func intArg(v float64) uint32 {
	if v < 0 || v > math.MaxUint32 || math.Trunc(v) != v || !isFinite(v) {
		panic(fmt.Sprintf("not a uint32: %v", v))
	}
	return uint32(v)
}

func sizeArg(v float64) int { return int(intArg(v)) }

func whenArg(w *When) When {
	if w == nil {
		panic("the row has no when value")
	}
	return *w
}

func typedArgs[T Float](r *row) []T {
	a := make([]T, len(r.args))
	for i, v := range r.args {
		a[i] = T(v)
	}
	return a
}

type (
	replayValue struct {
		row row
		y   []float64
	}
	report struct {
		rows, errors int
		maxOErr      float64
		values       []replayValue
	}
)

func replay[T Float](t *testing.T, function string, f func([]T, *When) ([]T, error)) report {
	t.Helper()
	r := report{}
	var failures []string
	cases := rows[T](t, function)
	for index := range cases {
		row := &cases[index]
		r.rows++
		y, err := f(typedArgs[T](row), row.when)
		at := fmt.Sprintf("%s case %d %v %v", function, row.caseID, row.when, row.args)
		if row.errTag != "" {
			r.errors++
			if err == nil || tag(err) != row.errTag {
				failures = append(failures, fmt.Sprintf("%s: want %s, got %v", at, row.errTag, err))
			}
			continue
		}
		if err != nil || len(y) != len(row.o) {
			failures = append(failures, fmt.Sprintf("%s: result %v, error %v", at, y, err))
			continue
		}
		values := make([]float64, len(y))
		for i, v := range y {
			values[i] = float64(v)
			delta, unit := math.Abs(float64(v)-row.o[i]), float64(epsilon[T]())*row.scaleAt(i)
			if unit > 0 {
				r.maxOErr = math.Max(r.maxOErr, delta/unit)
			}
			if !isFinite(v) || delta > row.k*unit {
				failures = append(failures, fmt.Sprintf("%s: O[%d] %v vs %v, bound %v", at, i, v, row.o[i], row.k*unit))
			}
			if row.x != nil && i >= len(row.x) {
				failures = append(failures, fmt.Sprintf("%s: missing X[%d]", at, i))
				continue
			}
			if len(row.x) > i && math.Abs(float64(v)-row.x[i]) > row.k*unit+math.Abs(row.x[i]-row.o[i]) {
				failures = append(failures, fmt.Sprintf("%s: X[%d] %v vs %v", at, i, v, row.x[i]))
			}
		}
		r.values = append(r.values, replayValue{*row, values})
	}
	if len(failures) != 0 {
		t.Errorf("%s: %d failures:\n%s", function, len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s: %d rows, max O error %.3g eps*scale", function, r.rows, r.maxOErr)
	return r
}
