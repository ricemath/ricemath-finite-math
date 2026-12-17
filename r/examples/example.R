library(ricemathfinitemath)

# A loan of 10 000 at 6 % a year, paid in 60 monthly payments.
rate <- 0.06 / 12
cat(sprintf("monthly payment: %.2f\n", pmt(rate, 60, 10000, 0)))
cat(sprintf("total interest: %.2f\n", total_interest(rate, 60, 10000)))

# A rate of -200 % is not accepted.
text <- tryCatch(pmt(-2, 60, 10000, 0), ricemath_error = conditionMessage)
cat(text, "\n", sep = "")
