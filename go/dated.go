package finitemath

import (
	"math"
	"time"
)

// The limits and steps of the rate searches, as in the Rust crate.
const (
	datedRateMin  = -0.999999
	datedRateMax  = 1.0e6
	datedAllSteps = 2000
	datedScanStep = 0.01
)

// DatedUncertain is a result with the standard deviation of independent inputs (first order).
type DatedUncertain[T Float] struct {
	Value, StdDev T
}

func noRate() error { return &NoSolutionError{Reason: "no rate found"} }

func sumAt[T Float](amounts, times []T, lnX T) T {
	var s T
	for i, p := range amounts {
		s += p * expT(-times[i]*lnX)
	}
	return s
}

func checkTimes[T Float](amounts, times []T) error {
	if err := checkValues("amounts", amounts, 1); err != nil {
		return err
	}
	if err := checkLen("times", times, len(amounts)); err != nil {
		return err
	}
	if err := checkValues("times", times, 1); err != nil {
		return err
	}
	for _, t := range times {
		if t < 0 {
			return check(false, "times", "must be at least 0")
		}
	}
	return nil
}

// dayTimes checks the inputs and returns t_i = (d_i - d_1) / yearDays.
func dayTimes[T Float](amounts []T, days []int64, yearDays T) ([]T, error) {
	if err := checkValues("amounts", amounts, 1); err != nil {
		return nil, err
	}
	if err := checkLen("day_numbers", days, len(amounts)); err != nil {
		return nil, err
	}
	if err := checkPositive("year_days", yearDays); err != nil {
		return nil, err
	}
	times := make([]T, len(days))
	for i, d := range days {
		diff := d - days[0]
		if (diff < 0) != (d < days[0]) {
			return nil, check(false, "day_numbers", "span too large")
		}
		if diff < 0 {
			return nil, check(false, "day_numbers", "a day is before the first day")
		}
		if diff > math.MaxInt32 {
			return nil, check(false, "day_numbers", "span too large")
		}
		times[i] = T(float64(diff)) / yearDays
	}
	return times, nil
}

// NpvDated returns the present value of amounts at times in years: sum P_i (1+rate)^(-t_i).
// The rate is a decimal a year, greater than -1. Each time is finite and at least 0.
func NpvDated[T Float](rate T, amounts, times []T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	if err := checkTimes(amounts, times); err != nil {
		return 0, err
	}
	return value(sumAt(amounts, times, ln1pT(rate)))
}

// XnpvWith is Xnpv with yearDays days in a year (greater than 0).
func XnpvWith[T Float](rate T, amounts []T, dayNumbers []int64, yearDays T) (T, error) {
	if err := checkRate("rate", rate); err != nil {
		return 0, err
	}
	times, err := dayTimes(amounts, dayNumbers, yearDays)
	if err != nil {
		return 0, err
	}
	return value(sumAt(amounts, times, ln1pT(rate)))
}

// Xnpv returns the present value of amounts on days (the spreadsheet function XNPV, a 365-day year).
// The day numbers are whole days in one scale; a day before the first day is an error.
func Xnpv[T Float](rate T, amounts []T, dayNumbers []int64) (T, error) {
	return XnpvWith(rate, amounts, dayNumbers, T(365))
}

// XnpvDates is Xnpv with calendar dates; a time of day is cut to its day (UTC calendar day).
func XnpvDates[T Float](rate T, amounts []T, dates []time.Time) (T, error) {
	days := make([]int64, len(dates))
	for i, d := range dates {
		y, m, dd := d.Date()
		days[i] = time.Date(y, m, dd, 0, 0, 0, 0, time.UTC).Unix() / 86400
	}
	return Xnpv(rate, amounts, days)
}

func hasBothSigns[T Float](amounts []T) bool {
	pos, neg := false, false
	for _, p := range amounts {
		pos = pos || p > 0
		neg = neg || p < 0
	}
	return pos && neg
}

func allSame[T Float](times []T) bool {
	for _, t := range times {
		if t != times[0] {
			return false
		}
	}
	return true
}

func refineU[T Float](amounts, times []T, uLo, uHi, fLo, fHi T) T {
	f := func(x T) T { return sumAt(amounts, times, lnT(x)) }
	return refine(f, expT(uLo), expT(uHi), fLo, fHi) - 1
}

func nearestDated[T Float](amounts, times []T, u0 T) (T, error) {
	f0 := sumAt(amounts, times, u0)
	if f0 == 0 {
		return expm1T(u0), nil
	}
	uHi := ln1pT(T(datedRateMax))
	uLo := ln1pT(T(datedRateMin))
	step := T(datedScanStep)
	up, fUp := u0, f0
	dn, fDn := u0, f0
	upDone, dnDone := false, false
	for !(upDone && dnDone) {
		if !upDone {
			next := up + step
			if next >= uHi {
				next, upDone = uHi, true
			}
			f := sumAt(amounts, times, next)
			if f == 0 {
				return expm1T(next), nil
			}
			if isFinite(f) && isFinite(fUp) && (f < 0) != (fUp < 0) {
				return refineU(amounts, times, up, next, fUp, f), nil
			}
			up, fUp = next, f
		}
		if !dnDone {
			next := dn - step
			if next <= uLo {
				next, dnDone = uLo, true
			}
			f := sumAt(amounts, times, next)
			if f == 0 {
				return expm1T(next), nil
			}
			if isFinite(f) && isFinite(fDn) && (f < 0) != (fDn < 0) {
				return refineU(amounts, times, next, dn, f, fDn), nil
			}
			dn, fDn = next, f
		}
	}
	return 0, noRate()
}

func rateSearch[T Float](amounts, times []T, guess T) (T, error) {
	if err := checkRate("guess", guess); err != nil {
		return 0, err
	}
	if !hasBothSigns(amounts) {
		return 0, check(false, "amounts", "needs one flow above 0 and one below 0")
	}
	if allSame(times) {
		return 0, noRate()
	}
	r, err := nearestDated(amounts, times, ln1pT(guess))
	if err != nil {
		return 0, err
	}
	return value(r)
}

// IrrDated returns the rate where NpvDated is 0, nearest to 0. Times are in years.
func IrrDated[T Float](amounts, times []T) (T, error) {
	if err := checkTimes(amounts, times); err != nil {
		return 0, err
	}
	return rateSearch(amounts, times, 0)
}

// Xirr returns the rate where Xnpv is 0, nearest to guess (0.1 is usual). It fails with
// NoSolutionError when no rate is found, and InvalidInputError when the amounts lack one sign.
func Xirr[T Float](amounts []T, dayNumbers []int64, guess T) (T, error) {
	times, err := dayTimes(amounts, dayNumbers, T(365))
	if err != nil {
		return 0, err
	}
	return rateSearch(amounts, times, guess)
}

// XirrAll returns all rates between low and high (-0.999999 <= low < high <= 1e6), at most maxRoots.
// A result longer than maxRoots gives LengthMismatchError (name out).
func XirrAll[T Float](amounts []T, dayNumbers []int64, low, high T, maxRoots int) ([]T, error) {
	times, err := dayTimes(amounts, dayNumbers, T(365))
	if err != nil {
		return nil, err
	}
	if err := checkFinite("low", low); err != nil {
		return nil, err
	}
	if err := checkFinite("high", high); err != nil {
		return nil, err
	}
	if low < T(datedRateMin) || low >= high || high > T(datedRateMax) {
		return nil, check(false, "low", "limits must satisfy -0.999999 <= low < high <= 1e6")
	}
	if !hasBothSigns(amounts) {
		return nil, check(false, "amounts", "needs one flow above 0 and one below 0")
	}
	out := []T{}
	if allSame(times) {
		return out, nil
	}
	push := func(r T) error {
		if len(out) >= maxRoots {
			return &LengthMismatchError{Name: "out", Expected: len(out) + 1, Found: maxRoots}
		}
		out = append(out, r)
		return nil
	}
	u0, u1 := ln1pT(low), ln1pT(high)
	h := (u1 - u0) / T(datedAllSteps)
	prevU, prevF := u0, sumAt(amounts, times, u0)
	if prevF == 0 {
		if err := push(expm1T(prevU)); err != nil {
			return nil, err
		}
	}
	for k := 1; k <= datedAllSteps; k++ {
		u := u0 + h*T(k)
		if k == datedAllSteps {
			u = u1
		}
		f := sumAt(amounts, times, u)
		var err error
		if f == 0 {
			err = push(expm1T(u))
		} else if isFinite(f) && isFinite(prevF) && prevF != 0 && (f < 0) != (prevF < 0) {
			err = push(refineU(amounts, times, prevU, u, prevF, f))
		}
		if err != nil {
			return nil, err
		}
		prevU, prevF = u, f
	}
	return out, nil
}

func checkSds[T Float](amounts, sds []T) error {
	if err := checkLen("amount_std_devs", sds, len(amounts)); err != nil {
		return err
	}
	for _, s := range sds {
		if !isFinite(s) || s < 0 {
			return check(false, "amount_std_devs", "must be finite and at least 0")
		}
	}
	return nil
}

func rootSd[T Float](grad, sds []T) T {
	var s T
	for i, g := range grad {
		e := g * sds[i]
		s += e * e
	}
	return T(math.Sqrt(float64(s)))
}

// XnpvU returns Xnpv and its standard deviation; the rate and the amounts are independent inputs.
func XnpvU[T Float](rate, rateStdDev T, amounts, amountStdDevs []T, dayNumbers []int64) (DatedUncertain[T], error) {
	v, err := Xnpv(rate, amounts, dayNumbers)
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	if err := checkSds(amounts, amountStdDevs); err != nil {
		return DatedUncertain[T]{}, err
	}
	if !isFinite(rateStdDev) || rateStdDev < 0 {
		return DatedUncertain[T]{}, check(false, "rate_std_dev", "must be finite and at least 0")
	}
	times, err := dayTimes(amounts, dayNumbers, T(365))
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	lnX := ln1pT(rate)
	x := 1 + rate
	grad := make([]T, len(amounts)+1)
	var dRate T
	for i, p := range amounts {
		disc := expT(-times[i] * lnX)
		grad[i+1] = disc
		dRate -= p * times[i] * disc / x
	}
	grad[0] = dRate
	sds := append([]T{rateStdDev}, amountStdDevs...)
	sd, err := value(rootSd(grad, sds))
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	return DatedUncertain[T]{Value: v, StdDev: sd}, nil
}

// XirrU returns Xirr and its standard deviation; the amounts are independent inputs.
func XirrU[T Float](amounts, amountStdDevs []T, dayNumbers []int64, guess T) (DatedUncertain[T], error) {
	r, err := Xirr(amounts, dayNumbers, guess)
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	if err := checkSds(amounts, amountStdDevs); err != nil {
		return DatedUncertain[T]{}, err
	}
	times, err := dayTimes(amounts, dayNumbers, T(365))
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	lnX := ln1pT(r)
	x := 1 + r
	var slope T
	for i, p := range amounts {
		slope -= p * times[i] * expT(-times[i]*lnX) / x
	}
	if slope == 0 || !isFinite(slope) {
		return DatedUncertain[T]{}, &NoValueError{Reason: "the slope of the present value at the root is 0"}
	}
	grad := make([]T, len(amounts))
	for i := range grad {
		grad[i] = -expT(-times[i]*lnX) / slope
	}
	sd, err := value(rootSd(grad, amountStdDevs))
	if err != nil {
		return DatedUncertain[T]{}, err
	}
	return DatedUncertain[T]{Value: r, StdDev: sd}, nil
}
