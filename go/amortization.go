package finitemath

import "iter"

// Period is one loan payment, with positive payments for positive principal.
type Period[T Float] struct {
	Number                                uint32
	Payment, Interest, Principal, Balance T
}

// Schedule computes each balance independently, with no allocation per period.
// Construct it with NewSchedule. Iteration consumes its remaining payments.
type Schedule[T Float] struct {
	rate      T
	nper      uint32
	principal T
	payment   T
	completed uint32
}

func checkLoan[T Float](rate T, nper uint32, principal T) error {
	if err := checkRate("rate", rate); err != nil {
		return err
	}
	if err := checkFinite("principal", principal); err != nil {
		return err
	}
	return checkCount("nper", nper, 1, ^uint32(0))
}

func payment[T Float](rate T, nper uint32, principal T) T {
	n := T(nper)
	if rate == 0 {
		return principal / n
	}
	x := n * ln1pT(rate)
	if rate > 0 {
		return principal * (rate / -expm1T(-x))
	}
	return principal * (expT(x) * (rate / expm1T(x)))
}

func balance[T Float](rate T, nper uint32, principal T, k uint32) T {
	if k == nper {
		return 0
	}
	if k == 0 {
		return principal
	}
	n, remaining := T(nper), T(nper-k)
	if rate == 0 {
		return principal * (remaining / n)
	}
	l := ln1pT(rate)
	if rate > 0 {
		return principal * (expm1T(-(remaining * l)) / expm1T(-(n * l)))
	}
	return principal * (expT(T(k)*l) * (expm1T(remaining*l) / expm1T(n*l)))
}

// NewSchedule constructs nper payments using stable logarithmic closed forms.
// Invalid rates, nonfinite principal, and nper == 0 give InvalidInputError.
// Nonfinite payment or initial interest gives ErrNoValue.
func NewSchedule[T Float](rate T, nper uint32, principal T) (*Schedule[T], error) {
	if err := checkLoan(rate, nper, principal); err != nil {
		return nil, err
	}
	p, err := value(payment(rate, nper, principal))
	if err != nil {
		return nil, err
	}
	if _, err := value(rate * principal); err != nil {
		return nil, err
	}
	return &Schedule[T]{rate: rate, nper: nper, principal: principal, payment: p}, nil
}

// Next returns the next payment and true, or a zero Period and false at the end.
// The final payment repays the previous balance and leaves exactly zero.
func (s *Schedule[T]) Next() (Period[T], bool) {
	if s.completed == s.nper {
		return Period[T]{}, false
	}
	previous := balance(s.rate, s.nper, s.principal, s.completed)
	s.completed++
	interest := T(s.rate * previous)
	principal, paid := s.payment-interest, s.payment
	if s.completed == s.nper {
		principal, paid = previous, previous+interest
	}
	return Period[T]{
		Number: s.completed, Payment: paid, Interest: interest, Principal: principal,
		Balance: balance(s.rate, s.nper, s.principal, s.completed),
	}, true
}

// Len returns the number of payments remaining.
func (s *Schedule[T]) Len() int { return int(s.nper - s.completed) }

// All yields remaining periods. An early break leaves later periods available.
func (s *Schedule[T]) All() iter.Seq[Period[T]] {
	return func(yield func(Period[T]) bool) {
		for p, ok := s.Next(); ok; p, ok = s.Next() {
			if !yield(p) {
				return
			}
		}
	}
}

// BalanceAfter returns the balance after k payments, exactly zero at k == nper.
// Loan input rules apply; k > nper gives InvalidInputError named k.
func BalanceAfter[T Float](rate T, nper uint32, principal T, k uint32) (T, error) {
	if err := checkLoan(rate, nper, principal); err != nil {
		return 0, err
	}
	if err := checkCount("k", k, 0, nper); err != nil {
		return 0, err
	}
	return value(balance(rate, nper, principal, k))
}

// TotalInterest returns nper times the regular payment minus principal.
// Loan input rules apply; a nonfinite result gives ErrNoValue.
func TotalInterest[T Float](rate T, nper uint32, principal T) (T, error) {
	if err := checkLoan(rate, nper, principal); err != nil {
		return 0, err
	}
	return value(T(T(nper)*payment(rate, nper, principal)) - principal)
}

// TotalPaid returns nper times the regular payment, before final closure rounding.
// Loan input rules apply; a nonfinite result gives ErrNoValue.
func TotalPaid[T Float](rate T, nper uint32, principal T) (T, error) {
	if err := checkLoan(rate, nper, principal); err != nil {
		return 0, err
	}
	return value(T(nper) * payment(rate, nper, principal))
}
