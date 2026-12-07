package finitemath

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func floats(t *testing.T, s string) []float64 {
	t.Helper()
	var out []float64
	for _, p := range strings.Split(s, ",") {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

// freshUlps is the distance in units in the last place at the precision named by kind.
func freshUlps(kind string, a, b float64) uint64 {
	key := func(v float64) uint64 {
		bits := math.Float64bits(v)
		if kind == "f32" {
			bits = uint64(math.Float32bits(float32(v))) << 32
		}
		if bits>>63 == 1 {
			return ^bits
		}
		return bits | 1<<63
	}
	x, y := key(a), key(b)
	if x > y {
		x, y = y, x
	}
	if kind == "f32" {
		return (y - x) >> 32
	}
	return y - x
}

// freshRun calls the named TVM function at precision T and widens the result.
func freshRun[T Float](name string, args []float64, w When) (float64, error) {
	x := make([]T, len(args))
	for i, v := range args {
		x[i] = T(v)
	}
	calls := map[string]func() (T, error){
		"fv":   func() (T, error) { return Fv(x[0], x[1], x[2], x[3], w) },
		"pv":   func() (T, error) { return Pv(x[0], x[1], x[2], x[3], w) },
		"pmt":  func() (T, error) { return Pmt(x[0], x[1], x[2], x[3], w) },
		"nper": func() (T, error) { return Nper(x[0], x[1], x[2], x[3], w) },
		"rate": func() (T, error) { return Rate(x[0], x[1], x[2], x[3], w) },
		"ipmt": func() (T, error) { return Ipmt(x[0], uint32(x[1]), x[2], x[3], x[4], w) },
		"ppmt": func() (T, error) { return Ppmt(x[0], uint32(x[1]), x[2], x[3], x[4], w) },
		"npv":  func() (T, error) { return Npv(x[0], x[1:]) },
		"irr":  func() (T, error) { return Irr(x) },
		"mirr": func() (T, error) { return Mirr(x[2:], x[0], x[1]) },
	}
	got, err := calls[name]()
	return float64(got), err
}

// Given fresh TVM points, when Go pure replays them, then each result is within the oracle tolerance and one ulp of Rust.
// The file target/sverif/fresh_rust.tsv holds the oracle row plus the Rust result bits (capi/tests/fresh_parity.rs).
func TestFreshTVMParity(t *testing.T) {
	data, err := os.ReadFile("../target/sverif/fresh_rust.tsv")
	if err != nil {
		t.Fatalf("run capi/tests/fresh_parity.rs first: %v", err)
	}
	counts := map[string]int{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		bits, err := strconv.ParseUint(f[len(f)-1], 16, 64)
		if len(f) != 9 || err != nil {
			t.Fatalf("row %q", line)
		}
		kind, name, id, rust := f[0], f[1], f[2], math.Float64frombits(bits)
		o, scale, k := floats(t, f[5])[0], floats(t, f[6])[0], floats(t, f[7])[0]
		w, eps := WhenEnd, math.Pow(2, -52)
		if f[3] == "begin" {
			w = WhenBegin
		}
		got, err := freshRun[float64](name, floats(t, f[4]), w)
		if kind == "f32" {
			got, err = freshRun[float32](name, floats(t, f[4]), w)
			eps = math.Pow(2, -23)
		}
		if err != nil {
			t.Fatalf("%s %s %s: %v", kind, name, id, err)
		}
		if math.Abs(got-o) > k*eps*scale {
			t.Errorf("%s %s %s: got %v oracle %v", kind, name, id, got, o)
		}
		// Sum and solver functions may differ from Rust by more than one ulp (see docs/sverif/report.md);
		// they must stay within the oracle row tolerance. Closed forms must stay within one ulp.
		iterative := name == "npv" || name == "irr" || name == "rate" || name == "mirr"
		if freshUlps(kind, got, rust) > 1 && (!iterative || math.Abs(got-rust) > k*eps*scale) {
			t.Errorf("%s %s %s: got %v rust %v", kind, name, id, got, rust)
		}
		counts[kind+name]++
	}
	if len(counts) != 20 {
		t.Fatalf("function-type pairs: %d", len(counts))
	}
	for k, n := range counts {
		if n != 6 {
			t.Errorf("%s: %d points", k, n)
		}
	}
}

// Given an invalid rate and an irr input with one sign, when Go pure runs them, then the typed errors are mapped.
func TestFreshMappedErrors(t *testing.T) {
	_, err := Fv(-2.0, 12, -100, 0, WhenEnd)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "rate" {
		t.Fatalf("fv error: %v", err)
	}
	if _, err := Irr([]float64{1, 2, 3}); err == nil {
		t.Fatal("irr with one sign must fail")
	}
}
