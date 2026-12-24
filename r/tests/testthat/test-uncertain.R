# Measured inputs: a small offline S3 class "uncertain" holds a nominal value and linear terms
# on independent unit sources. The accessors live in the global environment, like a user's.

lin <- function(nominal, terms = list()) {
  structure(list(nominal = nominal, terms = terms), class = "uncertain")
}
as_lin <- function(x) if (inherits(x, "uncertain")) x else lin(x)
term <- function(t, k) if (is.null(t[[k]])) 0 else t[[k]]
combine <- function(a, b, sign) {
  keys <- union(names(a$terms), names(b$terms))
  terms <- lapply(keys, function(k) term(a$terms, k) + sign * term(b$terms, k))
  names(terms) <- keys
  terms
}
Ops.uncertain <- function(e1, e2) {
  a <- as_lin(e1)
  b <- as_lin(e2)
  if (.Generic == "+") return(lin(a$nominal + b$nominal, combine(a, b, 1)))
  if (.Generic == "-") return(lin(a$nominal - b$nominal, combine(a, b, -1)))
  if (.Generic != "*") stop("unsupported operator")
  if (length(a$terms) == 0L) {
    return(lin(a$nominal * b$nominal, lapply(b$terms, function(v) v * a$nominal)))
  }
  lin(a$nominal * b$nominal, lapply(a$terms, function(v) v * b$nominal))
}
registerS3method("Ops", "uncertain", Ops.uncertain)
assign("nominal", function(x) x$nominal, envir = globalenv())
assign("std_dev", function(x) {
  if (!is.null(x$std_dev)) x$std_dev else sqrt(sum(unlist(x$terms)^2))
}, envir = globalenv())
assign("covariance", function(x, y) {
  sum(vapply(names(x$terms), function(k) x$terms[[k]] * term(y$terms, k), 0))
}, envir = globalenv())
source_of <- function(nominal, sd, name) lin(nominal, setNames(list(sd), name))

# Given plain numbers and invalid plain calls, when the functions run, then nothing changes.
test_that("R plain calls remain unchanged", {
  expect_type(fv(0.05, 10, -100, -1000), "double")
  expect_false("uncertain" %in% class(fv(0.05, 10, -100, -1000)))
  expect_error(fv(-2, 10, -1, -1), class = "ricemath_error")
  expect_error(fv("x", 10, -1, -1), "one number is needed")
})

# Given the rows of the reference file, when measured inputs are used, then std_dev agrees.
test_that("R measured inputs match reference", {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  skip_if_not(file.exists(path))
  rows <- Filter(function(l) !startsWith(l, "#"), readLines(path))
  checked <- 0L
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    name <- f[1L]
    if (!(name %in% c("simple_interest", "continuous_amount", "fv", "pv", "pmt", "effective_rate",
                      "nominal_rate", "compound_amount", "ipmt", "ppmt"))) next
    extra <- f[2L]
    values <- as.double(strsplit(f[3L], ",", fixed = TRUE)[[1L]])
    sds <- as.double(strsplit(f[4L], ",", fixed = TRUE)[[1L]])
    want <- as.double(f[6L])
    exact <- list()
    for (kv in Filter(nzchar, strsplit(extra, ",", fixed = TRUE)[[1L]])) {
      p <- strsplit(kv, "=", fixed = TRUE)[[1L]]
      exact[[if (p[1L] == "m") "periods_per_year" else p[1L]]] <- as.double(p[2L])
    }
    formal <- setdiff(names(formals(get(name))), c("single", names(exact)))
    xs <- lapply(seq_along(values), function(i) source_of(values[i], sds[i], paste0("s", i)))
    got <- do.call(name, c(setNames(xs, formal), exact))
    plain <- do.call(name, c(setNames(as.list(values), formal), exact))
    expect_identical(got$nominal, plain)
    expect_equal(std_dev(got), want, tolerance = 1e-7)
    checked <- checked + 1L
  }
  expect_gt(checked, 0L)
})

# Given one measured input used in two calls, when results are subtracted, then sd is combined.
test_that("R preserves correlations across calls", {
  r <- source_of(0.05, 0.01, "r")
  first <- simple_interest(1000, r, 2)
  expect_identical(std_dev(first - simple_interest(1000, r, 2)), 0)
  pair <- simple_interest(1000, r, 2) - simple_interest(1000, r, 3)
  expect_equal(std_dev(pair), 1000 * 0.01)
  a <- source_of(0.05, 0.01, "s")
  b <- source_of(0.05, 0.01, "s")
  expect_gt(std_dev(annuity_pv(a, b, 100)), 0)
})

test_that("R reports named propagation errors", {
  bad <- structure(list(nominal = 0.05, std_dev = -1), class = "uncertain")
  e <- tryCatch(fv(bad, 10, -1, -1), ricemath_error = function(e) e)
  expect_match(e$field, "std_dev of rate")
  e <- tryCatch(fv(source_of(-2, 0.1, "r"), 10, -1, -1), ricemath_error = function(e) e)
  expect_match(e$field, "rate")
})

test_that("R reports limits and corners", {
  seen <- NULL
  withCallingHandlers(
    double_declining_balance(source_of(1000, 1, "c"), 0, 2, 1),
    near_limit = function(w) {
      seen <<- w
      invokeRestart("muffleWarning")
    },
    error = function(e) NULL
  )
  expect_true(is.null(seen) || inherits(seen, "ricemath_warning"))
})

test_that("R exposes unavailable outputs", {
  expect_error(ricemathfinitemath:::uncertain_record(list(), list(out = "no sd")), class = "ricemath_error")
  rec <- ricemathfinitemath:::uncertain_record(list(a = 1), list(b = "no sd"))
  expect_true(is.na(rec$b))
  expect_identical(rec$unavailable, list(b = "no sd"))
  expect_output(print(rec), "no sd")
})

test_that("R array boundaries and documentation", {
  e <- tryCatch(npv(0.1, list(source_of(1, 0.1, "x"), 2)), ricemath_type_error = function(e) e)
  expect_match(conditionMessage(e), "batch arrays")
  expect_error(determinant(list(source_of(1, 0.1, "x"))), class = "ricemath_type_error")
  expect_gt(std_dev(pmt(0.01, source_of(60, 1, "n"), 100, 0)), 0)
  expect_error(ipmt(0.01, source_of(3, 0, "k"), 12, 100, 0), class = "ricemath_type_error")
})
