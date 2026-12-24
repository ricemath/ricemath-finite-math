package finitemath

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func linearProbe(g []float64) func(x, u []float64, r [][]float64) Probe {
	return func(_, _ []float64, _ [][]float64) Probe { return Probe{Grad: g} }
}

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

func TestCorrelatedAndExactInputs(t *testing.T) {
	c := Call{Plain: 1, X: []float64{1, 2}, SD: []float64{0.1, 0.2}, Names: []string{"a", "b"}}
	g := []float64{3, 4}
	p, err := Propagate(c, linearProbe(g))
	if err != nil || !near(p.Output.StdDev, math.Sqrt(0.09+0.64)) {
		t.Fatalf("identity: %v %v", p, err)
	}
	c.Corr = [][]float64{{1, 0.5}, {0.5, 1}}
	p, err = Propagate(c, linearProbe(g))
	want := math.Sqrt(9*0.01 + 16*0.04 + 2*0.5*3*4*0.1*0.2)
	if err != nil || !near(p.Output.StdDev, want) {
		t.Fatalf("corr: %v %v", p, err)
	}
	c.SD = []float64{0, 0.2}
	p = mustPropagate(t, &c, c, linearProbe(g))
	if !near(p.Output.StdDev, 0.8) || p.Gradient[0] != 3 {
		t.Fatalf("exact input: %v", p)
	}
	c.SD = []float64{0, 0}
	p = mustPropagate(t, &c, c, linearProbe(g))
	if p.Output.StdDev != 0 {
		t.Fatalf("all exact: %v", p)
	}
	c.Corr = [][]float64{{1, 0.5}, {0.4, 1}}
	if _, err = Propagate(c, linearProbe(g)); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("asymmetric: %v", err)
	}
	c.Corr = [][]float64{{1, 2}, {2, 1}}
	if _, err = Propagate(c, linearProbe(g)); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("not psd: %v", err)
	}
	c.Corr = [][]float64{{1}}
	var lm *LengthMismatchError
	if _, err = Propagate(c, linearProbe(g)); !errors.As(err, &lm) {
		t.Fatalf("length: %v", err)
	}
}

func TestInvalidStdDevs(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		var e *BadStdDevError
		if _, err := NewMeasured(1, s); !errors.As(err, &e) {
			t.Fatalf("NewMeasured %v: %v", s, err)
		}
		c := Call{X: []float64{1}, SD: []float64{s}, Names: []string{"rate"}}
		_, err := Propagate(c, linearProbe([]float64{1}))
		if !errors.As(err, &e) || e.Input != "rate" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("Propagate %v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1, 0.5); err != nil || m.Value != 1 || m.StdDev != 0.5 || Exact(2).StdDev != 0 {
		t.Fatal("valid measured")
	}
}

func TestRangeWarningsAndErrors(t *testing.T) {
	rg := []Range{{Min: 0, Max: math.Inf(1), MinStrict: true}}
	c := Call{Plain: 5, X: []float64{0.05}, SD: []float64{0.03}, Names: []string{"rate"}, Ranges: rg}
	p, err := Propagate(c, linearProbe([]float64{1}))
	if err != nil || p.Output.Err != nil || p.Output.Warning == nil ||
		p.Output.Warning.Input != "rate" || p.Output.Warning.Kind != "near_limit" ||
		!strings.Contains(p.Output.String(), "near_limit: rate") {
		t.Fatalf("warning: %v %v", p.Output, err)
	}
	c.SD = []float64{0.01}
	if p = mustPropagate(t, &c, linearProbe([]float64{1})); p.Output.Warning != nil {
		t.Fatal("unexpected warning")
	}
	c.X = []float64{-1}
	if _, err = Propagate(c, linearProbe([]float64{1})); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("out of range: %v", err)
	}
	c.X, c.Ranges = []float64{0}, rg
	if _, err = Propagate(c, linearProbe([]float64{1})); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("strict bound: %v", err)
	}
}

// seamProbe has two near seams; each side combination has its own gradient.
func seamProbe(step float64) func(x, u []float64, r [][]float64) Probe {
	return func(_, _ []float64, _ [][]float64) Probe {
		return Probe{
			Grad:  []float64{1, 1},
			Seams: []Seam{{"a", true, step}, {"b", true, 0}, {"c", false, 9}},
			SideGrad: func(s []bool) []float64 {
				g := []float64{1, 1}
				if s[0] {
					g[0] = 2
				}
				if s[1] {
					g[1] = 3
				}
				return g
			},
		}
	}
}

func TestSimultaneousSeams(t *testing.T) {
	c := Call{Plain: 1, X: []float64{1, 1}, SD: []float64{0.1, 0.2}, Names: []string{"a", "b"}}
	u := math.Sqrt(4*0.01 + 9*0.04)
	step := 0.001 * u
	p, err := Propagate(c, seamProbe(step))
	if err != nil || p.Output.Err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != "near_limit" {
		t.Fatalf("seam: %v %v", p, err)
	}
	if !near(p.Output.StdDev, u+step) {
		t.Fatalf("std %v want %v", p.Output.StdDev, u+step)
	}
	scale := (u + step) / u
	if !near(p.Gradient[0], 2*scale) || !near(p.Gradient[1], 3*scale) {
		t.Fatalf("gradient %v", p.Gradient)
	}
	// Exact inputs: no division by zero.
	c.SD = []float64{0, 0}
	p = mustPropagate(t, &c, seamProbe(0))
	if p.Output.StdDev != 0 || p.Output.Err != nil || math.IsNaN(p.Gradient[0]) {
		t.Fatalf("exact seam: %v", p)
	}
}

func TestJumpAvailability(t *testing.T) {
	c := Call{Plain: 1, X: []float64{1, 1}, SD: []float64{0.1, 0.2}, Names: []string{"a", "b"}}
	bad, err := Propagate(c, seamProbe(1))
	var ue *UnavailableError
	if err != nil || !math.IsNaN(bad.Output.StdDev) || !errors.As(bad.Output.Err, &ue) || bad.Output.Value != 1 {
		t.Fatalf("jump: %v %v", bad, err)
	}
	good := mustPropagate(t, &c, linearProbe([]float64{1, 1}))
	outs, err := Assemble([]Uncertain{bad.Output, good.Output})
	if err != nil || len(outs) != 2 || outs[1].Err != nil {
		t.Fatalf("assemble: %v", err)
	}
	if _, err = Assemble([]Uncertain{bad.Output}); !errors.Is(err, ErrUnavailable) {
		t.Fatalf("none available: %v", err)
	}
	// Exact inputs with a step: the output is unavailable, without a panic.
	c.SD = []float64{0, 0}
	if p := mustPropagate(t, &c, seamProbe(1)); p.Output.Err == nil {
		t.Fatal("step with u = 0 must be unavailable")
	}
	// A non-finite gradient of an exact input counts only with Promise.
	c.Promise = true
	if p := mustPropagate(t, &c, linearProbe([]float64{math.Inf(1), 1})); p.Output.Err == nil {
		t.Fatal("promised gradient")
	}
}

func TestCoreGuardrails(t *testing.T) {
	src, err := os.ReadFile("uncertain.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(src), "\n") {
		if strings.HasPrefix(strings.TrimSpace(line), "\"") && strings.Contains(line, ".") {
			t.Fatalf("non standard import: %s", line)
		}
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(mod), "require") {
		t.Fatal("go.mod has a require")
	}
}

// mustPropagate runs Propagate and fails the test on an error.
func mustPropagate(t *testing.T, c *Call, probe func(x, u []float64, r [][]float64) Probe) Propagated {
	t.Helper()
	p, err := Propagate(*c, probe)
	if err != nil {
		t.Fatal(err)
	}
	return p
}
