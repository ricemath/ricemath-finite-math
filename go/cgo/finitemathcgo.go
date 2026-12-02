//go:build cgo

package finitemathcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm
#include "ricemath_finite_math.h"
typedef struct { double value; int32_t code; rm_finite_error_detail detail; } scalar_result;
#define SCALAR(name, args, ...) static scalar_result call_##name args { scalar_result r = {0}; r.code = rm_finite_##name(__VA_ARGS__, &r.value, &r.detail); return r; }
SCALAR(fv, (double rate, double nper, double pmt, double pv, int32_t when), rate, nper, pmt, pv, when)
SCALAR(pv, (double rate, double nper, double pmt, double fv, int32_t when), rate, nper, pmt, fv, when)
SCALAR(pmt, (double rate, double nper, double pv, double fv, int32_t when), rate, nper, pv, fv, when)
SCALAR(nper, (double rate, double pmt, double pv, double fv, int32_t when), rate, pmt, pv, fv, when)
SCALAR(rate, (double nper, double pmt, double pv, double fv, int32_t when), nper, pmt, pv, fv, when)
SCALAR(ipmt, (double rate, uint32_t per, double nper, double pv, double fv, int32_t when), rate, per, nper, pv, fv, when)
SCALAR(ppmt, (double rate, uint32_t per, double nper, double pv, double fv, int32_t when), rate, per, nper, pv, fv, when)
SCALAR(simple_interest, (double principal, double rate, double time), principal, rate, time)
SCALAR(compound_amount, (double principal, double annual_rate, uint32_t periods_per_year, double years), principal, annual_rate, periods_per_year, years)
SCALAR(continuous_amount, (double principal, double annual_rate, double years), principal, annual_rate, years)
SCALAR(effective_rate, (double nominal_rate, uint32_t periods_per_year), nominal_rate, periods_per_year)
SCALAR(nominal_rate, (double effective_rate, uint32_t periods_per_year), effective_rate, periods_per_year)
SCALAR(time_to_multiple, (double rate, double multiple), rate, multiple)
SCALAR(annuity_pv, (double rate, double nper, double payment, int32_t when), rate, nper, payment, when)
SCALAR(annuity_fv, (double rate, double nper, double payment, int32_t when), rate, nper, payment, when)
SCALAR(growing_annuity_pv, (double rate, double growth, double nper, double payment), rate, growth, nper, payment)
SCALAR(perpetuity, (double rate, double payment, int32_t when), rate, payment, when)
SCALAR(growing_perpetuity, (double rate, double growth, double payment), rate, growth, payment)
SCALAR(sinking_fund_payment, (double rate, double nper, double future_value, int32_t when), rate, nper, future_value, when)
SCALAR(straight_line, (double cost, double salvage, uint32_t life), cost, salvage, life)
SCALAR(declining_balance, (double cost, double salvage, uint32_t life, uint32_t period), cost, salvage, life, period)
SCALAR(double_declining_balance, (double cost, double salvage, uint32_t life, uint32_t period), cost, salvage, life, period)
SCALAR(sum_of_years_digits, (double cost, double salvage, uint32_t life, uint32_t period), cost, salvage, life, period)
SCALAR(balance_after, (double rate, uint32_t nper, double principal, uint32_t k), rate, nper, principal, k)
SCALAR(total_interest, (double rate, uint32_t nper, double principal), rate, nper, principal)
SCALAR(total_paid, (double rate, uint32_t nper, double principal), rate, nper, principal)

*/
import "C"

import (
	"fmt"
	"unsafe"

	fm "github.com/ricemath/ricemath-finite-math-rust/go"
)

// decode uses only this call's detail; the C library has no thread-local state.
func decode(code C.int32_t, d *C.rm_finite_error_detail) error {
	if code == 0 {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch code & 255 {
	case C.RM_FINITE_INVALID_INPUT:
		return &fm.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FINITE_LENGTH_MISMATCH:
		return &fm.LengthMismatchError{Name: name, Expected: int(d.expected), Found: int(d.found)}
	case C.RM_FINITE_SINGULAR:
		return fm.ErrSingular
	case C.RM_FINITE_NO_VALUE:
		return &fm.NoValueError{Reason: reason}
	case C.RM_FINITE_NO_SOLUTION:
		return &fm.NoSolutionError{Reason: reason}
	default:
		return fmt.Errorf("c status %s (%d): %s", C.GoString(C.rm_finite_status_name(code&255)), int32(code), reason)
	}
}

func scalarResult(r C.scalar_result) (float64, error) {
	return float64(r.value), decode(r.code, &r.detail)
}

// pointer is used only at the C boundary, after lengths have been checked.
func pointer(s []float64) *C.double {
	return (*C.double)(unsafe.Pointer(&s[0]))
}

type (
	dimension struct {
		name string
		n    int
	}
	buffer struct {
		name    string
		s       []float64
		factors []int
		extra   int
	}
)

// validate rejects dimensions and lengths before C constructs any slices.
// Products and sums are bounded by the maximum addressable float64 slice.
func validate(dims []dimension, buffers ...buffer) error {
	for _, d := range dims {
		if d.n < 1 {
			return &fm.InvalidInputError{Name: d.name, Reason: "must be at least 1"}
		}
	}
	for _, b := range buffers {
		n := 1
		for _, f := range b.factors {
			if f < 1 || n > int(^uint(0)>>1)/8/f {
				return &fm.InvalidInputError{Name: dims[0].name, Reason: "dimension product exceeds addressable slice"}
			}
			n *= f
		}
		if b.extra > int(^uint(0)>>1)/8-n {
			return &fm.InvalidInputError{Name: dims[0].name, Reason: "scratch size exceeds addressable slice"}
		}
		n += b.extra
		if len(b.s) != n {
			return &fm.LengthMismatchError{Name: b.name, Expected: n, Found: len(b.s)}
		}
	}
	return nil
}

// timing preserves invalid Go values without narrowing them into a valid C code.
func timing(w fm.When) C.int32_t {
	if w == fm.WhenEnd || w == fm.WhenBegin {
		return C.int32_t(w)
	}
	return -1
}

// Fv calls the float64 C implementation of fv.
func Fv(rate float64, nper float64, pmt float64, pv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_fv(C.double(rate), C.double(nper), C.double(pmt), C.double(pv), timing(when)))
}

// Pv calls the float64 C implementation of pv.
func Pv(rate float64, nper float64, pmt float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_pv(C.double(rate), C.double(nper), C.double(pmt), C.double(fv), timing(when)))
}

// Pmt calls the float64 C implementation of pmt.
func Pmt(rate float64, nper float64, pv float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_pmt(C.double(rate), C.double(nper), C.double(pv), C.double(fv), timing(when)))
}

// Nper calls the float64 C implementation of nper.
func Nper(rate float64, pmt float64, pv float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_nper(C.double(rate), C.double(pmt), C.double(pv), C.double(fv), timing(when)))
}

// Rate calls the float64 C implementation of rate.
func Rate(nper float64, pmt float64, pv float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_rate(C.double(nper), C.double(pmt), C.double(pv), C.double(fv), timing(when)))
}

// Ipmt calls the float64 C implementation of ipmt.
func Ipmt(rate float64, per uint32, nper float64, pv float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_ipmt(C.double(rate), C.uint32_t(per), C.double(nper), C.double(pv), C.double(fv), timing(when)))
}

// Ppmt calls the float64 C implementation of ppmt.
func Ppmt(rate float64, per uint32, nper float64, pv float64, fv float64, when fm.When) (float64, error) {
	return scalarResult(C.call_ppmt(C.double(rate), C.uint32_t(per), C.double(nper), C.double(pv), C.double(fv), timing(when)))
}

// SimpleInterest calls the float64 C implementation of simple_interest.
func SimpleInterest(principal float64, rate float64, time float64) (float64, error) {
	return scalarResult(C.call_simple_interest(C.double(principal), C.double(rate), C.double(time)))
}

// CompoundAmount calls the float64 C implementation of compound_amount.
func CompoundAmount(principal float64, annualRate float64, periodsPerYear uint32, years float64) (float64, error) {
	return scalarResult(C.call_compound_amount(C.double(principal), C.double(annualRate), C.uint32_t(periodsPerYear), C.double(years)))
}

// ContinuousAmount calls the float64 C implementation of continuous_amount.
func ContinuousAmount(principal float64, annualRate float64, years float64) (float64, error) {
	return scalarResult(C.call_continuous_amount(C.double(principal), C.double(annualRate), C.double(years)))
}

// EffectiveRate calls the float64 C implementation of effectiveRate.
func EffectiveRate(nominalRate float64, periodsPerYear uint32) (float64, error) {
	return scalarResult(C.call_effective_rate(C.double(nominalRate), C.uint32_t(periodsPerYear)))
}

// NominalRate calls the float64 C implementation of nominalRate.
func NominalRate(effectiveRate float64, periodsPerYear uint32) (float64, error) {
	return scalarResult(C.call_nominal_rate(C.double(effectiveRate), C.uint32_t(periodsPerYear)))
}

// TimeToMultiple calls the float64 C implementation of time_to_multiple.
func TimeToMultiple(rate float64, multiple float64) (float64, error) {
	return scalarResult(C.call_time_to_multiple(C.double(rate), C.double(multiple)))
}

// AnnuityPv calls the float64 C implementation of annuity_pv.
func AnnuityPv(rate float64, nper float64, payment float64, when fm.When) (float64, error) {
	return scalarResult(C.call_annuity_pv(C.double(rate), C.double(nper), C.double(payment), timing(when)))
}

// AnnuityFv calls the float64 C implementation of annuity_fv.
func AnnuityFv(rate float64, nper float64, payment float64, when fm.When) (float64, error) {
	return scalarResult(C.call_annuity_fv(C.double(rate), C.double(nper), C.double(payment), timing(when)))
}

// GrowingAnnuityPv calls the float64 C implementation of growing_annuity_pv.
func GrowingAnnuityPv(rate float64, growth float64, nper float64, payment float64) (float64, error) {
	return scalarResult(C.call_growing_annuity_pv(C.double(rate), C.double(growth), C.double(nper), C.double(payment)))
}

// Perpetuity calls the float64 C implementation of perpetuity.
func Perpetuity(rate float64, payment float64, when fm.When) (float64, error) {
	return scalarResult(C.call_perpetuity(C.double(rate), C.double(payment), timing(when)))
}

// GrowingPerpetuity calls the float64 C implementation of growing_perpetuity.
func GrowingPerpetuity(rate float64, growth float64, payment float64) (float64, error) {
	return scalarResult(C.call_growing_perpetuity(C.double(rate), C.double(growth), C.double(payment)))
}

// SinkingFundPayment calls the float64 C implementation of sinking_fund_payment.
func SinkingFundPayment(rate float64, nper float64, futureValue float64, when fm.When) (float64, error) {
	return scalarResult(C.call_sinking_fund_payment(C.double(rate), C.double(nper), C.double(futureValue), timing(when)))
}

// StraightLine calls the float64 C implementation of straight_line.
func StraightLine(cost float64, salvage float64, life uint32) (float64, error) {
	return scalarResult(C.call_straight_line(C.double(cost), C.double(salvage), C.uint32_t(life)))
}

// DecliningBalance calls the float64 C implementation of declining_balance.
func DecliningBalance(cost float64, salvage float64, life uint32, period uint32) (float64, error) {
	return scalarResult(C.call_declining_balance(C.double(cost), C.double(salvage), C.uint32_t(life), C.uint32_t(period)))
}

// DoubleDecliningBalance calls the float64 C implementation of double_declining_balance.
func DoubleDecliningBalance(cost float64, salvage float64, life uint32, period uint32) (float64, error) {
	return scalarResult(C.call_double_declining_balance(C.double(cost), C.double(salvage), C.uint32_t(life), C.uint32_t(period)))
}

// SumOfYearsDigits calls the float64 C implementation of sum_of_years_digits.
func SumOfYearsDigits(cost float64, salvage float64, life uint32, period uint32) (float64, error) {
	return scalarResult(C.call_sum_of_years_digits(C.double(cost), C.double(salvage), C.uint32_t(life), C.uint32_t(period)))
}

// BalanceAfter calls the float64 C implementation of balance_after.
func BalanceAfter(rate float64, nper uint32, principal float64, k uint32) (float64, error) {
	return scalarResult(C.call_balance_after(C.double(rate), C.uint32_t(nper), C.double(principal), C.uint32_t(k)))
}

// TotalInterest calls the float64 C implementation of total_interest.
func TotalInterest(rate float64, nper uint32, principal float64) (float64, error) {
	return scalarResult(C.call_total_interest(C.double(rate), C.uint32_t(nper), C.double(principal)))
}

// TotalPaid calls the float64 C implementation of total_paid.
func TotalPaid(rate float64, nper uint32, principal float64) (float64, error) {
	return scalarResult(C.call_total_paid(C.double(rate), C.uint32_t(nper), C.double(principal)))
}

// Npv calls the float64 C implementation of npv.
func Npv(rate float64, values []float64) (float64, error) {
	if len(values) < 1 {
		return fm.Npv(rate, values)
	}
	var out C.double
	var d C.rm_finite_error_detail
	code := C.rm_finite_npv(C.double(rate), pointer(values), C.size_t(len(values)), &out, &d)
	return float64(out), decode(code, &d)
}

// Irr calls the float64 C implementation of irr.
func Irr(values []float64) (float64, error) {
	if len(values) < 2 {
		return fm.Irr(values)
	}
	var out C.double
	var d C.rm_finite_error_detail
	code := C.rm_finite_irr(pointer(values), C.size_t(len(values)), &out, &d)
	return float64(out), decode(code, &d)
}

// Mirr calls the float64 C implementation of mirr.
func Mirr(values []float64, financeRate float64, reinvestRate float64) (float64, error) {
	if len(values) < 2 {
		return fm.Mirr(values, financeRate, reinvestRate)
	}
	var out C.double
	var d C.rm_finite_error_detail
	code := C.rm_finite_mirr(pointer(values), C.size_t(len(values)), C.double(financeRate), C.double(reinvestRate), &out, &d)
	return float64(out), decode(code, &d)
}

// Add calls the float64 C implementation of add.
func Add(rows int, cols int, a []float64, b []float64, out []float64) error {
	if err := validate([]dimension{{"rows", rows}, {"cols", cols}}, buffer{"a", a, []int{rows, cols}, 0}, buffer{"b", b, []int{rows, cols}, 0}, buffer{"out", out, []int{rows, cols}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_add(C.size_t(rows), C.size_t(cols), pointer(a), pointer(b), pointer(out), &d)
	return decode(code, &d)
}

// Multiply calls the float64 C implementation of multiply.
func Multiply(m int, k int, p int, a []float64, b []float64, out []float64) error {
	if err := validate([]dimension{{"m", m}, {"k", k}, {"p", p}}, buffer{"a", a, []int{m, k}, 0}, buffer{"b", b, []int{k, p}, 0}, buffer{"out", out, []int{m, p}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_multiply(C.size_t(m), C.size_t(k), C.size_t(p), pointer(a), pointer(b), pointer(out), &d)
	return decode(code, &d)
}

// Power calls the float64 C implementation of power.
func Power(n int, a []float64, e uint32, out []float64, work []float64) error {
	if err := validate([]dimension{{"n", n}}, buffer{"a", a, []int{n, n}, 0}, buffer{"out", out, []int{n, n}, 0}, buffer{"work", work, []int{2, n, n}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_power(C.size_t(n), pointer(a), C.uint32_t(e), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// Determinant calls the float64 C implementation of determinant.
func Determinant(n int, a []float64, work []float64) (float64, error) {
	if err := validate([]dimension{{"n", n}}, buffer{"a", a, []int{n, n}, 0}, buffer{"work", work, []int{n, n}, 0}); err != nil {
		return 0, err
	}
	var out C.double
	var d C.rm_finite_error_detail
	code := C.rm_finite_determinant(C.size_t(n), pointer(a), pointer(work), &out, &d)
	return float64(out), decode(code, &d)
}

// Solve calls the float64 C implementation of solve.
func Solve(n int, a []float64, b []float64, x []float64, work []float64) error {
	if err := validate([]dimension{{"n", n}}, buffer{"a", a, []int{n, n}, 0}, buffer{"work", work, []int{n, n}, 0}, buffer{"b", b, []int{n}, 0}, buffer{"x", x, []int{n}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_solve(C.size_t(n), pointer(a), pointer(b), pointer(x), pointer(work), &d)
	return decode(code, &d)
}

// Inverse calls the float64 C implementation of inverse.
func Inverse(n int, a []float64, out []float64, work []float64) error {
	if err := validate([]dimension{{"n", n}}, buffer{"a", a, []int{n, n}, 0}, buffer{"out", out, []int{n, n}, 0}, buffer{"work", work, []int{n, n}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_inverse(C.size_t(n), pointer(a), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// IsRowStochastic calls the float64 C implementation of is_row_stochastic.
func IsRowStochastic(n int, p []float64, tol float64) (bool, error) {
	if err := validate([]dimension{{"n", n}}, buffer{"p", p, []int{n, n}, 0}); err != nil {
		return false, err
	}
	var out C.int32_t
	var d C.rm_finite_error_detail
	code := C.rm_finite_is_row_stochastic(C.size_t(n), pointer(p), C.double(tol), &out, &d)
	return out != 0, decode(code, &d)
}

// DistributionAfter calls the float64 C implementation of distribution_after.
func DistributionAfter(n int, p []float64, start []float64, steps uint32, out []float64, work []float64) error {
	if err := validate([]dimension{{"n", n}}, buffer{"p", p, []int{n, n}, 0}, buffer{"start", start, []int{n}, 0}, buffer{"out", out, []int{n}, 0}, buffer{"work", work, []int{n}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_distribution_after(C.size_t(n), pointer(p), pointer(start), C.uint32_t(steps), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// StationaryDistribution calls the float64 C implementation of stationary_distribution.
func StationaryDistribution(n int, p []float64, out []float64, work []float64) error {
	if err := validate([]dimension{{"n", n}}, buffer{"p", p, []int{n, n}, 0}, buffer{"out", out, []int{n}, 0}, buffer{"work", work, []int{2, n, n}, n}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_stationary_distribution(C.size_t(n), pointer(p), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// FundamentalMatrix calls the float64 C implementation of fundamental_matrix.
func FundamentalMatrix(t int, q []float64, out []float64, work []float64) error {
	if err := validate([]dimension{{"t", t}}, buffer{"q", q, []int{t, t}, 0}, buffer{"out", out, []int{t, t}, 0}, buffer{"work", work, []int{2, t, t}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_fundamental_matrix(C.size_t(t), pointer(q), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// ExpectedSteps calls the float64 C implementation of expected_steps.
func ExpectedSteps(t int, q []float64, out []float64, work []float64) error {
	if err := validate([]dimension{{"t", t}}, buffer{"q", q, []int{t, t}, 0}, buffer{"out", out, []int{t}, 0}, buffer{"work", work, []int{2, t, t}, t}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_expected_steps(C.size_t(t), pointer(q), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// AbsorptionProbabilities calls the float64 C implementation of absorption_probabilities.
func AbsorptionProbabilities(t int, a int, q []float64, r []float64, out []float64, work []float64) error {
	if err := validate([]dimension{{"t", t}, {"a", a}}, buffer{"q", q, []int{t, t}, 0}, buffer{"r", r, []int{t, a}, 0}, buffer{"out", out, []int{t, a}, 0}, buffer{"work", work, []int{3, t, t}, 0}); err != nil {
		return err
	}
	var d C.rm_finite_error_detail
	code := C.rm_finite_absorption_probabilities(C.size_t(t), C.size_t(a), pointer(q), pointer(r), pointer(out), pointer(work), &d)
	return decode(code, &d)
}

// Schedule returns all loan payments, with the final balance exactly zero.
func Schedule(rate float64, nper uint32, principal float64) ([]fm.Period[float64], error) {
	// Validate before allocating the C output, including payment overflow.
	if _, err := fm.NewSchedule(rate, nper, principal); err != nil {
		return nil, err
	}
	if uint64(nper) > uint64(^uint(0)>>1)/uint64(C.sizeof_rm_finite_period) {
		return nil, &fm.InvalidInputError{Name: "nper", Reason: "schedule exceeds addressable slice"}
	}
	records := make([]C.rm_finite_period, int(nper))
	var d C.rm_finite_error_detail
	code := C.rm_finite_schedule(C.double(rate), C.uint32_t(nper), C.double(principal), &records[0], &d)
	if err := decode(code, &d); err != nil {
		return nil, err
	}
	out := make([]fm.Period[float64], len(records))
	for i, p := range records {
		out[i] = fm.Period[float64]{Number: uint32(p.number), Payment: float64(p.payment), Interest: float64(p.interest), Principal: float64(p.principal), Balance: float64(p.balance)}
	}
	return out, nil
}
