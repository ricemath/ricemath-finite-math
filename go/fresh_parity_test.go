package finitemath

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

var freshTVM = map[string]bool{"fv": true, "pv": true, "pmt": true, "nper": true, "rate": true,
	"ipmt": true, "ppmt": true, "npv": true, "irr": true, "mirr": true}

var iterative = map[string]bool{"npv": true, "irr": true, "rate": true, "mirr": true}

type freshRow struct {
	kind, name, id string
	when           When
	args           []float64
	o, scale, k    float64
}

func parseList(t *testing.T, s string) []float64 {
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

func readFresh(t *testing.T, path string) []freshRow {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var rows []freshRow
	for i, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		if i < 2 || len(f) < 8 || !freshTVM[f[1]] || f[2] == "underflow" {
			continue
		}
		k, err := strconv.ParseFloat(f[7], 64)
		if err != nil {
			t.Fatal(err)
		}
		w := WhenEnd
		if f[3] == "begin" {
			w = WhenBegin
		}
		rows = append(rows, freshRow{f[0], f[1], f[2], w, parseList(t, f[4]), parseList(t, f[5])[0], parseList(t, f[6])[0], k})
	}
	return rows
}

// readRust returns the core results written by capi/tests/fresh_parity.rs, keyed by type, function and case.
func readRust(t *testing.T, path string) map[string]float64 {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("run capi/tests/fresh_parity.rs first: %v", err)
	}
	out := map[string]float64{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		if len(f) != 4 {
			t.Fatalf("rust row %q", line)
		}
		bits, err := strconv.ParseUint(f[3], 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[f[0]+"/"+f[1]+"/"+f[2]] = math.Float64frombits(bits)
	}
	return out
}

func ulpKey64(v float64) uint64 {
	b := math.Float64bits(v)
	if b>>63 == 1 {
		return ^b
	}
	return b | 1<<63
}

func ulpKey32(v float32) uint32 {
	b := math.Float32bits(v)
	if b>>31 == 1 {
		return ^b
	}
	return b | 1<<31
}

// FreshUlps is the distance in units in the last place at the precision named by kind.
func FreshUlps(kind string, a, b float64) uint64 {
	if kind == "f32" {
		x, y := ulpKey32(float32(a)), ulpKey32(float32(b))
		if x > y {
			x, y = y, x
		}
		return uint64(y - x)
	}
	x, y := ulpKey64(a), ulpKey64(b)
	if x > y {
		x, y = y, x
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
	rows := readFresh(t, "../tests/sverif/generated/fresh_points.tsv")
	rust := readRust(t, "../target/sverif/fresh_rust.tsv")
	counts := map[string]int{}
	wide := 0
	for _, r := range rows {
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
		want, ok := rust[r.kind+"/"+r.name+"/"+r.id]
		if !ok {
			t.Fatalf("%s %s %s: no Rust result", r.kind, r.name, r.id)
		}
		if FreshUlps(r.kind, got, want) > 1 {
			// Sum and solver functions may differ from Rust by more than one ulp (measured, see docs/sverif/report.md);
			// they must stay within the oracle row tolerance. Closed forms must stay within one ulp.
			if !iterative[r.name] || math.Abs(got-want) > r.k*eps*r.scale {
				t.Errorf("%s %s %s: got %v rust %v", r.kind, r.name, r.id, got, want)
			}
			wide++
		}
		counts[r.kind+r.name]++
	}
	t.Logf("%d points beyond one ulp of Rust, all in sum and solver functions", wide)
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
