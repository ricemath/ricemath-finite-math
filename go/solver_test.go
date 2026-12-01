package finitemath

import (
	"errors"
	"math"
	"testing"
)

func mustBits(t *testing.T, got, want float64) {
	t.Helper()
	if math.Float64bits(got) != math.Float64bits(want) {
		t.Fatalf("got %v (%x) want %v (%x)", got, math.Float64bits(got), want, math.Float64bits(want))
	}
}

func mustBits32(t *testing.T, got, want float32) {
	t.Helper()
	if math.Float32bits(got) != math.Float32bits(want) {
		t.Fatalf("got %v (%x) want %v (%x)", got, math.Float32bits(got), want, math.Float32bits(want))
	}
}

func noSolution(err error) (string, bool) {
	var target *NoSolutionError
	if errors.As(err, &target) && errors.Is(err, ErrNoSolution) {
		return target.Reason, true
	}
	return "", false
}

func TestRefineFindsASimpleRoot(t *testing.T) {
	r := refine(func(x float64) float64 { return x*x - 2 }, 1, 2, -1, 2)
	if math.Abs(r-math.Sqrt2) > 4*epsilon[float64]() {
		t.Fatalf("%v", r)
	}
}

func TestNearestRootPicksTheSmallestMagnitude(t *testing.T) {
	r, err := nearestRoot(func(rate float64) float64 {
		return -100 + 230/(1+rate) - 132/((1+rate)*(1+rate))
	})
	if err != nil || math.Abs(r-0.1) > 1e-14 {
		t.Fatalf("%v %v", r, err)
	}
	g, err := nearestRoot(func(rate float32) float32 { return -100 + 50/(1+rate) })
	if err != nil || math.Abs(float64(g+0.5)) > 1e-6 {
		t.Fatalf("%v %v", g, err)
	}
}

func TestNearestRootReportsNoSolution(t *testing.T) {
	_, err := nearestRoot(func(r float64) float64 { return 1 + r*r })
	if _, ok := noSolution(err); !ok {
		t.Fatal(err)
	}
	r, err := nearestRoot(func(x float64) float64 { return x * 3 })
	if err != nil {
		t.Fatal(err)
	}
	mustBits(t, r, 0)
}

func TestRefineIllinoisAndThirdStepTrace(t *testing.T) {
	var seen [4]float64
	calls := 0
	r := refine(func(x float64) float64 {
		if calls >= len(seen) {
			t.Fatalf("call %d", calls+1)
		}
		seen[calls] = x
		calls++
		if x < 4 {
			return -1
		}
		return 0
	}, 1, 5, -1, 3)
	want := [4]float64{2, 11.0 / 4, 31.0 / 8, 253.0 / 56}
	if calls != len(want) {
		t.Fatalf("calls %d %v", calls, seen)
	}
	for i := range want {
		mustBits(t, seen[i], want[i])
	}
	mustBits(t, r, 253.0/56)
}

func TestRefineNanAndExactZeroStopAtTheIntersection(t *testing.T) {
	for _, residual := range []float64{math.NaN(), 0} {
		calls := 0
		r := refine(func(x float64) float64 {
			calls++
			mustBits(t, x, 2)
			return residual
		}, 1, 5, -1, 3)
		mustBits(t, r, 2)
		if calls != 1 {
			t.Fatalf("calls %d", calls)
		}
	}
}

func TestRefineToleranceAndEndpointTies(t *testing.T) {
	eps := epsilon[float64]()
	for _, ab := range [][2]float64{{1 - 4*eps, 1}, {-1, -1 + 4*eps}} {
		a, b := ab[0], ab[1]
		for _, c := range [][3]float64{{-1, 1, a}, {-2, 1, b}, {0, 1, a}, {-1, 0, b}} {
			r := refine(func(float64) float64 { panic("tolerance already reached") }, a, b, c[0], c[1])
			mustBits(t, r, c[2])
		}
	}
}

func TestRefineCubicAndLineHaveExactRoots(t *testing.T) {
	for _, c := range [][3]float64{{-4, 2, -2}, {1, 4, 2}} {
		calls := 0
		r := refine(func(x float64) float64 {
			calls++
			return x - c[2]
		}, c[0], c[1], c[0]-c[2], c[1]-c[2])
		mustBits(t, r, c[2])
		if calls != 1 {
			t.Fatalf("calls %d", calls)
		}
	}
	r := refine(func(x float64) float64 {
		d := x - 2
		return d * d * d
	}, 1, 3, -1, 1)
	mustBits(t, r, 2)
}

func TestPickComparesBothSignsAndKeepsTheFirstTie(t *testing.T) {
	two, neg1, one := 2.0, -1.0, 1.0
	for _, c := range []struct {
		best *float64
		cand float64
		want float64
	}{
		{nil, -2, -2},
		{&two, -1, -1},
		{&neg1, 2, -1},
		{&one, -1, 1},
	} {
		mustBits(t, pick(c.best, c.cand), c.want)
	}
}

func TestNearestRootGridEndpointsAndNonfiniteValues(t *testing.T) {
	end := math.Expm1(uMaxPos)
	calls := 0
	r, err := nearestRoot(func(x float64) float64 {
		calls++
		if calls > 100 || x > end || x <= -1 {
			t.Fatalf("x %v calls %d", x, calls)
		}
		if x == end {
			return 0
		}
		return 1
	})
	if err != nil {
		t.Fatal(err)
	}
	mustBits(t, r, end)
	for _, residual := range []float64{1, math.NaN(), math.Inf(1)} {
		calls = 0
		_, err = nearestRoot(func(float64) float64 {
			calls++
			if calls > 100 {
				t.Fatalf("calls %d", calls)
			}
			return residual
		})
		reason, ok := noSolution(err)
		if !ok || reason != "the equation has no sign change on the search grid" {
			t.Fatalf("%v", err)
		}
	}
}

func TestRefineRoundedMidpointsAndSecantEndpoints(t *testing.T) {
	tiny := math.Float64frombits(1)
	for _, ab := range [][2]float64{{tiny, tiny * 2}, {tiny * 2, tiny * 3}} {
		r := refine(func(float64) float64 { panic("midpoint is an endpoint") }, ab[0], ab[1], -1, 2)
		mustBits(t, r, ab[0])
	}
	for _, ends := range [][2]float64{{0, 1}, {-1, 0}} {
		calls := 0
		r := refine(func(x float64) float64 {
			calls++
			mustBits(t, x, 0.5)
			return math.NaN()
		}, 0, 1, ends[0], ends[1])
		mustBits(t, r, 0.5)
		if calls != 1 {
			t.Fatalf("calls %d", calls)
		}
	}
}

func TestRefineHalvesTheLowerResidualAfterRepeatedUpperUpdates(t *testing.T) {
	var seen [4]float64
	calls := 0
	r := refine(func(x float64) float64 {
		if calls >= len(seen) {
			t.Fatalf("call %d", calls+1)
		}
		seen[calls] = x
		calls++
		if x > 2 {
			return 1
		}
		return 0
	}, 1, 5, -3, 1)
	want := [4]float64{4, 13.0 / 4, 17.0 / 8, 83.0 / 56}
	if calls != len(want) {
		t.Fatalf("calls %d %v", calls, seen)
	}
	for i := range want {
		mustBits(t, seen[i], want[i])
	}
	mustBits(t, r, 83.0/56)
}

func TestRefineHalfWidthEqualityDoesNotForceBisection(t *testing.T) {
	calls := 0
	r := refine(func(x float64) float64 {
		calls++
		switch calls {
		case 1:
			if x != 2 {
				t.Fatalf("first %v", x)
			}
			return -1.5
		case 2:
			if x != 3 {
				t.Fatalf("second %v", x)
			}
			return -3
		case 3:
			mustBits(t, x, 13.0/3)
			return 0
		default:
			t.Fatal("root already found")
			return 0
		}
	}, 1, 5, -1, 3)
	mustBits(t, r, 13.0/3)
	if calls != 3 {
		t.Fatalf("calls %d", calls)
	}
}

func TestRefineChecksProgressAfterLaterThirdSteps(t *testing.T) {
	calls := 0
	previous := 0.0
	r := refine(func(x float64) float64 {
		calls++
		if calls > 9 {
			t.Fatalf("call %d", calls)
		}
		if calls == 9 {
			mustBits(t, x, (previous+5)/2)
			return math.NaN()
		}
		previous = x
		if x < 3 {
			return -1
		}
		return -1.0 / 1024
	}, 1, 5, -1, 3)
	if r <= 4 || r >= 5 || calls != 9 {
		t.Fatalf("r %v calls %d", r, calls)
	}
}

func TestRefinePreservesTheSignComparisonAfterHalvingUnderflows(t *testing.T) {
	calls := 0
	r := refine(func(x float64) float64 {
		calls++
		switch calls {
		case 1:
			if x != 3 {
				t.Fatalf("first %v", x)
			}
			return 1
		case 2:
			if x != 2 {
				t.Fatalf("second %v", x)
			}
			return 1
		case 3:
			if x != 1.5 {
				t.Fatalf("third %v", x)
			}
			return 1
		case 4:
			mustBits(t, x, 1.75)
			return math.NaN()
		default:
			t.Fatal("non-finite residual already reached")
			return 0
		}
	}, 1, 5, -math.Float64frombits(1), 1)
	mustBits(t, r, 1.75)
	if calls != 4 {
		t.Fatalf("calls %d", calls)
	}
}

func TestMutantsExactZeroRatesKeepPositiveZeroBits(t *testing.T) {
	r, err := Irr([]float64{-1, 1})
	if err != nil {
		t.Fatal(err)
	}
	mustBits(t, r, 0)
	r32, err := Irr([]float32{-1, 1})
	if err != nil {
		t.Fatal(err)
	}
	mustBits32(t, r32, 0)
	for _, when := range []When{WhenEnd, WhenBegin} {
		y, err := Rate(1.0, -1.0, 1.0, 0.0, when)
		if err != nil {
			t.Fatal(err)
		}
		mustBits(t, y, 0)
		z, err := Rate[float32](1, -1, 1, 0, when)
		if err != nil {
			t.Fatal(err)
		}
		mustBits32(t, z, 0)
	}
}

func TestMutantsPublicEquationsWithoutRootsPreserveErrorDetails(t *testing.T) {
	_, err := Rate(1.0, 0.0, 1.0, 1.0, WhenEnd)
	reason, ok := noSolution(err)
	if !ok || reason != "the equation has no sign change on the search grid" {
		t.Fatal(err)
	}
	_, err = Irr([]float64{1, -2, 2})
	reason, ok = noSolution(err)
	if !ok || reason != "the cash flows have no root on the search grid" {
		t.Fatal(err)
	}
}

func TestMutantsIrrSelectsTheNearerRootOnTheNegativeSide(t *testing.T) {
	r, err := Irr([]float64{2, -5, 2})
	if err != nil {
		t.Fatal(err)
	}
	mustBits(t, r, -0.5)
	r32, err := Irr([]float32{2, -5, 2})
	if err != nil {
		t.Fatal(err)
	}
	mustBits32(t, r32, -0.5)
}
