# Input checks and errors. Copyright (c) 2026 Kevin J. Rice.

# Raise the error condition of a call that did not succeed.
fail <- function(info) {
  text <- paste0("ricemath: ", info$kind_name,
                 if (nzchar(info$field)) paste0(" (", info$field, ")"),
                 if (nzchar(info$reason)) paste0(": ", info$reason))
  stop(structure(class = c("ricemath_error", "error", "condition"),
                 c(list(message = text, call = NULL), info)))
}

# An error that the package finds before it calls the C library.
refuse <- function(kind, field, reason) {
  fail(list(code = kind, kind = kind, kind_name = .Call(C_w_error_kind_name, kind),
            field = field, reason = reason))
}

run <- function(single, f64, f32, ...) {
  r <- .Call(if (isTRUE(single)) f32 else f64, ...)
  if (inherits(r, "ricemath_failure")) fail(unclass(r))
  r
}

num <- function(x, name) {
  if (!(is.numeric(x) || identical(x, NA)) || length(x) != 1L) {
    if (is_measured(x)) type_error(name, "a measured number is not accepted here")
    refuse(1L, name, "one number is needed")
  }
  as.double(x)
}

whole <- function(x, name) {
  x <- num(x, name)
  if (!is.finite(x) || x < 0 || x > 4294967295 || x != floor(x))
    refuse(1L, name, "a whole number from 0 to 4294967295 is needed")
  x
}

timing <- function(when) {
  if (identical(when, "end")) return(0L)
  if (identical(when, "begin")) return(1L)
  if (is.numeric(when) && length(when) == 1L && when %in% c(0, 1)) return(as.integer(when))
  refuse(1L, "when", "use \"end\" or \"begin\"")
}

vec <- function(x, name) {
  batch_check(x, name)
  if (!is.numeric(x)) refuse(1L, name, "a numeric vector is needed")
  as.double(x)
}

need_matrix <- function(x, name) {
  batch_check(x, name)
  if (!is.matrix(x) || !is.numeric(x)) refuse(1L, name, "a numeric matrix is needed")
}

nr <- function(x, name) {
  need_matrix(x, name)
  nrow(x)
}

ncol_of <- function(x, name) {
  need_matrix(x, name)
  ncol(x)
}

shape <- function(x, rows, cols, name) {
  need_matrix(x, name)
  if (nrow(x) != rows || ncol(x) != cols)
    refuse(2L, name, paste("a matrix of", rows, "by", cols, "is needed"))
}

square <- function(x, name) {
  need_matrix(x, name)
  shape(x, nrow(x), nrow(x), name)
  nrow(x)
}

size <- function(x, n, name) {
  if (length(x) != n) refuse(2L, name, paste(n, "numbers are needed"))
}

# The C library uses row order; R stores a matrix by columns.
rows_of <- function(x, name) {
  need_matrix(x, name)
  as.double(t(x))
}

by_row <- function(x, rows, cols) matrix(x, rows, cols, byrow = TRUE)

error_kind <- function(code) .Call(C_w_error_kind, as.integer(code))
error_kind_name <- function(code) .Call(C_w_error_kind_name, as.integer(code))
status_name <- function(status) .Call(C_w_status_name, as.integer(status))
library_version <- function() .Call(C_w_library_version)

# Dates cross the C call as day numbers. A Date is a day number already; a date with a time of
# day (POSIXct) is cut to its day in UTC.
days <- function(x, name) {
  batch_check(x, name)
  if (inherits(x, "POSIXct")) x <- as.Date(x, tz = "UTC")
  if (inherits(x, "Date")) x <- floor(unclass(x))
  if (!is.numeric(x)) refuse(1L, name, "dates or whole day numbers are needed")
  as.double(x)
}

# The arrays of one dated call have the length of the first one.
same_length <- function(first, ...) {
  others <- list(...)
  for (name in names(others)) {
    if (length(others[[name]]) != length(first))
      refuse(2L, name, "must have as many values as amounts")
  }
}
