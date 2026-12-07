//go:build cgo

package finitemathcgo

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	fm "github.com/ricemath/ricemath-finite-math-rust/go"
)

func freshList(t *testing.T, s string) []float64 {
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

func freshLines(t *testing.T, path string) []string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("%v (run capi/tests/fresh_parity.rs first for the Rust results)", err)
	}
	return strings.Split(strings.TrimSpace(string(data)), "\n")
}

func freshUlps(a, b float64) uint64 {
	key := func(v float64) uint64 {
		b := math.Float64bits(v)
		if b>>63 == 1 {
			return ^b
		}
		return b | 1<<63
	}
	x, y := key(a), key(b)
	if x > y {
		x, y = y, x
	}
	return y - x
}

func freshCgo(name string, a []float64, when fm.When) (float64, error) {
	switch name {
	case "fv":
		return Fv(a[0], a[1], a[2], a[3], when)
	case "pv":
		return Pv(a[0], a[1], a[2], a[3], when)
	case "pmt":
		return Pmt(a[0], a[1], a[2], a[3], when)
	case "nper":
		return Nper(a[0], a[1], a[2], a[3], when)
	case "rate":
		return Rate(a[0], a[1], a[2], a[3], when)
	case "ipmt":
		return Ipmt(a[0], uint32(a[1]), a[2], a[3], a[4], when)
	case "ppmt":
		return Ppmt(a[0], uint32(a[1]), a[2], a[3], a[4], when)
	case "npv":
		return Npv(a[0], a[1:])
	case "irr":
		return Irr(a)
	}
	return Mirr(a[2:], a[0], a[1])
}

// Given fresh f64 TVM points, when Go cgo replays them, then each result is within the oracle tolerance and one ulp of Rust.
// The cgo surface is f64 only, so the f32 points are not used here.
func TestFreshTVMParityCgo(t *testing.T) {
	rust := map[string]float64{}
	for _, line := range freshLines(t, "../../target/sverif/fresh_rust.tsv") {
		f := strings.Split(line, "\t")
		bits, err := strconv.ParseUint(f[3], 16, 64)
		if err != nil || len(f) != 4 {
			t.Fatalf("rust row %q", line)
		}
		rust[f[0]+"/"+f[1]+"/"+f[2]] = math.Float64frombits(bits)
	}
	tvm := map[string]bool{"fv": true, "pv": true, "pmt": true, "nper": true, "rate": true,
		"ipmt": true, "ppmt": true, "npv": true, "irr": true, "mirr": true}
	counts := map[string]int{}
	for i, line := range freshLines(t, "../../tests/sverif/generated/fresh_points.tsv") {
		f := strings.Split(line, "\t")
		if i < 2 || len(f) < 8 || f[0] != "f64" || !tvm[f[1]] || f[2] == "underflow" {
			continue
		}
		when := fm.WhenEnd
		if f[3] == "begin" {
			when = fm.WhenBegin
		}
		o, scale := freshList(t, f[5])[0], freshList(t, f[6])[0]
		k, err := strconv.ParseFloat(f[7], 64)
		if err != nil {
			t.Fatal(err)
		}
		got, err := freshCgo(f[1], freshList(t, f[4]), when)
		if err != nil {
			t.Fatalf("%s %s: %v", f[1], f[2], err)
		}
		if math.Abs(got-o) > k*math.Pow(2, -52)*scale {
			t.Errorf("%s %s: got %v oracle %v", f[1], f[2], got, o)
		}
		if want := rust["f64/"+f[1]+"/"+f[2]]; freshUlps(got, want) > 1 {
			t.Errorf("%s %s: got %v rust %v", f[1], f[2], got, want)
		}
		counts[f[1]]++
	}
	if len(counts) != 10 {
		t.Fatalf("functions: %d", len(counts))
	}
	for name, n := range counts {
		if n != 6 {
			t.Errorf("%s: %d points", name, n)
		}
	}
}

// Given invalid inputs, when called through cgo, then the Go errors keep their type and field.
func TestFreshMappedErrorsCgo(t *testing.T) {
	_, err := Fv(-2, 12, -100, 0, fm.WhenEnd)
	var invalid *fm.InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "rate" {
		t.Fatalf("fv error: %v", err)
	}
	if _, err := Irr([]float64{1, 2, 3}); err == nil {
		t.Fatal("irr with one sign must fail")
	}
}
