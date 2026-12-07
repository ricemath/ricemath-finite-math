package finitemath

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type freshRow struct {
	kind, name, id string
	when           When
	args           []float64
	o, scale, k    float64
	rust           float64
}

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

// readFresh reads target/sverif/fresh_rust.tsv: the oracle row plus the Rust result bits (capi/tests/fresh_parity.rs).
func readFresh(t *testing.T, path string) []freshRow {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("run capi/tests/fresh_parity.rs first: %v", err)
	}
	var rows []freshRow
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		if len(f) != 9 {
			t.Fatalf("row %q", line)
		}
		bits, err := strconv.ParseUint(f[8], 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		w := WhenEnd
		if f[3] == "begin" {
			w = WhenBegin
		}
		rows = append(rows, freshRow{f[0], f[1], f[2], w, floats(t, f[4]), floats(t, f[5])[0],
			floats(t, f[6])[0], floats(t, f[7])[0], math.Float64frombits(bits)})
	}
	return rows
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

func conv[T Float](a []float64) []T {
	out := make([]T, len(a))
	for i, v := range a {
		out[i] = T(v)
	}
	return out
}

func freshCall[T Float](r freshRow) (T, error) {
	x := conv[T](r.args)
	switch r.name {
	case "fv":
		return Fv(x[0], x[1], x[2], x[3], r.when)
	case "pv":
		return Pv(x[0], x[1], x[2], x[3], r.when)
	case "pmt":
		return Pmt(x[0], x[1], x[2], x[3], r.when)
	case "nper":
		return Nper(x[0], x[1], x[2], x[3], r.when)
	case "rate":
		return Rate(x[0], x[1], x[2], x[3], r.when)
	case "ipmt":
		return Ipmt(x[0], uint32(r.args[1]), x[2], x[3], x[4], r.when)
	case "ppmt":
		return Ppmt(x[0], uint32(r.args[1]), x[2], x[3], x[4], r.when)
	case "npv":
		return Npv(x[0], x[1:])
	case "irr":
		return Irr(x)
	}
	return Mirr(x[2:], x[0], x[1])
}

// Given fresh TVM points, when Go pure replays them, then each result is within the oracle tolerance and one ulp of Rust.
func TestFreshTVMParity(t *testing.T) {
	counts := map[string]int{}
	for _, r := range readFresh(t, "../target/sverif/fresh_rust.tsv") {
		var got float64
		var err error
		eps := math.Pow(2, -52)
		if r.kind == "f32" {
			var g float32
			g, err = freshCall[float32](r)
			got, eps = float64(g), math.Pow(2, -23)
		} else {
			got, err = freshCall[float64](r)
		}
		if err != nil {
			t.Fatalf("%s %s %s: %v", r.kind, r.name, r.id, err)
		}
		if math.Abs(got-r.o) > r.k*eps*r.scale {
			t.Errorf("%s %s %s: got %v oracle %v", r.kind, r.name, r.id, got, r.o)
		}
		// Sum and solver functions may differ from Rust by more than one ulp (see docs/sverif/report.md);
		// they must stay within the oracle row tolerance. Closed forms must stay within one ulp.
		iterative := r.name == "npv" || r.name == "irr" || r.name == "rate" || r.name == "mirr"
		if freshUlps(r.kind, got, r.rust) > 1 && (!iterative || math.Abs(got-r.rust) > r.k*eps*r.scale) {
			t.Errorf("%s %s %s: got %v rust %v", r.kind, r.name, r.id, got, r.rust)
		}
		counts[r.kind+r.name]++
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
