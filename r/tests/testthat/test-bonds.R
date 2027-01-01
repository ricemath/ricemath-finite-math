# Replay tests/fixtures/bonds.tsv and daycount.tsv through the bond and day count functions; steps; invalid input.

fixture <- function(name, kind) {
  path <- file.path("..", "..", "..", "tests", "fixtures", name)
  if (!file.exists(path)) path <- file.path(Sys.getenv("RICEMATH_REPO", "."), "tests", "fixtures", name)
  lines <- grep(paste0("^", kind, "\t"), readLines(path), value = TRUE)
  lapply(strsplit(lines, "\t", fixed = TRUE), `[`, -1L)
}
eps <- 2^-52
day_count_conventions <- c("30/360", "30E/360", "Actual/360", "Actual/365", "Actual/364", "Actual/Actual ISDA")
rel <- function(y, o) abs(y - o) / max(abs(o), 1e-300) / eps

test_that("price, duration, yield and zero coupon agree with the reference", {
  rows <- fixture("bonds.tsv", "price")
  expect_gt(length(rows), 150)
  for (r in rows) {
    v <- as.numeric(r)
    p <- bond_price(v[1], v[2], v[3], v[4], v[5], v[6], v[7])
    expect_lte(max(rel(p[["dirty"]], v[8]), rel(p[["accrued"]], v[9]), rel(p[["clean"]], v[10])), 16)
    d <- bond_duration(v[1], v[2], v[3], v[4], v[5], v[6], v[7])
    expect_lte(max(rel(d[["macaulay"]], v[11]), rel(d[["modified"]], v[12]), rel(d[["convexity"]], v[13]),
                   rel(d[["price_change_1bp"]], v[14])), 256)
  }
  for (r in fixture("bonds.tsv", "yield")) {
    v <- as.numeric(r)
    y <- bond_yield(v[7], v[1], v[2], v[3], v[4], v[5], v[6])
    md <- bond_duration(v[1], v[2], v[3], v[4], v[5], v[6], v[8])[["modified"]]
    expect_lte(abs(y - v[8]) / (eps * (abs(v[8]) + 1 / md)), 16)
  }
  zero <- fixture("bonds.tsv", "zero")
  expect_gt(length(zero), 20)
  for (r in zero) {
    v <- as.numeric(r)
    expect_lte(rel(zero_coupon_price(v[1], v[4], v[2], v[3]), v[5]), 16)
    expect_equal(zero_coupon_yield(v[5], v[1], v[2], v[3]), v[6], tolerance = 1e-9)
  }
})

test_that("day counts agree with the reference", {
  frac <- function(s) { p <- as.numeric(strsplit(s, "/", fixed = TRUE)[[1]]); if (length(p) == 1L) c(p, 1) else p }
  pairs <- fixture("daycount.tsv", "pair")
  expect_identical(length(pairs), 2000L)
  for (r in pairs) {
    a <- as.numeric(r[1:3]); b <- as.numeric(r[4:6])
    expect_identical(days_between(a, b), as.numeric(r[7]))
    for (k in 1:6) {
      got <- day_count_factor(a, b, day_count_conventions[k])
      f <- frac(r[7 + k])
      expect_equal(got[["numerator"]] * f[2], f[1] * got[["denominator"]])
    }
  }
  icma <- fixture("daycount.tsv", "icma")
  expect_identical(length(icma), 300L)
  for (r in icma) {
    got <- day_count_factor(as.numeric(r[1:3]), as.numeric(r[4:6]), "Actual/Actual ICMA", as.numeric(r[7:9]), as.numeric(r[10]))
    f <- frac(r[11])
    expect_equal(got[["numerator"]] * f[2], f[1] * got[["denominator"]])
  }
  expect_true(is_leap_year(2000)); expect_true(is_leap_year(2024)); expect_false(is_leap_year(1900))
})

test_that("an invalid input is a ricemath_error", {
  err <- function(expr) tryCatch(expr, ricemath_error = function(e) e)
  expect_s3_class(err(bond_price(100, 0.05, 0, 1, 100, 1, 0.05)), "ricemath_error")
  expect_s3_class(err(days_between(c(2023, 2, 30), c(2023, 3, 1))), "ricemath_error")
  expect_s3_class(err(day_count_factor(c(2023, 1, 1), c(2023, 2, 1), "nope")), "ricemath_error")
  expect_s3_class(err(is_leap_year("a")), "ricemath_error")
  expect_s3_class(err(zero_coupon_price(100, 0.05, 1.5, 2)), "ricemath_error")
  expect_s3_class(err(bond_yield(NA, 100, 0.05, 1, 1, 100, 1)), "ricemath_error")
})

test_that("lp_solve_steps shows each tableau and agrees with lp_solve_exact", {
  seen <- 0
  r <- lp_solve_steps("max", 1, matrix(1, 1, 1), "<=", 2, function(t) seen <<- seen + 1)
  expect_identical(r$status, "optimal")
  expect_identical(length(r$tableaux), 2L)
  expect_identical(seen, 2)
  expect_true(is.na(r$tableaux[[2]]$entering))
  expect_equal(dim(r$tableaux[[2]]$cells), c(r$tableaux[[2]]$rows + 1, r$tableaux[[2]]$cols + 1))
  a <- matrix(c(1, 0, 0, 2, 3, 2), 3, 2, byrow = TRUE)
  s <- lp_solve_steps("max", c(3, 5), a, rep("<=", 3), c(4, 12, 18))
  expect_identical(s$status, lp_solve_exact("max", c(3, 5), a, rep("<=", 3), c(4, 12, 18))$status)
  expect_gt(length(s$tableaux), 1)
  expect_s3_class(tryCatch(lp_solve_steps("big", 1, matrix(1, 1, 1), "<=", 1), ricemath_error = function(e) e), "ricemath_error")
  expect_s3_class(tryCatch(lp_solve_steps("max", 1, matrix(1, 1, 1), "<=", 1, on_tableau = 3), ricemath_error = function(e) e), "ricemath_error")
})

test_that("every function of the C header is in the package", {
  header <- readLines(Sys.getenv("RICEMATH_HEADER"))
  found <- regmatches(header, regexpr("^int32_t rm_finite_\\w+(?=\\()", header, perl = TRUE))
  names <- sub("^int32_t rm_finite_", "", found)
  # The forms of this language come with its own task.
  all_names <- sub("^int32_t rm_finite_", "", found)
  forms <- grepl("_(ratio|i64)$", all_names) & sub("_(ratio|i64)$", "", all_names) %in% all_names
  found <- found[!forms]
  # The four whole-task functions give a record of several results; the single functions that they join are in this language.
  whole <- c("loan_summary", "loan_compare", "extra_payment_effect", "savings_goal")
  names <- names[!grepl("_f32$|_ratio$|_i64$|_propagate|^error_kind$", names) & !(names %in% whole)]
  # The dated functions have their own file, test-dated.R; the package exports them under the same names.
  missing <- names[!vapply(names, exists, TRUE, envir = asNamespace("ricemathfinitemath"))]
  expect_identical(missing, character(0))
})
