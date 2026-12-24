package finitemath

import (
	"bytes"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// The standalone module cannot reach ../tests, so it replays a copy of the
// canonical table; this test fails on any byte difference.
func TestUncertainReferenceCopyEqual(t *testing.T) {
	canon, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("canonical table not present (standalone module)")
	}
	cp, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canon, cp) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func refFloats(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func refExtra(extra, key string) uint32 {
	for _, p := range strings.Split(extra, ",") {
		if v, ok := strings.CutPrefix(p, key+"="); ok {
			n, err := strconv.ParseUint(v, 10, 32)
			if err != nil {
				return 0
			}
			return uint32(n)
		}
	}
	return 0
}

func refWhen(extra string) When {
	if refExtra(extra, "when") == 1 {
		return WhenBegin
	}
	return WhenEnd
}

func refClose(got, want float64) bool {
	return math.Abs(got-want) <= 1e-9*math.Abs(want)+1e-12
}

// Replay of every row: gradient and std_dev of Propagate, and std_dev of the U form.
func TestUncertainReferenceReplay(t *testing.T) { //nolint:funlen,gocyclo // one case per function name
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		c := strings.Split(line, "\t")
		fn, extra := c[0], c[1]
		x, sd := refFloats(t, c[2]), refFloats(t, c[3])
		wantG, wantSD := refFloats(t, c[4]), refFloats(t, c[5])[0]
		m := measured(x, sd)
		w, per, mm := refWhen(extra), refExtra(extra, "per"), refExtra(extra, "m")
		var p Propagated
		var u Uncertain
		var e1, e2 error
		switch fn {
		case "simple_interest":
			p, e1 = SimpleInterestPropagate(x, sd, nil)
			u, e2 = SimpleInterestU(m[0], m[1], m[2])
		case "compound_amount":
			p, e1 = CompoundAmountPropagate(x, sd, nil, mm)
			u, e2 = CompoundAmountU(m[0], m[1], mm, m[2])
		case "continuous_amount":
			p, e1 = ContinuousAmountPropagate(x, sd, nil)
			u, e2 = ContinuousAmountU(m[0], m[1], m[2])
		case "effective_rate":
			p, e1 = EffectiveRatePropagate(x, sd, nil, mm)
			u, e2 = EffectiveRateU(m[0], mm)
		case "nominal_rate":
			p, e1 = NominalRatePropagate(x, sd, nil, mm)
			u, e2 = NominalRateU(m[0], mm)
		case "time_to_multiple":
			p, e1 = TimeToMultiplePropagate(x, sd, nil)
			u, e2 = TimeToMultipleU(m[0], m[1])
		case "fv":
			p, e1 = FvPropagate(x, sd, nil, w)
			u, e2 = FvU(m[0], m[1], m[2], m[3], w)
		case "pv":
			p, e1 = PvPropagate(x, sd, nil, w)
			u, e2 = PvU(m[0], m[1], m[2], m[3], w)
		case "pmt":
			p, e1 = PmtPropagate(x, sd, nil, w)
			u, e2 = PmtU(m[0], m[1], m[2], m[3], w)
		case "nper":
			p, e1 = NperPropagate(x, sd, nil, w)
			u, e2 = NperU(m[0], m[1], m[2], m[3], w)
		case "rate":
			p, e1 = RatePropagate(x, sd, nil, w)
			u, e2 = RateU(m[0], m[1], m[2], m[3], w)
		case "ipmt":
			p, e1 = IpmtPropagate(x, sd, nil, per, w)
			u, e2 = IpmtU(m[0], per, m[1], m[2], m[3], w)
		case "ppmt":
			p, e1 = PpmtPropagate(x, sd, nil, per, w)
			u, e2 = PpmtU(m[0], per, m[1], m[2], m[3], w)
		case "sum_of_years_digits":
			life, period := refExtra(extra, "life"), refExtra(extra, "period")
			p, e1 = SumOfYearsDigitsPropagate(x, sd, nil, life, period)
			u, e2 = SumOfYearsDigitsU(m[0], m[1], life, period)
		default:
			t.Fatalf("unknown reference function %q", fn)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s: %v %v", line, e1, e2)
		}
		if len(p.Gradient) != len(wantG) {
			t.Fatalf("%s: gradient length %d", line, len(p.Gradient))
		}
		for i, g := range p.Gradient {
			if !refClose(g, wantG[i]) {
				t.Errorf("%s: gradient %d: %g vs %g", line, i, g, wantG[i])
			}
		}
		if !refClose(p.Output.StdDev, wantSD) || !refClose(u.StdDev, wantSD) {
			t.Errorf("%s: std_dev %g / %g vs %g", line, p.Output.StdDev, u.StdDev, wantSD)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(u.Value) {
			t.Errorf("%s: value differs between U and Propagate", line)
		}
		rows++
	}
	if rows != 53 {
		t.Fatalf("replayed %d rows, want 53", rows)
	}
}
