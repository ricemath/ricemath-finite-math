# Extracted from test-errors.R:38

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathfinitemath", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
caught <- function(expr) tryCatch({
  expr
  NULL
}, ricemath_error = function(e) e)

# test -------------------------------------------------------------------------
expect_identical(status_name(0), "RM_FINITE_OK")
