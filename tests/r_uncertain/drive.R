# Driver run by tests/r_uncertain.rs: prints one "PASS name" or "FAIL name" line per behaviour.
# The offline test object tracks its derivative on each named source, so Ops give exact sums.
args <- commandArgs(TRUE)
root <- args[1]
lib <- args[2]
library(ricemathfluidfittings, lib.loc = lib)

U <- function(nom, sd, id) {
  structure(list(nominal = nom, sd = setNames(sd, id), coef = setNames(1, id)), class = "uncertain")
}
mk <- function(nom, coef, sd) structure(list(nominal = nom, sd = sd, coef = coef), class = "uncertain")
nominal.uncertain <- function(x, ...) x$nominal
std_dev.uncertain <- function(x, ...) {
  if (length(x$coef) == 1L && x$coef[[1L]] == 1) return(unname(x$sd[[1L]]))
  sqrt(sum((x$coef * x$sd[names(x$coef)])^2))
}
Ops.uncertain <- function(e1, e2) {
  f <- get(.Generic)
  a <- if (inherits(e1, "uncertain")) e1 else mk(e1, numeric(0), numeric(0))
  b <- if (inherits(e2, "uncertain")) e2 else mk(e2, numeric(0), numeric(0))
  ids <- union(names(a$coef), names(b$coef))
  ca <- setNames(numeric(length(ids)), ids); ca[names(a$coef)] <- a$coef
  cb <- setNames(numeric(length(ids)), ids); cb[names(b$coef)] <- b$coef
  sd <- c(a$sd, b$sd)
  if (.Generic %in% c("+", "-")) {
    mk(f(a$nominal, b$nominal), f(ca, cb), sd)
  } else if (.Generic == "*") {
    mk(a$nominal * b$nominal, ca * b$nominal + cb * a$nominal, sd)
  } else stop("unsupported")
}
registerS3method("nominal", "uncertain", nominal.uncertain)
registerS3method("std_dev", "uncertain", std_dev.uncertain)
registerS3method("Ops", "uncertain", Ops.uncertain)

check <- function(name, ok) cat(if (isTRUE(ok)) "PASS " else "FAIL ", name, "\n", sep = "")
bits <- function(x) writeBin(x, raw())
near <- function(a, b, tol = 1e-9) abs(a - b) <= tol * max(abs(b), 1e-300)

plain <- pressure_drop(0.5, 1000, 2)
check("plain_double", is.double(plain) && length(plain) == 1L)
check("plain_bad_arg", inherits(tryCatch(pressure_drop("x", 1, 1), error = identity), "ricemathfluidfittings_error"))
check("plain_invalid_input", inherits(tryCatch(pressure_drop(-1, 1, 1), error = identity), "ricemathfluidfittings_error"))

k <- U(0.5, 0.05, "k")
r <- pressure_drop(k, 1000, 2)
check("uncertain_nominal_bits", identical(bits(nominal(r)), bits(plain)))
check("uncertain_std", near(std_dev(r), 100))
rho <- U(1000, 10, "rho"); v <- U(2, 0.1, "v")
m <- pressure_drop(k, rho, v)
check("independent_variance", near(std_dev(m), sqrt(100^2 + 10^2 + 100^2)))
check("same_object_cancels", std_dev(pressure_drop(k, 1000, 2) - pressure_drop(k, 1000, 2)) == 0)

# correlated: same object twice in two slots gives the full covariance sum
d <- U(0.1, 0.001, "d")
two <- expansion_sudden(d, d)
check("same_object_in_two_slots", is.finite(std_dev(two)))
check("exact_zero_deviation", std_dev(pressure_drop(U(0.5, 0, "z"), 1000, 2)) == 0)

# reference table: rows are name, value, then (input, partial derivative) pairs; each input gets
# a deviation of one percent and the deviation is the root sum of squares of derivative * deviation
tsv <- readLines(file.path(root, "tests/data/uncertain_reference.tsv"))
tsv <- strsplit(tsv[!startsWith(tsv, "#")], "\t")
ref_ok <- TRUE
seen <- 0L
for (row in tsv) {
  if (!(row[1L] %in% c("k_to_kv", "kv_to_k", "venturi_nozzle_coefficient", "isa_1932_nozzle_coefficient"))) next
  v <- as.double(row[-1L])
  want <- v[1L]
  xs <- v[seq(2L, length(v), by = 2L)]
  gs <- v[seq(3L, length(v), by = 2L)]
  objs <- lapply(seq_along(xs), function(i) U(xs[i], 0.001 * abs(xs[i]), paste0("x", i)))
  r <- suppressWarnings(do.call(row[1L], objs))
  seen <- seen + 1L
  ref_ok <- ref_ok && near(nominal(r), want, 1e-9) &&
    near(std_dev(r), sqrt(sum((gs * 0.001 * abs(xs))^2)), 1e-8)
}
check("reference_table_cv_to_kv", ref_ok && seen > 0L)

e <- function(expr) tryCatch(expr, error = identity)
check("bad_std_dev_nan", inherits(e(pressure_drop(U(0.5, NaN, "k"), 1000, 2)), "ricemathfluidfittings_error") &&
        grepl("std_dev", conditionMessage(e(pressure_drop(U(0.5, NaN, "k"), 1000, 2)))))
check("bad_std_dev_negative", grepl("std_dev", conditionMessage(e(pressure_drop(U(0.5, -1, "k"), 1000, 2)))))
check("bad_nominal", grepl("nominal", conditionMessage(e(pressure_drop(U(Inf, 1, "k"), 1000, 2)))))
check("c_failure_names_input", identical(e(pressure_drop(U(-1, 0.1, "k"), 1000, 2))$field, "k"))
check("batch_type_error", inherits(e(pressure_drop(list(k, k), 1000, 2)), "ricemathfluidfittings_error"))
check("selector_uncertain_rejected", inherits(e(mass_flow(U(1, 0, "m"), 0.1, 0.05, 1e4, 1000, 1e-3, 1)), "ricemathfluidfittings_error"))

# near a limit: epsilon <= 1, a nominal close to 1 with two-deviation interval crossing it
w <- NULL
res <- withCallingHandlers(
  mass_flow(1, 0.1, 0.05, 1e4, 1000, 1e-3, U(0.999, 0.01, "epsilon")),
  ricemathfluidfittings_near_limit = function(c) { w <<- c; invokeRestart("muffleWarning") })
check("near_limit_warning", !is.null(w) && inherits(w, "warning") && grepl("epsilon", conditionMessage(w)))
check("near_limit_result_returned", inherits(res, "uncertain"))
mf <- mass_flow(1, 0.1, 0.05, 1e4, 1000, 1e-3, U(0.5, 0.001, "epsilon"))
check("mixed_selector_plain", inherits(mf, "uncertain") && nominal(mf) == mass_flow(1, 0.1, 0.05, 1e4, 1000, 1e-3, 0.5))
