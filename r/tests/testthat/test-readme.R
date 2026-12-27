# Runs the R examples of r/README.md in order, in one new R session (Rscript --vanilla).
# The installation commands (bash blocks) and the text blocks are not run;
# the output of the first example is compared with the output block of the page.

readme_path <- testthat::test_path("..", "..", "README.md")

# The code of every ```r block, in page order.
read_r_blocks <- function(lines) {
  blocks <- character(0)
  i <- 1
  while (i <= length(lines)) {
    if (lines[i] == "```r") {
      j <- i + 1
      while (j <= length(lines) && lines[j] != "```") j <- j + 1
      if (j > length(lines)) stop("an ```r block is not closed")
      blocks <- c(blocks, paste(lines[seq_len(max(0, j - i - 1)) + i], collapse = "\n"))
      i <- j
    }
    i <- i + 1
  }
  blocks
}

# The lines of the ```text block that follows the example output marker.
read_expected_output <- function(lines) {
  m <- which(lines == "<!-- example output -->")
  if (length(m) != 1) stop("the page needs one example output marker")
  start <- which(lines == "```text")
  start <- start[start > m][1]
  if (is.na(start)) stop("no output block after the example output marker")
  end <- which(lines == "```")
  end <- end[end > start][1]
  lines[seq_len(max(0, end - start - 1)) + start]
}

# Writes the blocks to one script, marks each block on stdout, and runs it in a new session.
# Messages (stderr) are left out, so the package start-up messages do not count as output.
run_in_new_session <- function(blocks) {
  script <- tempfile(fileext = ".R")
  on.exit(unlink(script), add = TRUE)
  body <- unlist(lapply(seq_along(blocks), function(i) {
    c(sprintf('cat("RICEMATH-EXAMPLE %d\\n")', i), blocks[i])
  }))
  writeLines(body, script)
  out <- system2(file.path(R.home("bin"), "Rscript"), c("--vanilla", script),
                 stdout = TRUE, stderr = FALSE)
  status <- attr(out, "status")
  list(status = if (is.null(status)) 0L else status, out = out)
}

test_that("the README page is there", {
  expect_true(file.exists(readme_path))
})

test_that("every R example of the page runs in order in a new R session", {
  skip_if_not(file.exists(readme_path), "r/README.md is missing")
  lines <- readLines(readme_path, warn = FALSE)
  blocks <- read_r_blocks(lines)
  expect_gt(length(blocks), 0)

  res <- run_in_new_session(blocks)
  markers <- grep("^RICEMATH-EXAMPLE [0-9]+$", res$out)
  last <- if (length(markers)) as.integer(sub("RICEMATH-EXAMPLE ", "", res$out[max(markers)])) else 0L
  if (res$status != 0L) {
    fail(paste0("example ", last, " stopped (status ", res$status, ")"))
  }
  expect_equal(length(markers), length(blocks))

  # Output of example 1: the lines between its marker and the next marker.
  end <- if (length(markers) > 1) markers[2] - 1 else length(res$out)
  first <- res$out[(markers[1] + 1):end]
  expect_identical(first, read_expected_output(lines))
})
