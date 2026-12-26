package finitemath

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// fixtureLines reads the rows of one kind from a reference file of tests/fixtures, in place.
func fixtureLines(t *testing.T, file, kind string) [][]string {
	t.Helper()
	raw := repoFile(t, "tests/fixtures/"+file)
	var out [][]string
	for _, l := range strings.Split(string(raw), "\n") {
		if strings.HasPrefix(l, kind+"\t") {
			out = append(out, strings.Split(l, "\t")[1:])
		}
	}
	return out
}

func bondRows(t *testing.T, kind string) [][]float64 {
	t.Helper()
	lines := fixtureLines(t, "bonds.tsv", kind)
	out := make([][]float64, 0, len(lines))
	for _, f := range lines {
		r := make([]float64, len(f))
		for i, s := range f {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			r[i] = v
		}
		out = append(out, r)
	}
	return out
}

func bondOf(r []float64) Bond[float64] {
	return Bond[float64]{
		Face: r[0], CouponRate: r[1], Frequency: uint32(r[2]), Periods: uint32(r[3]),
		Redemption: r[4], NextCouponFraction: r[5],
	}
}

func relErr(y, o float64) float64 { return math.Abs(y-o) / math.Max(math.Abs(o), 1e-300) }

const eps64 = 0x1p-52

func TestBondPriceAndDurationReplay(t *testing.T) {
	rows := bondRows(t, "price")
	if len(rows) <= 150 {
		t.Fatalf("only %d rows", len(rows))
	}
	for _, r := range rows {
		b := bondOf(r)
		p, err := BondPriceAt(b, r[6])
		if err != nil {
			t.Fatal(r, err)
		}
		for i, pair := range [][2]float64{{p.Dirty, r[7]}, {p.Accrued, r[8]}, {p.Clean, r[9]}} {
			if e := relErr(pair[0], pair[1]) / eps64; e > 16 {
				t.Errorf("price part %d: %v error %g eps", i, r, e)
			}
		}
		d, err := BondDurationAt(b, r[6])
		if err != nil {
			t.Fatal(r, err)
		}
		for i, pair := range [][2]float64{{d.Macaulay, r[10]}, {d.Modified, r[11]}, {d.Convexity, r[12]}, {d.PriceChange1bp, r[13]}} {
			if e := relErr(pair[0], pair[1]) / eps64; e > 256 {
				t.Errorf("duration part %d: %v error %g eps", i, r, e)
			}
		}
	}
}

func TestBondYieldReplayAndRoundTrip(t *testing.T) {
	for _, r := range bondRows(t, "yield") {
		b := bondOf(r)
		y, err := BondYield(r[6], b)
		if err != nil {
			t.Fatal(r, err)
		}
		d, err := BondDurationAt(b, r[7])
		if err != nil {
			t.Fatal(err)
		}
		scale := math.Abs(r[7]) + 1/d.Modified
		if e := math.Abs(y-r[7]) / (eps64 * scale); e > 16 {
			t.Errorf("yield %v: error %g eps*scale", r, e)
		}
	}
	for _, r := range bondRows(t, "price") {
		if r[6] <= -0.015 || r[3] >= 100 {
			continue
		}
		b := bondOf(r)
		p, perr := BondPriceAt(b, r[6])
		if perr != nil {
			t.Fatal(perr)
		}
		y, err := BondYield(p.Dirty, b)
		if err != nil || math.Abs(y-r[6]) > 1e-9*(1+math.Abs(r[6])) {
			t.Errorf("roundtrip %v: %g %v", r, y, err)
		}
	}
}

func TestZeroCouponReplay(t *testing.T) {
	for _, r := range bondRows(t, "zero") {
		f := uint32(r[1])
		p, err := ZeroCouponPrice(r[0], r[3], f, r[2])
		if err != nil {
			t.Fatal(err)
		}
		if e := relErr(p, r[4]) / eps64; e > 16 {
			t.Errorf("zero price %v: %g eps", r, e)
		}
		y, err := ZeroCouponYield(r[4], r[0], f, r[2])
		if err != nil {
			t.Fatal(err)
		}
		if e := math.Abs(y-r[5]) / (eps64 * (math.Abs(r[5]) + 1/r[2])); e > 16 {
			t.Errorf("zero yield %v: %g eps*scale", r, e)
		}
	}
}

func TestBondInvalidInputs(t *testing.T) {
	good := Bond[float64]{Face: 100, CouponRate: 0.05, Frequency: 2, Periods: 10, Redemption: 100, NextCouponFraction: 1}
	bad := good
	bad.NextCouponFraction = 0
	if _, err := BondPriceAt(bad, 0.05); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("w = 0: %v", err)
	}
	if _, err := BondPriceAt(good, -2); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("yield -2: %v", err)
	}
	if _, err := BondDurationAt(good, math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NaN yield: %v", err)
	}
	if _, err := BondYield(-1, good); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("price -1: %v", err)
	}
	if _, err := ZeroCouponPrice(100.0, 0.05, 0, 2); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("frequency 0: %v", err)
	}
	if _, err := ZeroCouponYield(90.0, 100, 1, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("years 0: %v", err)
	}
	if _, err := BondYield(1e300, good); !errors.Is(err, ErrNoSolution) {
		t.Errorf("unreachable price: %v", err)
	}
}

func TestBondPar(t *testing.T) {
	b := Bond[float64]{Face: 100, CouponRate: 0.05, Frequency: 2, Periods: 10, Redemption: 100, NextCouponFraction: 1}
	p, err := BondPriceAt(b, 0.05)
	if err != nil || math.Abs(p.Dirty-100) > 1e-12 || p.Accrued != 0 {
		t.Errorf("par: %+v %v", p, err)
	}
	b32 := Bond[float32]{Face: 100, CouponRate: 0.05, Frequency: 2, Periods: 10, Redemption: 100, NextCouponFraction: 1}
	p32, err := BondPriceAt(b32, 0.05)
	if err != nil || math.Abs(float64(p32.Dirty)-100) > 1e-3 {
		t.Errorf("par f32: %+v %v", p32, err)
	}
}

func dateOf(t *testing.T, s []string) Date {
	t.Helper()
	year, err := strconv.ParseInt(s[0], 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	month, err := strconv.ParseUint(s[1], 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	day, err := strconv.ParseUint(s[2], 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return Date{Year: int32(year), Month: uint32(month), Day: uint32(day)}
}

func sameFraction(t *testing.T, f DayCountFactor[float64], expected string) {
	t.Helper()
	ps, qs, _ := strings.Cut(expected, "/")
	p, err := strconv.ParseInt(ps, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	q, err := strconv.ParseInt(qs, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	if f.Numerator*q != p*f.Denominator {
		t.Fatalf("%+v vs %s", f, expected)
	}
	exact := float64(p) / float64(q)
	if math.Abs(f.Factor-exact) > 4*eps64*math.Abs(exact) {
		t.Fatalf("%+v vs %s", f, expected)
	}
}

func TestDayCountReplay(t *testing.T) {
	pairs := fixtureLines(t, "daycount.tsv", "pair")
	if len(pairs) != 2000 {
		t.Fatalf("%d pairs", len(pairs))
	}
	conv := []Convention{Thirty360BondBasis, Thirty360European, Actual360, Actual365Fixed, Actual364, ActualActualIsda}
	for _, r := range pairs {
		a, b := dateOf(t, r[0:3]), dateOf(t, r[3:6])
		days, err := DaysBetween(a, b)
		want, perr := strconv.ParseInt(r[6], 10, 64)
		if perr != nil {
			t.Fatal(perr)
		}
		if err != nil || days != want {
			t.Fatalf("days %v: %d %v", r, days, err)
		}
		if back, berr := DaysBetween(b, a); berr != nil || back != -want {
			t.Fatalf("reverse days %v", r)
		}
		for k, c := range conv {
			f, err := DayCountFactorOf[float64](a, b, c, nil)
			if err != nil {
				t.Fatal(err)
			}
			sameFraction(t, f, r[7+k])
		}
	}
	icma := fixtureLines(t, "daycount.tsv", "icma")
	if len(icma) != 300 {
		t.Fatalf("%d icma rows", len(icma))
	}
	for _, r := range icma {
		a, b, n := dateOf(t, r[0:3]), dateOf(t, r[3:6]), dateOf(t, r[6:9])
		fr, perr := strconv.ParseUint(r[9], 10, 32)
		if perr != nil {
			t.Fatal(perr)
		}
		f, err := DayCountFactorOf[float64](a, b, ActualActualIcma, &IcmaPeriod{NextCoupon: n, Frequency: uint32(fr)})
		if err != nil {
			t.Fatal(err)
		}
		sameFraction(t, f, r[10])
	}
}

func TestDayCountInvalidInputs(t *testing.T) {
	a, b := Date{2024, 1, 1}, Date{2024, 3, 1}
	if !IsLeapYear(2000) || IsLeapYear(1900) || !IsLeapYear(2024) || IsLeapYear(2023) {
		t.Error("leap years")
	}
	if _, err := DaysBetween(Date{2024, 2, 30}, b); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("30 February: %v", err)
	}
	if _, err := DaysBetween(Date{0, 1, 1}, b); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("year 0: %v", err)
	}
	if _, err := DayCountFactorOf[float64](b, a, Actual360, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("end before start: %v", err)
	}
	if _, err := DayCountFactorOf[float64](a, b, ActualActualIcma, &IcmaPeriod{Date{2024, 7, 1}, 0}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("frequency 0: %v", err)
	}
	if _, err := DayCountFactorOf[float64](a, b, ActualActualIcma, &IcmaPeriod{Date{2024, 2, 1}, 2}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("coupon before end: %v", err)
	}
	if _, err := DayCountFactorOf[float64](a, b, ActualActualIcma, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("no icma terms: %v", err)
	}
	f, err := DayCountFactorOf[float64](Date{2024, 1, 31}, Date{2024, 3, 31}, Thirty360BondBasis, nil)
	if err != nil || f.Numerator != 60 || f.Denominator != 360 {
		t.Errorf("30/360: %+v %v", f, err)
	}
}
