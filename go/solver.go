package finitemath

import "math"

// The grid is in u = ln(1+r): 0 and ±u0*growth^j, up to uMaxPos and down to uMaxNeg.
const (
	u0      float64 = 1e-3
	growth  float64 = 1.25
	uMaxPos float64 = 14
	uMaxNeg float64 = 40
)

func absT[T Float](v T) T { return T(math.Abs(float64(v))) }

// refine returns a root of f in [lo, hi], where f(lo) and f(hi) have opposite signs.
// Illinois steps halve a stuck end. Every third step bisects when the bracket has not
// halved since the previous check. Stops on 0, NaN, an endpoint midpoint, or a narrow bracket.
func refine[T Float](f func(T) T, lo, hi, fLo, fHi T) T {
	half := T(0.5)
	a, b, fa, fb := lo, hi, fLo, fHi
	side := int8(0)
	last := b - a
	for step := 1; step <= 4000; step++ {
		if stopped, at := refineStop(a, b, fa, fb); stopped {
			return at
		}
		mid := a + T((b-a)*half)
		if mid <= a || mid >= b {
			break
		}
		x := refineGuess(a, b, fa, fb, mid, half, step, &last)
		fx := f(x)
		if fx == 0 || math.IsNaN(float64(fx)) {
			return x
		}
		a, b, fa, fb, side = illinoisStep(a, b, fa, fb, x, fx, side, half)
	}
	if absT(fa) <= absT(fb) {
		return a
	}
	return b
}

func refineStop[T Float](a, b, fa, fb T) (stopped bool, at T) {
	big := absT(a)
	if absT(b) > big {
		big = absT(b)
	}
	if b-a <= 4*epsilon[T]()*big {
		if absT(fa) <= absT(fb) {
			return true, a
		}
		return true, b
	}
	return false, 0
}

func refineGuess[T Float](a, b, fa, fb, mid, half T, step int, last *T) T {
	secant := (T(a*fb) - T(b*fa)) / (fb - fa)
	x := mid
	if secant > a && secant < b {
		x = secant
	}
	if step%3 == 0 {
		if b-a > *last*half {
			x = mid
		}
		*last = b - a
	}
	return x
}

func illinoisStep[T Float](a, b, fa, fb, x, fx T, side int8, half T) (nextA, nextB, nextFa, nextFb T, nextSide int8) {
	if (fx < 0) == (fa < 0) {
		a, fa = x, fx
		if side == -1 {
			fb *= half
		}
		return a, b, fa, fb, -1
	}
	b, fb = x, fx
	if side == 1 {
		fa *= half
	}
	return a, b, fa, fb, 1
}

// pick keeps the root with the smaller magnitude. An equal magnitude keeps best.
func pick[T Float](best *T, r T) T {
	if best != nil && absT(*best) <= absT(r) {
		return *best
	}
	return r
}

// nearestRoot returns the root of f with the smallest magnitude on the log-rate grid.
func nearestRoot[T Float](f func(T) T) (T, error) {
	f0 := f(0)
	if f0 == 0 {
		return 0, nil
	}
	best, ok := searchSides(f, f0)
	if !ok {
		return 0, &NoSolutionError{Reason: "the equation has no sign change on the search grid"}
	}
	return best, nil
}

func searchSides[T Float](f func(T) T, f0 T) (T, bool) {
	var best T
	set := false
	for _, sign := range []float64{1, -1} {
		r, ok := searchSide(f, f0, sign)
		if !ok {
			continue
		}
		if set {
			best = pick(&best, r)
			continue
		}
		best, set = r, true
	}
	return best, set
}

func searchSide[T Float](f func(T) T, f0 T, sign float64) (T, bool) {
	limit := uMaxNeg
	if sign > 0 {
		limit = uMaxPos
	}
	rPrev, fPrev := T(0), f0
	for u := u0; u <= limit*growth; u *= growth {
		r := expm1T(T(sign * math.Min(u, limit)))
		if r <= -1 {
			return 0, false
		}
		fr := f(r)
		if fr == 0 {
			return r, true
		}
		if signChange(fPrev, fr) {
			return bracketRoot(f, rPrev, r, fPrev, fr), true
		}
		if u >= limit {
			return 0, false
		}
		rPrev, fPrev = r, fr
	}
	return 0, false
}

func signChange[T Float](prev, next T) bool {
	return isFinite(prev) && isFinite(next) && (next < 0) != (prev < 0)
}

func bracketRoot[T Float](f func(T) T, rPrev, r, fPrev, fr T) T {
	if rPrev < r {
		return refine(f, rPrev, r, fPrev, fr)
	}
	return refine(f, r, rPrev, fr, fPrev)
}
