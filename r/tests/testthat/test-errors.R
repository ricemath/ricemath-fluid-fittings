test_that("a value the C library accepts returns a number", {
  expect_equal(cv_to_kv(10), 8.5593, tolerance = 1e-3)
  expect_type(ffit_version(), "character")
})

test_that("input the C library rejects gives an R error and the session goes on", {
  e <- tryCatch(cv_to_kv(-1), ricemathfluidfittings_error = function(e) e)
  expect_s3_class(e, "ricemathfluidfittings_error")
  expect_gt(e$status, 0L)
  expect_equal(e$field, "cv")
  expect_match(conditionMessage(e), "cv_to_kv")
  expect_error(cv_to_kv(NaN), class = "ricemathfluidfittings_error")
  expect_error(cv_to_kv(Inf), class = "ricemathfluidfittings_error")
  expect_equal(cv_to_kv(10), cv_to_kv(10))
})

test_that("input that is not one number gives an R error", {
  expect_error(cv_to_kv("a"), class = "ricemathfluidfittings_error")
  expect_error(cv_to_kv(c(1, 2)), class = "ricemathfluidfittings_error")
  expect_error(cv_to_kv(numeric()), class = "ricemathfluidfittings_error")
  expect_error(cv_to_kv(NULL), class = "ricemathfluidfittings_error")
})

test_that("a code that is not whole or not known is rejected", {
  expect_error(orifice_coefficient(0.1, 0.05, 1e5, 0.5), class = "ricemathfluidfittings_error")
  expect_error(orifice_coefficient(0.1, 0.05, 1e5, 9), class = "ricemathfluidfittings_error")
  expect_error(mass_flow(1e12, 0.1, 0.05, 1e4, 1000, 1e-3, 1), class = "ricemathfluidfittings_error")
})
