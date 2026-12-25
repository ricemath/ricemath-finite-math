package finitemath

// Date is a calendar date of the proleptic Gregorian calendar; the year is in 1 to 9999.
type Date struct {
	Year  int32
	Month uint32
	Day   uint32
}

// Convention is a day count convention for DayCountFactorOf.
type Convention int

// The conventions. The values are those of the Rust enum order.
const (
	Thirty360BondBasis Convention = iota
	Thirty360European
	Actual360
	Actual365Fixed
	Actual364
	ActualActualIsda
	ActualActualIcma
)

// IcmaPeriod holds the extra terms of the ActualActualIcma convention.
type IcmaPeriod struct {
	NextCoupon Date
	Frequency  uint32
}

// DayCountFactor is a year fraction with its exact fraction Numerator / Denominator.
type DayCountFactor[T Float] struct {
	Numerator   int64
	Denominator int64
	Factor      T
}

var daysBeforeMonth = [13]int64{0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334}

// IsLeapYear tells you whether a year of the Gregorian calendar has 366 days.
func IsLeapYear(year int32) bool {
	return (year%4 == 0 && year%100 != 0) || year%400 == 0
}

func monthLength(year int32, month uint32) uint32 {
	switch month {
	case 2:
		if IsLeapYear(year) {
			return 29
		}
		return 28
	case 4, 6, 9, 11:
		return 30
	}
	return 31
}

func checkDate(name string, d Date) error {
	if d.Year < 1 || d.Year > 9999 {
		return check(false, name, "year must be in 1..=9999")
	}
	if d.Month < 1 || d.Month > 12 {
		return check(false, name, "month must be in 1..=12")
	}
	return check(d.Day >= 1 && d.Day <= monthLength(d.Year, d.Month), name, "day is not in the month")
}

func ordinal(d Date) int64 {
	p := int64(d.Year) - 1
	n := 365*p + p/4 - p/100 + p/400 + daysBeforeMonth[d.Month] + int64(d.Day)
	if d.Month > 2 && IsLeapYear(d.Year) {
		n++
	}
	return n
}

// DaysBetween tells you the number of days from start to end; it is negative if end is first.
// It returns an InvalidInputError if a date does not exist.
func DaysBetween(start, end Date) (int64, error) {
	if err := checkDate("start", start); err != nil {
		return 0, err
	}
	if err := checkDate("end", end); err != nil {
		return 0, err
	}
	return ordinal(end) - ordinal(start), nil
}

func thirty360(start, end Date, european bool) (num, den int64) {
	d1, d2 := int64(start.Day), int64(end.Day)
	d1 = min(d1, 30)
	if european || d1 > 29 {
		d2 = min(d2, 30)
	}
	num = 360*(int64(end.Year)-int64(start.Year)) + 30*(int64(end.Month)-int64(start.Month)) + (d2 - d1)
	return num, 360
}

func isda(start, end Date) (num, den int64) {
	var common, leap int64
	for y := start.Year; y <= end.Year; y++ {
		from, to := ordinal(Date{y, 1, 1}), ordinal(Date{y + 1, 1, 1})
		if y == start.Year {
			from = ordinal(start)
		}
		if y == end.Year {
			to = ordinal(end)
		}
		if IsLeapYear(y) {
			leap += to - from
		} else {
			common += to - from
		}
	}
	return common*366 + leap*365, 365 * 366
}

// DayCountFactorOf tells you the fraction of a year between two dates under a convention.
// The numerator and denominator are exact; the factor is their quotient in float64, rounded once to T.
// The icma argument is read only for ActualActualIcma and may be nil otherwise.
// It returns an InvalidInputError if a date does not exist, end is before start,
// or the ICMA terms are wrong.
func DayCountFactorOf[T Float](start, end Date, convention Convention, icma *IcmaPeriod) (DayCountFactor[T], error) {
	days, err := DaysBetween(start, end)
	if err != nil {
		return DayCountFactor[T]{}, err
	}
	if days < 0 {
		return DayCountFactor[T]{}, check(false, "end", "must not be before start")
	}
	var num, den int64
	switch convention {
	case Thirty360BondBasis:
		num, den = thirty360(start, end, false)
	case Thirty360European:
		num, den = thirty360(start, end, true)
	case Actual360:
		num, den = days, 360
	case Actual365Fixed:
		num, den = days, 365
	case Actual364:
		num, den = days, 364
	case ActualActualIsda:
		num, den = isda(start, end)
	case ActualActualIcma:
		if icma == nil {
			return DayCountFactor[T]{}, check(false, "icma", "is needed for ActualActualIcma")
		}
		if err := checkDate("next_coupon", icma.NextCoupon); err != nil {
			return DayCountFactor[T]{}, err
		}
		if icma.Frequency == 0 {
			return DayCountFactor[T]{}, check(false, "frequency", "must be at least 1")
		}
		period, err := DaysBetween(start, icma.NextCoupon)
		if err != nil {
			return DayCountFactor[T]{}, err
		}
		if period <= 0 || days > period {
			return DayCountFactor[T]{}, check(false, "next_coupon", "must be after start and not before end")
		}
		num, den = days, int64(icma.Frequency)*period
	default:
		return DayCountFactor[T]{}, check(false, "convention", "is not known")
	}
	if num < 0 || den < 0 {
		return DayCountFactor[T]{}, check(false, "end", "day count out of range")
	}
	return DayCountFactor[T]{Numerator: num, Denominator: den, Factor: T(float64(num) / float64(den))}, nil
}
