# Methods of src/daycount.rs

Dates are (year, month, day) of the proleptic Gregorian calendar, year 1 to 9999. Integer arithmetic only.

## is_leap_year

Tells whether a year has 366 days.
Definition: the Gregorian rule: a year is a leap year when it is divisible by 4 and not by 100, or it is divisible
by 400.

## days_between

Calculates the number of days from one date to another (negative if the end is first).
Equation: ordinal(end) - ordinal(start), with ordinal = 365 (y - 1) + floor((y - 1)/4) - floor((y - 1)/100) +
floor((y - 1)/400) + (days in the months before) + day (+ 1 after February in a leap year); 0001-01-01 is 1.
Steps: check both dates exist (year range, month, day in the month); compute both ordinals; subtract.
Definition: the day number of a date is defined as the count of days from 0001-01-01, using the lengths of the
Gregorian years of the rule in is_leap_year; the function subtracts two day numbers.

## day_count_factor

Calculates the fraction of a year between two dates under a convention, as an exact numerator and denominator
and their quotient.
Equations by `Convention`: 30/360 bond basis: D1 = min(D1, 30); if D1 > 29 then D2 = min(D2, 30). 30E/360:
D1 = min(D1, 30), D2 = min(D2, 30). The day count of these two is 360 (Y2 - Y1) + 30 (M2 - M1) + (D2 - D1) over
360. Actual/360, Actual/365 fixed and Actual/364: days_between over 360, 365 or 364. Actual/Actual ISDA: days in
non-leap years over 365 plus days in leap years over 366 (the start day counts, the end day does not; the code
keeps the numerator d_common 366 + d_leap 365 over 365 366). Actual/Actual ICMA for a regular period:
days(start, end)/(frequency days(start, next_coupon)).
Steps: check the dates, `start <= end`, and for ICMA `start < next_coupon`, `end <= next_coupon` and frequency >= 1;
compute the two whole numbers; divide once in f64 and round once to the caller's type.
Source: the rules of the conventions are those of the Wikipedia article "Day count convention".
