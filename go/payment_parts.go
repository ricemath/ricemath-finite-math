package finitemath

import "math"

func checkPaymentInputs[T Float](rate T, per uint32, nper, pv, fv T) error {
	if err := checkTVMInputs(rate, nper, pv, fv, "pv", "fv", true); err != nil {
		return err
	}
	if err := checkCount("per", per, 1, math.MaxUint32); err != nil {
		return err
	}
	return check(float64(per) <= float64(nper), "per", "must not exceed nper")
}

// Ipmt returns the interest portion of payment per (starting at 1).
func Ipmt[T Float](rate T, per uint32, nper, pv, fv T, when When) (T, error) {
	if err := checkPaymentInputs(rate, per, nper, pv, fv); err != nil {
		return 0, err
	}
	if rate == 0 || (when == WhenBegin && per == 1) {
		return value(T(0))
	}
	l := ln1pT(rate)
	x, s := nper*l, T(per-1)*l
	var present, future T
	if rate > 0 {
		d := -expm1T(-x)
		present = -expm1T((T(per-1)-nper)*l) / d
		future = expT((T(per-1)-nper)*l) * -expm1T(-s) / d
	} else {
		d := expm1T(x)
		present = expT(s) * expm1T((nper-T(per-1))*l) / d
		future = expm1T(s) / d
	}
	interest := rate * (T(fv*future) - T(pv*present))
	if when == WhenBegin {
		interest /= 1 + rate
	}
	return value(interest)
}

// Ppmt returns the principal portion of payment per (starting at 1).
func Ppmt[T Float](rate T, per uint32, nper, pv, fv T, when When) (T, error) {
	if err := checkPaymentInputs(rate, per, nper, pv, fv); err != nil {
		return 0, err
	}
	if rate == 0 || (when == WhenBegin && per == 1) {
		return Pmt(rate, nper, pv, fv, when)
	}
	l := ln1pT(rate)
	x := nper * l
	var factor T
	if rate > 0 {
		factor = rate * expT((T(per-1)-nper)*l) / -expm1T(-x)
	} else {
		factor = rate * expT(T(per-1)*l) / expm1T(x)
	}
	principal := T(-pv*factor) - T(fv*factor)
	if when == WhenBegin {
		principal /= 1 + rate
	}
	return value(principal)
}
