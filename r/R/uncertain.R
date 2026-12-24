# Measured (S3 "uncertain") inputs. Copyright (c) 2026 Kevin J. Rice.
# Used only when an argument has the class "uncertain"; a plain call never reaches this file.

NOTE_NEAR_LIMIT <- 1L
NOTE_UNAVAILABLE <- 2L
STD_DEV_STATUS <- 16L
NO_VALUE_KIND <- 4L

is_measured <- function(x) is.object(x) && inherits(x, "uncertain")

measured <- function(...) {
  for (x in list(...)) if (is.object(x) && inherits(x, "uncertain")) return(TRUE)
  FALSE
}

# An error of the binding for a value of the wrong type.
type_error <- function(field, reason) {
  text <- paste0("ricemath: type (", field, "): ", reason)
  stop(structure(class = c("ricemath_type_error", "ricemath_error", "error", "condition"),
                 list(message = text, call = NULL, code = 1L, kind = 1L, kind_name = "type",
                      field = field, reason = reason)))
}

batch_check <- function(x, name) {
  if (is_measured(x) || (is.list(x) && any(vapply(x, is_measured, TRUE))))
    type_error(name, "batch arrays take plain numbers, not measured numbers")
}

# The accessors nominal(x), std_dev(x) and covariance(x, y) come from the caller's class;
# a list with the fields nominal and std_dev also works.
accessor <- function(x, what) {
  f <- get0(what, envir = globalenv(), mode = "function")
  if (!is.null(f)) return(f(x))
  if (is.list(x) && !is.null(x[[what]])) return(x[[what]])
  type_error(what, "the uncertain object has no accessor for it")
}

# The row-major correlation matrix, or numeric(0) when every input is independent.
correlation <- function(xs, sds) {
  n <- length(xs)
  m <- diag(1, n)
  found <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (j <= i || !is_measured(xs[[i]]) || !is_measured(xs[[j]]) || sds[i] * sds[j] == 0) next
    v <- if (identical(xs[[i]], xs[[j]])) 1
         else if (!is.null(get0("covariance", envir = globalenv(), mode = "function")))
           as.double(accessor_cov(xs[[i]], xs[[j]])) / (sds[i] * sds[j])
         else 0
    m[i, j] <- m[j, i] <- v
    found <- found || v != 0
  }
  if (found) as.double(t(m)) else numeric(0)
}

accessor_cov <- function(x, y) get("covariance", envir = globalenv(), mode = "function")(x, y)

# Named outputs; an unavailable field is NA and its reason is in `unavailable`.
uncertain_record <- function(fields, unavailable) {
  if (length(fields) + length(unavailable) <= 1L || length(fields) == 0L) {
    reason <- if (length(unavailable)) unavailable[[1L]] else ""
    refuse(4L, if (length(unavailable)) names(unavailable)[1L] else "", reason)
  }
  out <- c(fields, lapply(unavailable, function(r) NA))
  out$unavailable <- unavailable
  structure(out, class = "uncertain_record")
}

print.uncertain_record <- function(x, ...) {
  cat("uncertain_record\n")
  for (n in setdiff(names(x), "unavailable")) {
    cat(" ", n, ": ", if (n %in% names(x$unavailable)) paste0("NA (", x$unavailable[[n]], ")")
        else format(x[[n]]), "\n", sep = "")
  }
  invisible(x)
}

uncertain <- function(name, args, exact, single = FALSE) {
  if (name == "schedule") type_error("schedule", "schedule does not take measured numbers")
  for (a in exact) if (is_measured(args[[a]]))
    type_error(a, "an exact selector cannot be a measured number")
  selectors <- lapply(exact, function(a) if (a == "when") timing(args[[a]]) else whole(args[[a]], a))
  real <- setdiff(names(args), exact)
  xs <- args[real]
  nominal <- vapply(real, function(a) as.double(if (is_measured(xs[[a]])) accessor(xs[[a]], "nominal")
                                                else num(xs[[a]], a)), 0)
  sds <- vapply(real, function(a) if (is_measured(xs[[a]])) as.double(accessor(xs[[a]], "std_dev")) else 0, 0)
  corr <- correlation(unname(xs), unname(sds))
  symbol <- get(paste0("C_w_", name, "_propagate", if (isTRUE(single)) "_f32" else ""))
  r <- do.call(.Call, c(list(symbol, unname(nominal), unname(sds), corr), selectors))
  if (inherits(r, "ricemath_failure")) uncertain_failure(unclass(r), name, real)
  note <- bitwAnd(r$note, 255L)
  position <- bitwShiftR(r$note, 8L)
  if (note == NOTE_UNAVAILABLE)
    uncertain_record(list(), stats_list(name, "the output has no finite standard deviation here"))
  if (note == NOTE_NEAR_LIMIT) near_limit(name, real, position)
  result <- r$value
  for (i in seq_along(real)) {
    x <- xs[[i]]
    if (is_measured(x)) result <- result + r$grad[i] * (x - nominal[[i]])
  }
  result
}

stats_list <- function(name, reason) {
  out <- list(reason)
  names(out) <- name
  out
}

uncertain_failure <- function(info, name, real) {
  if (info$kind == NO_VALUE_KIND) {
    info$field <- name
  } else if (bitwAnd(info$code, 255L) == STD_DEV_STATUS) {
    position <- bitwShiftR(info$code, 8L)
    info$field <- paste("std_dev of", if (position >= 1L && position <= length(real)) real[position] else "input")
  }
  fail(info)
}

near_limit <- function(name, real, position) {
  input <- if (position >= 1L && position <= length(real)) real[position] else ""
  where <- if (nzchar(input)) paste("input", input) else "a seam of the model"
  warning(structure(class = c("near_limit", "ricemath_warning", "warning", "condition"),
                    list(message = paste0(name, ": ", where, " is near a limit"),
                         call = NULL, input = input)))
}
