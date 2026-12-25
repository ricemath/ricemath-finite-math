\name{bond_price}
\alias{bond_price}
\alias{bond_yield}
\alias{bond_duration}
\alias{zero_coupon_price}
\alias{zero_coupon_yield}
\alias{day_count_factor}
\alias{days_between}
\alias{is_leap_year}
\title{Bonds, zero-coupon bonds and day counts}
\usage{
bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
zero_coupon_price(face, yield_rate, frequency, years)
zero_coupon_yield(price, face, frequency, years)
day_count_factor(start, end, convention, next_coupon = c(0, 0, 0), frequency = 0)
days_between(start, end)
is_leap_year(year)
}
\arguments{
\item{face, redemption, dirty_price, price}{Money amounts.}
\item{coupon_rate, yield_rate}{Annual rates.}
\item{frequency, periods}{Coupons for each year, and the number of coupons left (whole numbers).}
\item{next_coupon_fraction}{The part of the first coupon period that is left.}
\item{years}{Time to maturity in years.}
\item{start, end, next_coupon}{A date as c(year, month, day).}
\item{convention}{One of "30/360", "30E/360", "Actual/360", "Actual/365", "Actual/364", "Actual/Actual ISDA", "Actual/Actual ICMA".}
\item{year}{A whole number.}
}
\description{bond_price gives the dirty price, the accrued interest and the clean price. bond_duration gives the Macaulay and modified duration, the convexity and the price change for one basis point. day_count_factor gives the factor and its exact fraction. An invalid input is an error of class ricemath_error.}
