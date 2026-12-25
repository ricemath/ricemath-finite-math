# Replays the xnpv and xirr rows of tests/fixtures/dated.tsv with the tolerance of
# tests/dated.rs (64 eps), and tests invalid input and the date types.

fixture <- function() {
  for (path in c("../../../tests/fixtures/dated.tsv", "../../tests/fixtures/dated.tsv",
                 file.path(Sys.getenv("RICEMATH_REPO", "."), "tests/fixtures/dated.tsv"))) {
    if (file.exists(path)) return(readLines(path))
  }
  stop("dated.tsv not found")
}

rows <- function(kind) {
  lines <- fixture()
  lines <- lines[startsWith(lines, paste0(kind, "\t"))]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(x) as.numeric(x[-1]))
}

test_that("xnpv replays the reference rows", {
  worst <- 0
  rs <- rows("xnpv")
  expect_gte(length(rs), 21)
  for (v in rs) {
    k <- v[2]
    got <- xnpv(v[1], v[2 + seq_len(k)], v[2 + k + seq_len(k)])
    worst <- max(worst, abs(got - v[3 + 2 * k]) / (v[4 + 2 * k] * .Machine$double.eps))
  }
  expect_lte(worst, 64)
})

test_that("xirr replays the reference rows", {
  worst <- 0
  rs <- rows("xirr")
  expect_gte(length(rs), 18)
  for (v in rs) {
    k <- v[1]
    o <- v[1 + 2 * k + 1:3]
    got <- xirr(v[1 + seq_len(k)], v[1 + k + seq_len(k)])
    x <- 1 + o[1]
    allowed <- max(.Machine$double.eps * o[2] / abs(o[3]) * x, .Machine$double.eps * x)
    worst <- max(worst, abs(got - o[1]) / allowed)
  }
  expect_lte(worst, 64)
})

test_that("dates give the same result as day numbers; a time of day is cut", {
  a <- c(-10000, 2750, 4250)
  d <- as.Date("2008-01-01") + c(0, 60, 303)
  expect_identical(xnpv(0.09, a, d), xnpv(0.09, a, as.numeric(d)))
  t <- as.POSIXct("2008-01-01 23:59:59", tz = "UTC") + c(0, 60, 303) * 86400
  expect_identical(xnpv(0.09, a, t), xnpv(0.09, a, d))
})

test_that("the other functions answer", {
  expect_equal(npv_dated(0.1, c(-100, 110), c(0, 1)), 0, tolerance = 1e-12)
  expect_equal(irr_dated(c(-100, 110), c(0, 1)), 0.1, tolerance = 1e-12)
  expect_equal(xnpv_with(0.1, c(-100, 110), c(0, 360), 360), 0, tolerance = 1e-12)
  r <- xirr_all(c(-100, 110), c(0, 365), -0.5, 2)
  expect_equal(r, 0.1, tolerance = 1e-9)
  u <- xnpv_u(0.05, 0.01, c(-100, 110), c(1, 1), c(0, 365))
  expect_named(u, c("value", "std_dev"))
  expect_gt(u[["std_dev"]], 0)
  w <- xirr_u(c(-100, 110), c(1, 1), c(0, 365))
  expect_equal(w[["value"]], 0.1, tolerance = 1e-9)
  expect_equal(xnpv(0.05, c(-100, 110), c(0, 365), single = TRUE),
               xnpv(0.05, c(-100, 110), c(0, 365)), tolerance = 1e-5)
})

test_that("invalid input is an error and the error does not cross the call", {
  expect_error(xnpv(0.05, c(1, 2), 0), "as many values")
  expect_error(xnpv(0.05, c(1, 2), c(10, 5)))
  expect_error(xnpv(0.05, c(1, 2), c(0.5, 3)))
  expect_error(xirr(c(1, 2), c(0, 30)))
})
