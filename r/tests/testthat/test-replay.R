# Replay every case of the repository fixtures, as the native library computes it.

words <- function(text) {
  if (text == "-") return(numeric(0))
  vapply(strsplit(text, ",", fixed = TRUE)[[1]], function(w) {
    bytes <- as.raw(strtoi(substring(w, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", size = 8, endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}

# Turn the flat input list of a case into the arguments of the R function.
shaped <- function(name, v) {
  # A list of the wrong length becomes one column, which the package refuses.
  m <- function(x, r, c) {
    if (length(x) != r * c) return(matrix(x, ncol = 1))
    matrix(x, r, c, byrow = TRUE)
  }
  n <- v[1]
  switch(name,
    npv = list(v[1], v[-1]),
    irr = list(v),
    mirr = list(v[-(1:2)], v[1], v[2]),
    add = {
      k <- n * v[2]
      list(m(v[2 + seq_len(k)], n, v[2]), m(v[-seq_len(2 + k)], n, v[2]))
    },
    multiply = {
      b <- v[-seq_len(3 + n * v[2])]
      # With no rows, a flat case has no place for extra values: keep k * p.
      if (n == 0) b <- head(b, v[2] * v[3])
      list(m(v[3 + seq_len(n * v[2])], n, v[2]), m(b, v[2], v[3]))
    },
    power = list(m(v[-(1:2)], n, n), v[2]),
    determinant = , inverse = , fundamental_matrix = , expected_steps = ,
    stationary_distribution = list(m(v[-1], n, n)),
    solve = list(m(v[1 + seq_len(n * n)], n, n), v[-seq_len(1 + n * n)]),
    distribution_after = list(m(v[2 + seq_len(n * n)], n, n), v[-seq_len(2 + n * n)], v[2]),
    absorption_probabilities = list(m(v[2 + seq_len(n * n)], n, n),
                                    m(v[-seq_len(2 + n * n)], n, v[2])),
    is_row_stochastic = list(m(v[-(1:2)], n, n), v[2]),
    schedule = as.list(v[1:3]),
    as.list(v))
}

replay <- function(f) {
  name <- f[3]
  v <- words(f[6])
  args <- shaped(name, v)
  if ("when" %in% names(formals(name))) args$when <- as.integer(f[5])
  args$single <- f[2] == "f32"
  got <- tryCatch(do.call(name, args), ricemath_error = function(e) e)
  if (f[7] != "0") {
    return(inherits(got, "ricemath_error") && got$kind == as.integer(f[7]))
  }
  if (inherits(got, "ricemath_error")) return(FALSE)
  if (name == "schedule") got <- unlist(got[v[4], 2:5], use.names = FALSE)
  if (is.matrix(got)) got <- t(got)
  identical(as.double(got), words(f[8]))
}

test_that("each function agrees with the C results of the fixtures", {
  path <- Sys.getenv("RICEMATH_FINITE_MATH_RESULTS")
  expect_true(file.exists(path))
  lines <- readLines(path)
  end <- lines[length(lines)]
  lines <- lines[-length(lines)]
  rows <- strsplit(lines, "\t", fixed = TRUE)
  expect_identical(end, paste("END", length(rows)))
  ok <- vapply(rows, replay, logical(1))
  expect_identical(head(lines[!ok], 10), character(0))

  # Every computing function of the header has cases in both precisions.
  header <- readLines(Sys.getenv("RICEMATH_HEADER"))
  found <- regmatches(header, regexpr("^int32_t rm_finite_\\w+(?=\\()", header, perl = TRUE))
  # The forms of this language come with its own task.
  all_names <- sub("^int32_t rm_finite_", "", found)
  forms <- grepl("_(ratio|i64)$", all_names) & sub("_(ratio|i64)$", "", all_names) %in% all_names
  found <- found[!forms]
  # The dated functions are replayed from tests/fixtures/dated.tsv in test-dated.R.
  dated <- c("npv_dated", "irr_dated", "xnpv", "xnpv_with", "xirr", "xirr_all", "xnpv_u", "xirr_u")
  dated <- c(dated, paste0(dated, "_f32"))
  # The four whole-task functions give a record of several results; the single functions that they join are in this language.
  whole <- c("loan_summary", "loan_compare", "extra_payment_effect", "savings_goal")
  wanted <- setdiff(sub("^int32_t rm_finite_", "", found), c("error_kind", "lp_solve", "lp_solve_exact", "lp_solve_steps", dated, whole))
  # The bond, zero-coupon and day count functions are replayed from tests/fixtures/bonds.tsv and daycount.tsv in test-bonds.R.
  wanted <- wanted[!grepl("^(bond_|zero_coupon_|day_count_factor|days_between|is_leap_year)", wanted)]
  seen <- vapply(rows, function(f) paste0(f[3], if (f[2] == "f32") "_f32" else ""), "")
  expect_identical(setdiff(wanted, seen), character(0))
})
