# Runs the R examples of r/README.md in order, in one new environment.
# Left out: the installation commands (sh block) and the blocks that need an
# object from another package ("your uncertainty package"), which only show a call.

readme_r_examples <- function(path) {
  lines <- readLines(path, warn = FALSE)
  starts <- which(lines == "```r")
  blocks <- character(0)
  for (s in starts) {
    end <- which(lines == "```")
    end <- end[end > s][1]
    if (is.na(end)) stop("unclosed r block in README at line ", s)
    block <- paste(lines[(s + 1):(end - 1)], collapse = "\n")
    if (!grepl("your uncertainty package", block, fixed = TRUE)) {
      blocks <- c(blocks, block)
    }
  }
  blocks
}

test_that("the README R examples run in order in one new environment", {
  readme <- normalizePath(file.path("..", "..", "README.md"), mustWork = FALSE)
  # A missing page stops here, so the test fails.
  if (!file.exists(readme)) stop("r/README.md is missing: ", readme)
  examples <- readme_r_examples(readme)
  expect_true(length(examples) >= 1)
  env <- new.env(parent = globalenv())
  # An example that stops raises an error here, so the test fails.
  for (block in examples) {
    for (e in parse(text = block, keep.source = FALSE)) {
      eval(e, envir = env)
    }
  }
  expect_true(exists("k", envir = env, inherits = FALSE))
})
