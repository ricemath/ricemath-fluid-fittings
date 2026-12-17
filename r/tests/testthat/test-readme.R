# The example of r/README.md gives the output that the page shows.

test_that("the README example gives its output", {
  k <- expansion_sudden(d1 = 0.1, d2 = 0.2)
  expect_equal(k, 0.5625)
  expect_equal(pressure_drop(k, rho = 1000, v = 2), 1125)
})

test_that("the README error example is a package error", {
  expect_error(expansion_sudden(d1 = 0.2, d2 = 0.1), class = "ricemathfluidfittings_error")
})
