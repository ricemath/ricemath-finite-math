# Runs the R examples of r/README.md in order, in one new environment.
# The installation commands (bash blocks) and the text blocks are not run;
# the first example's output is compared with the output block of the page.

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

test_that("the README page is there", {
  expect_true(file.exists(readme_path))
})

test_that("every R example of the page runs in order in a new environment", {
  skip_if_not(file.exists(readme_path), "r/README.md is missing")
  lines <- readLines(readme_path, warn = FALSE)
  blocks <- read_r_blocks(lines)
  expect_gt(length(blocks), 0)

  env <- new.env(parent = globalenv())
  outs <- vector("list", length(blocks))
  for (i in seq_along(blocks)) {
    res <- tryCatch(
      capture.output(eval(parse(text = blocks[i]), envir = env)),
      error = function(e) e
    )
    if (inherits(res, "error")) {
      fail(paste0("example ", i, " stopped: ", conditionMessage(res)))
    }
    outs[[i]] <- res
  }

  expect_identical(outs[[1]], read_expected_output(lines))
})
