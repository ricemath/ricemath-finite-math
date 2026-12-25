package finitemath

import "math"

// Bond holds the terms of a bond. The functions check them.
type Bond[T Float] struct {
	Face               T      // face value, greater than 0
	CouponRate         T      // coupon rate a year, at least 0
	Frequency          uint32 // coupons a year, at least 1
	Periods            uint32 // coupons left, at least 1
	Redemption         T      // redemption value paid with the last coupon, at least 0
	NextCouponFraction T      // fraction of a period to the next coupon, 0 < w <= 1
}

// BondPrice holds the prices of a bond at one yield.
type BondPrice[T Float] struct {
	Dirty, Accrued, Clean T
}

// BondDuration holds the yield risk measures of a bond.
type BondDuration[T Float] struct {
	Macaulay, Modified, Convexity, PriceChange1bp T
}

func checkBond[T Float](b *Bond[T]) error {
	if err := checkPositive("face", b.Face); err != nil {
		return err
	}
	if err := checkNonNegative("coupon_rate", b.CouponRate); err != nil {
		return err
	}
	if err := checkNonNegative("redemption", b.Redemption); err != nil {
		return err
	}
	if err := check(b.Frequency >= 1, "frequency", "must be at least 1"); err != nil {
		return err
	}
	if err := check(b.Periods >= 1, "periods", "must be at least 1"); err != nil {
		return err
	}
	w := b.NextCouponFraction
	return check(w > 0 && w <= 1, "next_coupon_fraction", "must be in (0, 1]")
}

func checkBondYield[T Float](b *Bond[T], y T) (T, error) {
	if !isFinite(y) {
		return 0, check(false, "yield", "must be finite")
	}
	i := y / T(b.Frequency)
	if i <= -1 {
		return 0, check(false, "yield", "must be greater than -frequency")
	}
	return i, nil
}

func bondG[T Float](z T) T {
	if z == 0 {
		return 1
	}
	return expm1T(z) / z
}

// Coefficients B(2j) / (2j)! for j = 1..10 (Bernoulli numbers).
var bondKSeries = [10]float64{
	0.083_333_333_333_333_33,
	-0.001_388_888_888_888_889,
	3.306_878_306_878_307e-5,
	-8.267_195_767_195_768e-7,
	2.087_675_698_786_81e-8,
	-5.284_190_138_687_493e-10,
	1.338_253_653_068_467_9e-11,
	-3.389_680_296_322_582_7e-13,
	8.586_062_056_277_845e-15,
	-2.174_868_698_558_062e-16,
}

// bondHK returns h(z) = 1/expm1(z) - 1/z and k(z) = (h(z) + 1/2) / z, both smooth at 0.
func bondHK[T Float](z T) (h, k T) {
	if absT(z) < 1 {
		z2 := T(z * z)
		for j := len(bondKSeries) - 1; j >= 0; j-- {
			k = T(k*z2) + T(bondKSeries[j])
		}
		return T(-0.5) + T(z*k), k
	}
	h = 1/expm1T(z) - 1/z
	return h, (h + T(0.5)) / z
}

func bondHP[T Float](z T) T {
	h, k := bondHK(z)
	return T(0.5) - T((z+2)*k) - T(h*h)
}

// bondMoments returns, with x = ln(1 + y/f): the price, -dP/dx and d2P/dx2 (unchecked).
func bondMoments[T Float](b *Bond[T], x T) (p, q1, q2 T) {
	n := T(b.Periods)
	w := b.NextCouponFraction
	coupon := T(b.Face*b.CouponRate) / T(b.Frequency)
	nx := T(n * x)
	s := T(T(expT(T(-w*x))*n)*bondG(-nx)) / bondG(-x)
	hn, _ := bondHK(nx)
	h1, _ := bondHK(x)
	m := T(n*hn) - h1
	mp := T(T(n*n)*bondHP(nx)) - bondHP(x)
	s1 := T(s * (w - m))
	s2 := T(s * (T((w-m)*(w-m)) + mp))
	tau := w + n - 1
	e := expT(T(-tau * x))
	p = T(coupon*s) + T(b.Redemption*e)
	q1 = T(coupon*s1) + T(T(b.Redemption*tau)*e)
	q2 = T(coupon*s2) + T(T(T(b.Redemption*tau)*tau)*e)
	return p, q1, q2
}

// BondPriceAt tells you what a bond is worth at a yield: dirty price, accrued interest and clean price.
// The yield is a decimal a year, compounded Frequency times a year, greater than -Frequency.
// It returns an InvalidInputError for a term or the yield outside its range and a NoValueError
// if the result is not finite.
func BondPriceAt[T Float](bond Bond[T], yield T) (BondPrice[T], error) {
	if err := checkBond(&bond); err != nil {
		return BondPrice[T]{}, err
	}
	i, err := checkBondYield(&bond, yield)
	if err != nil {
		return BondPrice[T]{}, err
	}
	p, _, _ := bondMoments(&bond, ln1pT(i))
	dirty, err := value(p)
	if err != nil {
		return BondPrice[T]{}, err
	}
	accrued := T(T(bond.Face*bond.CouponRate)/T(bond.Frequency)) * (1 - bond.NextCouponFraction)
	return BondPrice[T]{Dirty: dirty, Accrued: accrued, Clean: dirty - accrued}, nil
}

// bondYieldBracket finds a bracket [lo, hi] of the log growth factor in which the price falls
// through dirtyPrice, or a NoSolutionError.
func bondYieldBracket[T Float](bond *Bond[T], dirtyPrice T) (lo, hi T, err error) {
	noRoot := &NoSolutionError{Reason: "no yield gives this price"}
	price := func(x T) (T, error) {
		p, _, _ := bondMoments(bond, x)
		if math.IsNaN(float64(p)) {
			return 0, &NoValueError{Reason: "price is not a number"}
		}
		return p, nil
	}
	lo = T(-0.5)
	for {
		p, err := price(lo)
		if err != nil {
			return 0, 0, err
		}
		if p > dirtyPrice {
			break
		}
		lo += lo
		if lo < -80 {
			return 0, 0, noRoot
		}
	}
	hi = T(0.5)
	for {
		p, err := price(hi)
		if err != nil {
			return 0, 0, err
		}
		if p < dirtyPrice {
			break
		}
		hi += hi
		if hi > 700 {
			return 0, 0, noRoot
		}
	}
	return lo, hi, nil
}

// BondYield tells you the yield at which a bond has the given dirty price.
// It returns an InvalidInputError for a term or the price outside its range, or a bond with no
// cash flow, and a NoSolutionError if no yield in the bracket gives the price.
func BondYield[T Float](dirtyPrice T, bond Bond[T]) (T, error) {
	if err := checkBond(&bond); err != nil {
		return 0, err
	}
	if err := checkPositive("dirty_price", dirtyPrice); err != nil {
		return 0, err
	}
	if bond.CouponRate == 0 && bond.Redemption == 0 {
		return 0, check(false, "redemption", "a bond with no cash flow has no yield")
	}
	lo, hi, err := bondYieldBracket(&bond, dirtyPrice)
	if err != nil {
		return 0, err
	}
	eps := epsilon[T]()
	x := T(0.5) * (lo + hi)
	for range 200 {
		p, q1, _ := bondMoments(&bond, x)
		if p == dirtyPrice {
			break
		}
		if p > dirtyPrice {
			lo = x
		} else {
			hi = x
		}
		next := x + (p-dirtyPrice)/q1
		if next <= lo || next >= hi || math.IsNaN(float64(next)) {
			next = T(0.5) * (lo + hi)
		}
		step := absT(next - x)
		x = next
		if step <= T(2*eps)*absT(x)+T(eps*eps) {
			break
		}
	}
	return value(T(bond.Frequency) * expm1T(x))
}

// BondDurationAt tells you how sensitive a bond price is to the yield: Macaulay and modified
// duration in years, convexity in years squared and the first-order price change for a rise
// of the yield by 1 basis point in currency units.
// Errors are those of BondPriceAt; a price of 0 gives a NoValueError.
func BondDurationAt[T Float](bond Bond[T], yield T) (BondDuration[T], error) {
	if err := checkBond(&bond); err != nil {
		return BondDuration[T]{}, err
	}
	i, err := checkBondYield(&bond, yield)
	if err != nil {
		return BondDuration[T]{}, err
	}
	p, q1, p2 := bondMoments(&bond, ln1pT(i))
	f := T(bond.Frequency)
	if _, err := value(p); err != nil {
		return BondDuration[T]{}, err
	}
	if p == 0 {
		return BondDuration[T]{}, &NoValueError{Reason: "price is 0"}
	}
	macaulay := q1 / T(f*p)
	q := 1 / (1 + i)
	modified := T(macaulay * q)
	convexity := T(T(q*q)*(p2+q1)) / T(T(f*f)*p)
	change := T(T(-modified*p) * T(1e-4))
	var out BondDuration[T]
	for _, s := range []struct {
		v   T
		dst *T
	}{{macaulay, &out.Macaulay}, {modified, &out.Modified}, {convexity, &out.Convexity}, {change, &out.PriceChange1bp}} {
		v, err := value(s.v)
		if err != nil {
			return BondDuration[T]{}, err
		}
		*s.dst = v
	}
	return out, nil
}

// ZeroCouponPrice tells you what a bond without coupons is worth: face (1 + y/f)^(-f t).
// It returns an InvalidInputError for an argument outside its range and a NoValueError
// if the result is not finite.
func ZeroCouponPrice[T Float](face, yield T, frequency uint32, years T) (T, error) {
	if err := checkPositive("face", face); err != nil {
		return 0, err
	}
	if err := checkNonNegative("years", years); err != nil {
		return 0, err
	}
	if err := check(frequency >= 1, "frequency", "must be at least 1"); err != nil {
		return 0, err
	}
	f := T(frequency)
	if err := check(isFinite(yield) && yield/f > -1, "yield_rate", "must be finite and greater than -frequency"); err != nil {
		return 0, err
	}
	return value(T(face * expT(T(T(-f*years)*ln1pT(yield/f)))))
}

// ZeroCouponYield tells you the yield of a bond without coupons: f ((F/P)^(1/(f t)) - 1).
// It returns an InvalidInputError for an argument outside its range and a NoValueError
// if the result is not finite.
func ZeroCouponYield[T Float](price, face T, frequency uint32, years T) (T, error) {
	if err := checkPositive("price", price); err != nil {
		return 0, err
	}
	if err := checkPositive("face", face); err != nil {
		return 0, err
	}
	if err := checkPositive("years", years); err != nil {
		return 0, err
	}
	if err := check(frequency >= 1, "frequency", "must be at least 1"); err != nil {
		return 0, err
	}
	f := T(frequency)
	return value(f * expm1T(lnT(face/price)/T(f*years)))
}
