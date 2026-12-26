package finitemath

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"strings"
	"testing"
)

func parseFrac(t *testing.T, s string) Frac {
	t.Helper()
	num, den, found := strings.Cut(s, "/")
	if !found {
		den = "1"
	}
	var p, q int64
	if _, err := fmtSscan(num, &p); err != nil {
		t.Fatal(err)
	}
	if _, err := fmtSscan(den, &q); err != nil {
		t.Fatal(err)
	}
	f, err := NewFrac(p, q)
	if err != nil {
		t.Fatal(err)
	}
	return f
}

func parseList(t *testing.T, s string) []Frac {
	fields := strings.Fields(s)
	out := make([]Frac, 0, len(fields))
	for _, tok := range fields {
		out = append(out, parseFrac(t, tok))
	}
	return out
}

func mustMul(t *testing.T, a, b Frac) Frac {
	r, err := a.mul(b)
	if err != nil {
		t.Fatal(err)
	}
	return r
}

func mustAdd(t *testing.T, a, b Frac) Frac {
	r, err := a.add(b)
	if err != nil {
		t.Fatal(err)
	}
	return r
}

// The standalone module cannot reach ../tests, so it replays a copy of the canonical table.
func TestLpReferenceCopyEqual(t *testing.T) {
	canon, err := os.ReadFile("../tests/data/simplex_cases.tsv")
	if err != nil {
		t.Skip("canonical table not present (standalone module)")
	}
	cp, err := os.ReadFile("testdata/simplex_cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canon, cp) {
		t.Fatal("go/testdata/simplex_cases.tsv differs from tests/data/simplex_cases.tsv")
	}
}

// Given the reference cases of tests/data, when each is solved, then the status, the objective,
// feasibility, strong duality and complementary slackness hold exactly (the Rust tolerance: exact).
func TestLpReferenceCasesAgreeExactly(t *testing.T) {
	data, err := os.ReadFile("testdata/simplex_cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		sense := Minimize
		if f[1] == "max" {
			sense = Maximize
		}
		c, a, b := parseList(t, f[4]), parseList(t, f[5]), parseList(t, f[7])
		var rel []Relation
		for _, r := range strings.Fields(f[6]) {
			switch r {
			case "<=":
				rel = append(rel, RelLe)
			case ">=":
				rel = append(rel, RelGe)
			default:
				rel = append(rel, RelEq)
			}
		}
		pivots := 0
		r, err := LpSolveSteps(sense, c, a, rel, b, func(_ LpTableau, e, l int) {
			if e >= 0 && l >= 0 {
				pivots++
			}
			if pivots >= 10000 {
				t.Fatalf("pivot limit: %s", line)
			}
		})
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		count++
		switch f[0] {
		case "infeasible":
			if r.Status != LpInfeasible {
				t.Fatalf("want infeasible: %s", line)
			}
		case "unbounded":
			if r.Status != LpUnbounded {
				t.Fatalf("want unbounded: %s", line)
			}
		default:
			checkLpOptimal(t, line, &r, rel, a, b, parseFrac(t, f[8]))
		}
	}
	if count < 120 {
		t.Fatalf("only %d cases", count)
	}
}

func checkLpOptimal(t *testing.T, line string, r *LpResult, rel []Relation, a, b []Frac, want Frac) {
	t.Helper()
	if r.Status != LpOptimal || r.Objective.Cmp(want) != 0 {
		t.Fatalf("%s: status %d objective %s want %s", line, r.Status, r.Objective, want)
	}
	n, m := r.N, r.M
	by := FracZero
	for i := 0; i < m; i++ {
		ax := FracZero
		for j := 0; j < n; j++ {
			ax = mustAdd(t, ax, mustMul(t, a[i*n+j], r.X[j]))
		}
		d := mustAdd(t, b[i], ax.neg())
		if d.Cmp(r.Slack[i]) != 0 {
			t.Fatalf("slack: %s", line)
		}
		if (rel[i] == RelLe && d.sign() < 0) || (rel[i] == RelGe && d.sign() > 0) || (rel[i] == RelEq && d.sign() != 0) {
			t.Fatalf("row not satisfied: %s", line)
		}
		by = mustAdd(t, by, mustMul(t, b[i], r.Dual[i]))
		if mustMul(t, r.Dual[i], r.Slack[i]).sign() != 0 {
			t.Fatalf("dual slackness: %s", line)
		}
	}
	for j := 0; j < n; j++ {
		if r.X[j].sign() < 0 || mustMul(t, r.X[j], r.ReducedCost[j]).sign() != 0 {
			t.Fatalf("x slackness: %s", line)
		}
	}
	if by.Cmp(r.Objective) != 0 {
		t.Fatalf("strong duality: %s", line)
	}
}

// Given the textbook problem, when solved, then the optimum is 36 at (2, 6) with duals (0, 3/2, 1).
func TestLpTextbookCase(t *testing.T) {
	f := FracFromInt
	r, err := LpSolve(Maximize, []Frac{f(3), f(5)}, []Frac{f(1), f(0), f(0), f(2), f(3), f(2)},
		[]Relation{RelLe, RelLe, RelLe}, []Frac{f(4), f(12), f(18)})
	if err != nil {
		t.Fatal(err)
	}
	got := r.Objective.String() + " " + r.X[0].String() + " " + r.X[1].String() + " " +
		r.Dual[0].String() + " " + r.Dual[1].String() + " " + r.Dual[2].String()
	if got != "36 2 6 0 3/2 1" || r.AlternativeOptima {
		t.Fatalf("got %s", got)
	}
	calls := 0
	r2, serr := LpSolveSteps(Maximize, []Frac{f(3), f(5)}, []Frac{f(1), f(0), f(0), f(2), f(3), f(2)},
		[]Relation{RelLe, RelLe, RelLe}, []Frac{f(4), f(12), f(18)},
		func(LpTableau, int, int) { calls++ })
	if serr != nil {
		t.Fatal(serr)
	}
	if calls != r2.Pivots+1 {
		t.Fatalf("calls %d pivots %d", calls, r2.Pivots)
	}
	fr, err := LpSolveFloat64(Maximize, []float64{3, 5}, []float64{1, 0, 0, 2, 3, 2},
		[]Relation{RelLe, RelLe, RelLe}, []float64{4, 12, 18})
	if err != nil || fr.Objective != 36 || fr.Dual[1] != 1.5 {
		t.Fatalf("float entry: %v %v", fr, err)
	}
}

// Given invalid input, when solved, then an error is returned; given huge numbers, NoValue.
func TestLpInvalidInputs(t *testing.T) {
	f := FracFromInt
	one := []Relation{RelLe}
	_, err := LpSolve(Maximize, nil, nil, one, []Frac{f(1)})
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("c: %v", err)
	}
	_, err = LpSolve(Maximize, []Frac{f(1)}, []Frac{f(1), f(1)}, one, []Frac{f(1)})
	if !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("a: %v", err)
	}
	if _, err = NewFrac(1, 0); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("den: %v", err)
	}
	if _, err = FracFromFloat64(1.0 / zeroF()); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("inf: %v", err)
	}
	h, herr := NewFrac(1<<62, 1)
	if herr != nil {
		t.Fatal(herr)
	}
	h2 := mustMul(t, h, h) // 2^124 fits
	_, err = LpSolve(Maximize, []Frac{h2, h2}, []Frac{h2, f(7), f(5), h2}, []Relation{RelLe, RelLe}, []Frac{h2, h2})
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("overflow: %v", err)
	}
}

func zeroF() float64 { return 0 }

func fmtSscan(s string, p *int64) (int, error) { return fmt.Sscan(s, p) }
