# Bonds, zero-coupon prices, day counts and the step form of linear programming. Written by hand.
# Copyright (c) 2026 Kevin J. Rice.

bond_args <- function(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction) {
  list(num(face, "face"), num(coupon_rate, "coupon_rate"), whole(frequency, "frequency"),
       whole(periods, "periods"), num(redemption, "redemption"),
       num(next_coupon_fraction, "next_coupon_fraction"))
}

# Dirty price, accrued interest and clean price of a bond.
bond_price <- function(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate) {
  a <- bond_args(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
  r <- .Call(C_w_bond_price, a[[1]], a[[2]], a[[3]], a[[4]], a[[5]], a[[6]], num(yield_rate, "yield_rate"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  c(dirty = r[1], accrued = r[2], clean = r[3])
}

# The yield of a bond for a dirty price.
bond_yield <- function(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction) {
  a <- bond_args(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
  r <- .Call(C_w_bond_yield, num(dirty_price, "dirty_price"), a[[1]], a[[2]], a[[3]], a[[4]], a[[5]], a[[6]])
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

# Macaulay and modified duration, convexity and the price change for one basis point.
bond_duration <- function(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate) {
  a <- bond_args(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
  r <- .Call(C_w_bond_duration, a[[1]], a[[2]], a[[3]], a[[4]], a[[5]], a[[6]], num(yield_rate, "yield_rate"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  c(macaulay = r[1], modified = r[2], convexity = r[3], price_change_1bp = r[4])
}

zero_coupon_price <- function(face, yield_rate, frequency, years) {
  r <- .Call(C_w_zero_coupon_price, num(face, "face"), num(yield_rate, "yield_rate"),
             whole(frequency, "frequency"), num(years, "years"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

zero_coupon_yield <- function(price, face, frequency, years) {
  r <- .Call(C_w_zero_coupon_yield, num(price, "price"), num(face, "face"),
             whole(frequency, "frequency"), num(years, "years"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

# A date is c(year, month, day).
date3 <- function(d, name) {
  if (!is.numeric(d) || length(d) != 3L || anyNA(d) || any(d != floor(d)))
    refuse(1L, name, "a date is c(year, month, day) with whole numbers")
  as.double(d)
}

day_count_conventions <- c("30/360", "30E/360", "Actual/360", "Actual/365", "Actual/364",
                           "Actual/Actual ISDA", "Actual/Actual ICMA")

days_between <- function(start, end) {
  r <- .Call(C_w_days_between, date3(start, "start"), date3(end, "end"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

# The factor, with the exact fraction as numerator and denominator.
day_count_factor <- function(start, end, convention, next_coupon = c(0, 0, 0), frequency = 0) {
  k <- match(convention, day_count_conventions)
  if (length(convention) != 1L || is.na(k))
    refuse(1L, "convention", paste0("use one of ", paste0("\"", day_count_conventions, "\"", collapse = ", ")))
  r <- .Call(C_w_day_count_factor, date3(start, "start"), date3(end, "end"), as.integer(k - 1L),
             date3(next_coupon, "next_coupon"), whole(frequency, "frequency"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  c(factor = r[1], numerator = r[2], denominator = r[3])
}

is_leap_year <- function(year) {
  if (!is.numeric(year) || length(year) != 1L || !is.finite(year) || year != floor(year) || abs(year) > 2147483647)
    refuse(1L, "year", "one whole number is needed")
  r <- .Call(C_w_is_leap_year, as.integer(year))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

# Solve exactly and give every tableau. Each tableau has phase, entering and leaving (NA when none),
# and `cells`, a character matrix of fractions with rows + 1 rows and cols + 1 columns.
# When `on_tableau` is a function, it is called with each tableau after the solve.
lp_solve_steps <- function(sense, c, a, relations, b, on_tableau = NULL) {
  s <- lp_shape(sense, c, a, relations, b)
  if (!is.null(on_tableau) && !is.function(on_tableau)) refuse(1L, "on_tableau", "a function or NULL is needed")
  fc <- lp_split(c, "c"); fa <- lp_split(as.vector(t(a)), "a"); fb <- lp_split(b, "b")
  r <- .Call(C_w_lp_solve_steps, s$sense, fc$num, fc$den, fa$num, fa$den, s$rel, fb$num, fb$den)
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  tableaux <- lapply(r$tableaux, function(t) {
    list(phase = t$phase, entering = t$entering + 1, leaving = t$leaving + 1, rows = t$rows, cols = t$cols,
         cells = matrix(lp_text(t$num, t$den), t$rows + 1, t$cols + 1, byrow = TRUE))
  })
  if (!is.null(on_tableau)) for (t in tableaux) on_tableau(t)
  list(status = lp_names[r$status + 1L], tableaux = tableaux)
}
