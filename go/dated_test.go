package finitemath

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
	"time"
)

// datedCases reads the rows of one kind from tests/fixtures/dated.tsv, in place.
func datedCases(t *testing.T, kind string) [][]float64 {
	t.Helper()
	var out [][]float64
	for _, l := range strings.Split(string(repoFile(t, "tests/fixtures/dated.tsv")), "\n") {
		f := strings.Split(l, "\t")
		if strings.HasPrefix(l, "#") || f[0] != kind {
			continue
		}
		row := make([]float64, 0, len(f)-1)
		for _, s := range f[1:] {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			row = append(row, v)
		}
		out = append(out, row)
	}
	return out
}

func datedDays(v []float64) []int64 {
	d := make([]int64, len(v))
	for i, x := range v {
		d[i] = int64(x)
	}
	return d
}

func TestDatedXnpvReplay(t *testing.T) {
	worst, n := 0.0, 0
	for _, c := range datedCases(t, "xnpv") {
		k := int(c[1])
		p, d, o := c[2:2+k], datedDays(c[2+k:2+2*k]), c[2+2*k:]
		y, err := Xnpv(c[0], p, d)
		if err != nil {
			t.Fatal(err)
		}
		worst = math.Max(worst, math.Abs(y-o[0])/(o[1]*epsilon[float64]()))
		years := make([]float64, k)
		for i := range years {
			years[i] = float64(d[i]-d[0]) / 365
		}
		y2, err := NpvDated(c[0], p, years)
		if err != nil {
			t.Fatal(err)
		}
		worst = math.Max(worst, math.Abs(y2-o[0])/(o[1]*epsilon[float64]()))
		if y3, werr := XnpvWith(c[0], p, d, 365.0); werr != nil || y3 != y {
			t.Fatalf("XnpvWith %v %v", y3, y)
		}
		u, err := XnpvU(c[0], 0, p, make([]float64, k), d)
		if err != nil || u.Value != y || u.StdDev != 0 {
			t.Fatalf("XnpvU %v %v", u, err)
		}
		n++
	}
	if n < 20 || worst > 64 {
		t.Fatalf("n=%d worst=%g eps", n, worst)
	}
}

func TestDatedXnpvF32(t *testing.T) {
	for _, c := range datedCases(t, "xnpv") {
		k := int(c[1])
		p := make([]float32, k)
		for i := range p {
			p[i] = float32(c[2+i])
		}
		y, err := Xnpv(float32(c[0]), p, datedDays(c[2+k:2+2*k]))
		if err != nil {
			if !errors.Is(err, ErrNoValue) {
				t.Fatal(err)
			}
			continue
		}
		o := c[2+2*k:]
		if math.Abs(float64(y)-o[0])/o[1] > 1e-3 {
			t.Fatalf("f32 %v want %v", y, o[0])
		}
	}
}

func TestDatedXirrReplay(t *testing.T) {
	worst, n := 0.0, 0
	for _, c := range datedCases(t, "xirr") {
		k := int(c[0])
		p, d, o := c[1:1+k], datedDays(c[1+k:1+2*k]), c[1+2*k:]
		r, err := Xirr(p, d, 0.1)
		if err != nil {
			t.Fatal(err)
		}
		x := 1 + o[0]
		allowed := math.Max(epsilon[float64]()*o[1]/math.Abs(o[2])*x, epsilon[float64]()*x)
		worst = math.Max(worst, math.Abs(r-o[0])/allowed)
		years := make([]float64, k)
		for i := range years {
			years[i] = float64(d[i]-d[0]) / 365
		}
		r2, err := IrrDated(p, years)
		if err != nil || math.Abs(r2-o[0]) > 64*allowed {
			t.Fatalf("IrrDated %v %v %v", r2, o[0], err)
		}
		sd := make([]float64, k)
		for i := range sd {
			sd[i] = 0.5
		}
		u, err := XirrU(p, sd, d, 0.1)
		if err != nil || u.Value != r {
			t.Fatalf("XirrU %v %v", u, err)
		}
		n++
	}
	if n < 18 || worst > 64 {
		t.Fatalf("n=%d worst=%g", n, worst)
	}
}

func TestDatedMicrosoftPage(t *testing.T) {
	p := []float64{-10000, 2750, 4250, 3250, 2750}
	d := []int64{0, 60, 303, 411, 456}
	v, err := Xnpv(0.09, p, d)
	if err != nil {
		t.Fatal(err)
	}
	r, err := Xirr(p, d, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(v-2086.65) > 0.005 || math.Abs(r-0.373362535) > 5e-9 {
		t.Fatalf("%v %v", v, r)
	}
}

func TestDatedTwoRootsAndErrors(t *testing.T) {
	for _, c := range datedCases(t, "roots") {
		p, d := c[1:4], datedDays(c[4:7])
		roots, err := XirrAll(p, d, c[7], c[8], 4)
		if err != nil || len(roots) != int(c[9]) {
			t.Fatalf("%v %v", roots, err)
		}
		for i, r := range roots {
			if math.Abs(r-c[10+i]) > 1e-13 {
				t.Fatalf("root %v %v", r, c[10+i])
			}
		}
		_, err = XirrAll(p, d, -0.5, 5, 1)
		var lm *LengthMismatchError
		if !errors.As(err, &lm) || lm.Name != "out" {
			t.Fatalf("short out: %v", err)
		}
	}
	for _, c := range datedCases(t, "err") {
		_, err := Xirr(c[1:4], datedDays(c[4:7]), 0.1)
		if !errors.Is(err, ErrNoSolution) {
			t.Fatalf("%v", err)
		}
	}
	// One invalid input: a day before the first day.
	_, err := Xnpv(0.1, []float64{-100, 110}, []int64{10, 5})
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "day_numbers" {
		t.Fatalf("%v", err)
	}
}

func TestDatedXnpvDates(t *testing.T) {
	p := []float64{-10000, 2750, 4250, 3250, 2750}
	d := []int64{0, 60, 303, 411, 456}
	want, werr := Xnpv(0.09, p, d)
	if werr != nil {
		t.Fatal(werr)
	}
	day := func(y int, m time.Month, dd int) time.Time { return time.Date(y, m, dd, 15, 30, 0, 0, time.UTC) }
	got, err := XnpvDates(0.09, p, []time.Time{day(2008, 1, 1), day(2008, 3, 1), day(2008, 10, 30), day(2009, 2, 15), day(2009, 4, 1)})
	if err != nil || got != want {
		t.Fatalf("%v %v %v", got, want, err)
	}
}

func TestDatedPageExample(t *testing.T) {
	page := string(repoFile(t, "docs/go.md"))
	const marker = "<!-- expected output of the dated example -->\n\n```text\n"
	i := strings.Index(page, marker)
	if i < 0 {
		t.Fatal("docs/go.md: missing expected output of the dated example")
	}
	rest := page[i+len(marker):]
	end := strings.Index(rest, "```")
	if end < 0 {
		t.Fatal("docs/go.md: unterminated expected output block")
	}
	block := rest[:end]
	p := []float64{-10000, 2750, 4250, 3250, 2750}
	d := []int64{0, 60, 303, 411, 456}
	v, err := Xnpv(0.09, p, d)
	if err != nil {
		t.Fatal(err)
	}
	r, err := Xirr(p, d, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	want := fmt.Sprintf("dated xnpv %.6f\ndated xirr %.6f\n", v, r)
	if block != want {
		t.Fatalf("page %q, example %q", block, want)
	}
}
