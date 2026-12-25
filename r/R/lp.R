# Linear programming. Written by hand. Copyright (c) 2026 Kevin J. Rice.

lp_names <- c("optimal", "infeasible", "unbounded")

lp_shape <- function(sense, c, a, relations, b) {
  if (!(identical(sense, "max") || identical(sense, "min")))
    refuse(1L, "sense", "use \"max\" or \"min\"")
  n <- length(c); m <- length(b)
  if (n < 1L || m < 1L || n > 64L || m > 64L) refuse(1L, "n", "n and m must be 1 to 64")
  if (!is.matrix(a) || nrow(a) != m || ncol(a) != n) refuse(2L, "a", "a must be a matrix of m rows and n columns")
  if (length(relations) != m) refuse(2L, "relations", "one relation for each row is needed")
  codes <- match(relations, c("<=", "=", ">="))
  if (anyNA(codes)) refuse(1L, "relations", "use \"<=\", \"=\" or \">=\"")
  list(sense = if (sense == "max") 0L else 1L, rel = as.integer(codes) - 2L)
}

# Split fractions such as "3/4", "5" or numbers into numerators and denominators.
lp_split <- function(x, name) {
  t <- as.character(x)
  parts <- strsplit(t, "/", fixed = TRUE)
  num <- suppressWarnings(as.numeric(vapply(parts, `[`, "", 1L)))
  den <- suppressWarnings(as.numeric(vapply(parts, function(p) if (length(p) > 1L) p[2L] else "1", "")))
  if (anyNA(num) || anyNA(den) || any(den <= 0) || any(lengths(parts) > 2L))
    refuse(1L, name, "a fraction such as \"3/4\" is needed")
  list(num = num, den = den)
}

lp_text <- function(num, den) {
  g <- function(a, b) { while (b != 0) { t <- a %% b; a <- b; b <- t }; abs(a) }
  vapply(seq_along(num), function(i) {
    d <- g(num[i], den[i])
    if (d == 0) d <- 1
    n <- num[i] / d; q <- den[i] / d
    if (q == 1) format(n, scientific = FALSE) else paste0(format(n, scientific = FALSE), "/", format(q, scientific = FALSE))
  }, "")
}

lp_solve <- function(sense, c, a, relations, b) {
  s <- lp_shape(sense, c, a, relations, b)
  r <- .Call(C_w_lp_solve, s$sense, vec(c, "c"), as.double(t(a)), s$rel, vec(b, "b"))
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r$status <- lp_names[r$status + 1L]
  r
}

lp_solve_exact <- function(sense, c, a, relations, b) {
  s <- lp_shape(sense, c, a, relations, b)
  fc <- lp_split(c, "c"); fa <- lp_split(as.vector(t(a)), "a"); fb <- lp_split(b, "b")
  r <- .Call(C_w_lp_solve_exact, s$sense, fc$num, fc$den, fa$num, fa$den, s$rel, fb$num, fb$den)
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  list(status = lp_names[r$status + 1L], x = lp_text(r$x_num, r$x_den),
       objective = if (length(r$objective_num)) lp_text(r$objective_num, r$objective_den) else NA_character_,
       slack = lp_text(r$slack_num, r$slack_den), dual = lp_text(r$dual_num, r$dual_den),
       reduced_cost = lp_text(r$rc_num, r$rc_den))
}
