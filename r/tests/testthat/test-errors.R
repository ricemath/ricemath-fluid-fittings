test_that("a value the C library accepts returns a number", {
  expect_equal(k_to_cv(cv_to_k(10, 0.05), 0.05), 10)
  expect_type(ffit_version(), "character")
})

test_that("input the C library rejects gives an R error and the session goes on", {
  e <- tryCatch(cv_to_k(-1, 0.05), ricemathfluidfittings_error = function(e) e)
  expect_s3_class(e, "ricemathfluidfittings_error")
  expect_gt(e$status, 0L)
  expect_equal(e$field, "cv")
  expect_match(conditionMessage(e), "cv_to_k")
  expect_error(cv_to_k(NaN, 0.05), class = "ricemathfluidfittings_error")
  expect_error(cv_to_k(Inf, 0.05), class = "ricemathfluidfittings_error")
  expect_equal(cv_to_k(10, 0.05), cv_to_k(10, 0.05))
})

test_that("input that is not one number gives an R error", {
  expect_error(cv_to_k("a", 0.05), class = "ricemathfluidfittings_error")
  expect_error(cv_to_k(c(1, 2), 0.05), class = "ricemathfluidfittings_error")
  expect_error(cv_to_k(numeric(), 0.05), class = "ricemathfluidfittings_error")
  expect_error(cv_to_k(NULL, 0.05), class = "ricemathfluidfittings_error")
})

test_that("a code that is not whole or not known is rejected", {
  expect_error(orifice_coefficient(0.1, 0.05, 1e5, 0.5), class = "ricemathfluidfittings_error")
  expect_error(orifice_coefficient(0.1, 0.05, 1e5, 9), class = "ricemathfluidfittings_error")
  expect_error(mass_flow(1e12, 0.1, 0.05, 1e4, 1000, 1e-3, 1), class = "ricemathfluidfittings_error")
})
