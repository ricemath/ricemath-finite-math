# Replay tests/data/simplex_cases.tsv through lp_solve and lp_solve_exact.

test_that("the reference cases agree", {
  path <- file.path("..", "..", "..", "tests", "data", "simplex_cases.tsv")
  if (!file.exists(path)) path <- file.path(Sys.getenv("RICEMATH_REPO", "."), "tests", "data", "simplex_cases.tsv")
  lines <- grep("^#", readLines(path), value = TRUE, invert = TRUE)
  lines <- lines[nzchar(lines)]
  expect_gte(length(lines), 120)
  frac <- function(t) { p <- as.numeric(strsplit(t, "/", fixed = TRUE)[[1]]); if (length(p) == 2L) p[1] / p[2] else p }
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    tok <- function(i) strsplit(f[i], " ", fixed = TRUE)[[1]]
    c0 <- tok(5); b0 <- tok(8); rel <- tok(7)
    m <- length(b0); n <- length(c0)
    a0 <- matrix(tok(6), m, n, byrow = TRUE)
    r <- lp_solve_exact(f[2], c0, a0, rel, b0)
    expect_identical(r$status, if (f[1] == "opt") "optimal" else f[1])
    if (f[1] == "opt") expect_equal(frac(r$objective), frac(f[9]), tolerance = 1e-12)
    den <- function(v) all(vapply(strsplit(v, "/", fixed = TRUE), function(p) { d <- if (length(p) == 2L) as.numeric(p[2]) else 1; bitwAnd(d, d - 1) == 0 }, TRUE))
    if (den(c0) && den(tok(6)) && den(b0)) {
      d <- lp_solve(f[2], vapply(c0, frac, 0), matrix(vapply(tok(6), frac, 0), m, n, byrow = TRUE), rel, vapply(b0, frac, 0))
      expect_identical(d$status, r$status)
      if (f[1] == "opt") expect_equal(d$objective, frac(f[9]), tolerance = 1e-9)
    }
  }
})

test_that("a wrong shape is an R error", {
  e <- tryCatch(lp_solve("max", c(1, 2), matrix(1, 1, 1), "<=", 1), ricemath_error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_identical(e$field, "a")
})
