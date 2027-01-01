package finitemath

// Whole tasks in one call: loan summary, loan comparison, extra payments and a savings goal.
// Each function calls the public functions of the package and writes no formula a second time.
// Money is not rounded to cents. The rate is a nominal percent a year (6.4 is 6.4 %); the rate
// of one period is rate / 100 / periods a year. Payments are at the end of each period.

// The kinds of an error code: the code is kind + 256 * (argument position + 1).
const (
	KindOk             int32 = 0
	KindInvalidInput   int32 = 1
	KindLengthMismatch int32 = 2
	KindSingular       int32 = 3
	KindNoValue        int32 = 4
	KindNoSolution     int32 = 5
	KindNullPointer    int32 = 6
	KindPanic          int32 = 7
	KindUnknownError   int32 = 8
)

// ErrorKind returns the kind of an error code of the C library (code & 255).
func ErrorKind(code int32) int32 { return code & 255 }

// ErrorKindName returns the name of the kind of an error code, such as "invalid_input".
// A kind that has no name gives "unknown".
func ErrorKindName(code int32) string {
	names := [...]string{
		"ok", "invalid_input", "length_mismatch", "singular", "no_value",
		"no_solution", "null_pointer", "panic", "unknown_error",
	}
	if k := code & 255; int(k) < len(names) {
		return names[k]
	}
	return "unknown"
}

const (
	wtPercent     = "a percent from 0 to 1000"
	wtFrequency   = "one of 1, 2, 3, 4, 6, 12, 26 or 52"
	wtPositive    = "a finite amount above 0"
	wtNonNegative = "a finite amount of 0 or more"
)

func wtPositiveCheck[T Float](name string, v T) error {
	return check(isFinite(v) && v > 0, name, wtPositive)
}

func wtNonNegativeCheck[T Float](name string, v T) error {
	return check(isFinite(v) && v >= 0, name, wtNonNegative)
}

func wtPercentCheck[T Float](name string, v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1000, name, wtPercent)
}

func wtFrequencyCheck(name string, n uint32) error {
	switch n {
	case 1, 2, 3, 4, 6, 12, 26, 52:
		return nil
	}
	return check(false, name, wtFrequency)
}

func wtCountCheck(name string, n uint32) error {
	return check(n >= 1 && n <= 10000, name, "a count from 1 to 10000")
}

func wtPeriodRate[T Float](ratePercent T, perYear uint32) T {
	return ratePercent / T(100) / T(perYear)
}

func wtLoanCore[T Float](principal, ratePercent T, perYear, payments uint32) (T, Period[T], error) {
	if err := wtPositiveCheck("principal", principal); err != nil {
		return 0, Period[T]{}, err
	}
	if err := wtPercentCheck("rate_percent_per_year", ratePercent); err != nil {
		return 0, Period[T]{}, err
	}
	if err := wtFrequencyCheck("payments_per_year", perYear); err != nil {
		return 0, Period[T]{}, err
	}
	if err := wtCountCheck("payments", payments); err != nil {
		return 0, Period[T]{}, err
	}
	r := wtPeriodRate(ratePercent, perYear)
	s, err := NewSchedule(r, payments, principal)
	if err != nil {
		return 0, Period[T]{}, err
	}
	first, ok := s.Next()
	if !ok {
		return 0, Period[T]{}, &NoValueError{Reason: "the schedule is empty"}
	}
	return r, first, nil
}

func wtDateOutOfRange() error {
	return &NoValueError{Reason: "a payment date is after the year 9999"}
}

func wtAddMonths(start Date, months uint32) (Date, error) {
	index := int64(start.Year)*12 + int64(start.Month-1) + int64(months)
	year := index / 12
	if year < 1 || year > 9999 {
		return Date{}, wtDateOutOfRange()
	}
	monthIndex := index % 12
	if monthIndex < 0 || monthIndex > 11 {
		return Date{}, wtDateOutOfRange()
	}
	month := uint32(monthIndex) + 1
	day := min(start.Day, monthLength(int32(year), month))
	return Date{Year: int32(year), Month: month, Day: day}, nil
}

func wtAddDays(start Date, days uint32) (Date, error) {
	y, m, d := start.Year, start.Month, start.Day
	left := days
	for left > 0 {
		room := monthLength(y, m) - d
		if left <= room {
			d += left
			left = 0
			continue
		}
		left -= room + 1
		d = 1
		if m == 12 {
			m = 1
			y++
			if y > 9999 {
				return Date{}, wtDateOutOfRange()
			}
		} else {
			m++
		}
	}
	return Date{Year: y, Month: m, Day: d}, nil
}

func wtPaymentDate(first Date, perYear, k uint32) (Date, error) {
	switch perYear {
	case 26:
		return wtAddDays(first, 14*k)
	case 52:
		return wtAddDays(first, 7*k)
	}
	return wtAddMonths(first, k*(12/perYear))
}

// LoanSummaryResult is the whole answer for one loan; made by LoanSummary.
type LoanSummaryResult[T Float] struct {
	Payment, TotalPaid, TotalInterest, FirstInterest, FirstPrincipal T
	LastPayment                                                      Date
	// Schedule gives every payment, as NewSchedule does.
	Schedule *Schedule[T]
}

// LoanSummary gives the whole picture of a loan in one record.
// principal is money above 0; ratePercentPerYear is 0 to 1000; paymentsPerYear is 1, 2, 3, 4, 6,
// 12, 26 or 52; payments is 1 to 10000. Later dates are 12/n months after firstPayment (always
// counted from it), or 14 or 7 days for 26 or 52 payments a year.
// Errors: InvalidInput for a bad argument or date; NoValue for a date after the year 9999.
func LoanSummary[T Float](principal, ratePercentPerYear T, paymentsPerYear, payments uint32, firstPayment Date) (LoanSummaryResult[T], error) {
	var zero LoanSummaryResult[T]
	if _, err := DaysBetween(firstPayment, firstPayment); err != nil {
		return zero, err
	}
	r, first, err := wtLoanCore(principal, ratePercentPerYear, paymentsPerYear, payments)
	if err != nil {
		return zero, err
	}
	last, err := wtPaymentDate(firstPayment, paymentsPerYear, payments-1)
	if err != nil {
		return zero, err
	}
	paid, err := TotalPaid(r, payments, principal)
	if err != nil {
		return zero, err
	}
	interest, err := TotalInterest(r, payments, principal)
	if err != nil {
		return zero, err
	}
	s, err := NewSchedule(r, payments, principal)
	if err != nil {
		return zero, err
	}
	return LoanSummaryResult[T]{
		Payment: first.Payment, TotalPaid: paid, TotalInterest: interest,
		FirstInterest: first.Interest, FirstPrincipal: first.Principal,
		LastPayment: last, Schedule: s,
	}, nil
}

// LoanTerms are the terms of one loan for LoanCompare.
type LoanTerms[T Float] struct {
	Principal, RatePercentPerYear T
	PaymentsPerYear, Payments     uint32
	Fees                          T
}

// Cheaper says which loan costs less in LoanCompare.
type Cheaper int

// The values of Cheaper.
const (
	CheaperFirst Cheaper = iota
	CheaperSecond
	CheaperEqual
)

// LoanComparison is the answer of LoanCompare. Differences are b - a.
type LoanComparison[T Float] struct {
	PaymentA, PaymentB, TotalCostA, TotalCostB, PaymentDifference, CostDifference T
	Cheaper                                                                       Cheaper
}

func wtCostOf[T Float](t LoanTerms[T]) (T, T, error) {
	if err := wtNonNegativeCheck("fees", t.Fees); err != nil {
		return 0, 0, err
	}
	r, first, err := wtLoanCore(t.Principal, t.RatePercentPerYear, t.PaymentsPerYear, t.Payments)
	if err != nil {
		return 0, 0, err
	}
	paid, err := TotalPaid(r, t.Payments, t.Principal)
	if err != nil {
		return 0, 0, err
	}
	cost, err := value(paid + t.Fees)
	return first.Payment, cost, err
}

// LoanCompare tells which of two loans costs less. Total cost is total paid plus fees; it is not
// discounted. Errors: InvalidInput naming the argument; NoValue for a result that is not finite.
func LoanCompare[T Float](a, b LoanTerms[T]) (LoanComparison[T], error) {
	var zero LoanComparison[T]
	payA, costA, err := wtCostOf(a)
	if err != nil {
		return zero, err
	}
	payB, costB, err := wtCostOf(b)
	if err != nil {
		return zero, err
	}
	cheaper := CheaperEqual
	if costA < costB {
		cheaper = CheaperFirst
	} else if costB < costA {
		cheaper = CheaperSecond
	}
	dp, err := value(payB - payA)
	if err != nil {
		return zero, err
	}
	dc, err := value(costB - costA)
	if err != nil {
		return zero, err
	}
	return LoanComparison[T]{
		PaymentA: payA, PaymentB: payB, TotalCostA: costA, TotalCostB: costB,
		PaymentDifference: dp, CostDifference: dc, Cheaper: cheaper,
	}, nil
}

// ExtraPaymentEffectResult is the answer of ExtraPaymentEffect.
type ExtraPaymentEffectResult[T Float] struct {
	Payment                                      T
	PaymentsBefore, PaymentsAfter, PaymentsSaved uint32
	InterestBefore, InterestAfter, InterestSaved T
	LastPaymentAmount                            T
}

// ExtraPaymentEffect tells how much sooner a loan ends, and how much interest is saved, when
// extraPayment (0 or more) is paid on top of each regular payment.
// Errors: InvalidInput naming the argument; NoValue for a result that is not finite.
func ExtraPaymentEffect[T Float](principal, ratePercentPerYear T, paymentsPerYear, payments uint32, extraPayment T) (ExtraPaymentEffectResult[T], error) {
	var zero ExtraPaymentEffectResult[T]
	if err := wtNonNegativeCheck("extra_payment", extraPayment); err != nil {
		return zero, err
	}
	r, first, err := wtLoanCore(principal, ratePercentPerYear, paymentsPerYear, payments)
	if err != nil {
		return zero, err
	}
	before, err := TotalInterest(r, payments, principal)
	if err != nil {
		return zero, err
	}
	pay, err := value(first.Payment + extraPayment)
	if err != nil {
		return zero, err
	}
	balance := principal
	var interestAfter, last T
	after := payments
	for k := uint32(1); k <= payments; k++ {
		interest := balance * r
		interestAfter += interest
		due := balance + interest
		if k == payments || due <= pay {
			after, last = k, due
			break
		}
		balance = due - pay
	}
	ia, err := value(interestAfter)
	if err != nil {
		return zero, err
	}
	saved, err := value(before - interestAfter)
	if err != nil {
		return zero, err
	}
	lp, err := value(last)
	if err != nil {
		return zero, err
	}
	return ExtraPaymentEffectResult[T]{
		Payment: first.Payment, PaymentsBefore: payments, PaymentsAfter: after,
		PaymentsSaved: payments - after, InterestBefore: before, InterestAfter: ia,
		InterestSaved: saved, LastPaymentAmount: lp,
	}, nil
}

// SavingsGoalResult is the answer of SavingsGoal.
type SavingsGoalResult[T Float] struct {
	Deposit, TotalDeposits, ValueOfStart, InterestEarned T
	ReachedWithoutDeposits                               bool
}

// SavingsGoal tells the deposit that reaches a savings target, with the interest earned.
// target is money above 0; startBalance is 0 or more. If the start balance alone reaches the
// target, the deposit is 0. Errors: InvalidInput naming the argument; NoValue for a result that
// is not finite.
func SavingsGoal[T Float](target, startBalance, ratePercentPerYear T, depositsPerYear, deposits uint32, when When) (SavingsGoalResult[T], error) {
	var zero SavingsGoalResult[T]
	if err := wtPositiveCheck("target", target); err != nil {
		return zero, err
	}
	if err := wtNonNegativeCheck("start_balance", startBalance); err != nil {
		return zero, err
	}
	if err := wtPercentCheck("rate_percent_per_year", ratePercentPerYear); err != nil {
		return zero, err
	}
	if err := wtFrequencyCheck("deposits_per_year", depositsPerYear); err != nil {
		return zero, err
	}
	if err := wtCountCheck("deposits", deposits); err != nil {
		return zero, err
	}
	r := wtPeriodRate(ratePercentPerYear, depositsPerYear)
	n := T(deposits)
	vos, err := value(startBalance * expT(n*ln1pT(r)))
	if err != nil {
		return zero, err
	}
	needed := target - vos
	if needed <= 0 {
		earned, err := value(vos - startBalance)
		if err != nil {
			return zero, err
		}
		return SavingsGoalResult[T]{ValueOfStart: vos, InterestEarned: earned, ReachedWithoutDeposits: true}, nil
	}
	deposit, err := SinkingFundPayment(r, n, needed, when)
	if err != nil {
		return zero, err
	}
	total, err := value(deposit * n)
	if err != nil {
		return zero, err
	}
	earned, err := value(target - startBalance - total)
	if err != nil {
		return zero, err
	}
	return SavingsGoalResult[T]{Deposit: deposit, TotalDeposits: total, ValueOfStart: vos, InterestEarned: earned}, nil
}
