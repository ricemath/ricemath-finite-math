# Input that is not accepted gives an R error; the session continues.

caught <- function(expr) tryCatch({
  expr
  NULL
}, ricemath_error = function(e) e)

test_that("the C library error reaches the caller", {
  e <- caught(pmt(-2, 60, 10000, 0))
  expect_identical(e$kind, 1L)
  expect_identical(e$field, "rate")
  expect_identical(error_kind(e$code), 1L)
  expect_identical(error_kind_name(e$code), e$kind_name)
  expect_identical(caught(irr(c(1, 2)))$kind, 5L)
  expect_identical(caught(inverse(matrix(0, 2, 2)))$kind, 3L)
  expect_identical(caught(fv(0.01, 10, -1, 0, when = 7))$kind, 1L)
})

test_that("bad shapes, sizes and types are refused", {
  expect_identical(caught(add(matrix(1, 2, 2), matrix(1, 3, 2)))$kind, 2L)
  expect_identical(caught(solve(diag(2), 1))$kind, 2L)
  expect_identical(caught(determinant(matrix(1, 2, 3)))$kind, 2L)
  expect_identical(caught(determinant(1:4))$kind, 1L)
  expect_identical(caught(schedule(0.01, -1, 100))$kind, 1L)
  expect_identical(caught(schedule(0.01, 1.5, 100))$kind, 1L)
  expect_identical(caught(pv("a", 1, 1, 0))$kind, 1L)
})

test_that("empty and missing values give errors", {
  expect_false(is.null(caught(npv(0.1, numeric(0)))))
  expect_false(is.null(caught(npv(0.1, numeric(0), single = TRUE))))
  expect_false(is.null(caught(determinant(matrix(0, 0, 0)))))
  expect_false(is.null(caught(fv(NA, 10, -1, 0))))
  expect_gt(pmt(0.005, 60, -10000, 0), 0)
})

test_that("names and version come from the library", {
  expect_identical(status_name(0), "RM_FINITE_OK")
  expect_match(library_version(), "^[0-9]+\\.")
})
