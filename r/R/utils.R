# Helpers shared by the functions. Not exported.

.ffit_error <- function(message, fn, status = NA_integer_, kind = "bad_argument",
                        field = "", reason = "") {
  structure(
    class = c("ricemathfluidfittings_error", "error", "condition"),
    list(message = message, call = NULL, fn = fn, status = status, kind = kind,
         field = field, reason = reason)
  )
}

# Check that one input is a single number; return it as a double.
.ffit_arg <- function(x, name, fn, integer = FALSE) {
  if (!is.numeric(x) || length(x) != 1L) {
    stop(.ffit_error(sprintf("%s: argument '%s' must be one number", fn, name), fn,
                     field = name, reason = "not one number"))
  }
  x <- as.double(x)
  if (integer && is.finite(x) && x != trunc(x)) {
    stop(.ffit_error(sprintf("%s: argument '%s' must be a whole number", fn, name), fn,
                     field = name, reason = "not a whole number"))
  }
  x
}

# Turn the list from the C code into the value or an R error.
.ffit_finish <- function(fn, res) {
  status <- res[[1L]]
  if (status == 0L) {
    return(res[[2L]])
  }
  kind <- ffit_kind_name(status %% 256L)
  text <- sprintf("%s: %s", fn, kind)
  if (nzchar(res[[3L]])) {
    text <- sprintf("%s (argument '%s')", text, res[[3L]])
  }
  if (nzchar(res[[4L]])) {
    text <- sprintf("%s: %s", text, res[[4L]])
  }
  stop(.ffit_error(text, fn, status = status, kind = kind,
                   field = res[[3L]], reason = res[[4L]]))
}

ffit_kind_name <- function(code) {
  .Call(C_ffit_kind_name, as.double(code))
}

ffit_version <- function() {
  .Call(C_ffit_core_version)
}

# ---- Uncertain scalar arguments (S3 class "uncertain") ----
# The plain call is tried first; these helpers run only when an argument is not a plain number.
# Accessors are the generics nominal(), std_dev() and correlation(); the object supplies the
# methods and the operators. Nothing is imported.

nominal <- function(x, ...) UseMethod("nominal")
std_dev <- function(x, ...) UseMethod("std_dev")
correlation <- function(x, y, ...) UseMethod("correlation")
correlation.default <- function(x, y, ...) 0

.ffit_selectors <- c("meter", "taps")

.ffit_is_uncertain <- function(x) inherits(x, "uncertain")

.ffit_warning <- function(message, fn, field) {
  structure(
    class = c("ricemathfluidfittings_near_limit", "warning", "condition"),
    list(message = message, call = NULL, fn = fn, field = field)
  )
}

.ffit_type_error <- function(fn, name, reason) {
  .ffit_error(sprintf("%s: argument '%s' %s", fn, name, reason), fn, kind = "bad_argument",
              field = name, reason = reason)
}

.ffit_u <- function(fn, params, args) {
  flags <- vapply(args, .ffit_is_uncertain, logical(1L))
  for (i in seq_along(args)) {
    a <- args[[i]]
    if (!flags[i] && (is.list(a) || length(a) != 1L || !is.numeric(a))) {
      if (is.list(a)) {
        stop(.ffit_type_error(fn, params[i], "must be one number; uncertain elements in batch arrays are not accepted"))
      }
      .ffit_arg(a, params[i], fn)
    }
  }
  if (!any(flags)) {
    return(do.call(get(fn, mode = "function", envir = topenv()), args))
  }
  is_sel <- params %in% .ffit_selectors
  if (any(flags & is_sel)) {
    stop(.ffit_type_error(fn, params[which(flags & is_sel)[1L]], "must be a plain number, not an uncertain object"))
  }
  real <- which(!is_sel)
  n <- length(real)
  noms <- numeric(length(args))
  sds <- numeric(length(args))
  for (i in seq_along(args)) {
    if (flags[i]) {
      noms[i] <- as.double(nominal(args[[i]]))
      sds[i] <- as.double(std_dev(args[[i]]))
      if (length(noms[i]) != 1L || length(sds[i]) != 1L) {
        stop(.ffit_type_error(fn, params[i], "must be one number; uncertain elements in batch arrays are not accepted"))
      }
    } else {
      noms[i] <- .ffit_arg(args[[i]], params[i], fn, integer = is_sel[i])
    }
  }
  for (i in real) {
    if (is.na(sds[i]) || sds[i] < 0 || is.infinite(sds[i])) {
      stop(.ffit_error(sprintf("%s: argument '%s': std_dev is negative, infinite or NaN", fn, params[i]),
                       fn, kind = "invalid_input", field = params[i],
                       reason = "std_dev is negative, infinite or NaN"))
    }
    if (!is.finite(noms[i])) {
      stop(.ffit_error(sprintf("%s: argument '%s': nominal is not finite", fn, params[i]),
                       fn, kind = "invalid_input", field = params[i],
                       reason = "nominal is not finite"))
    }
  }
  corr <- numeric(0)
  if (n > 1L) {
    m <- diag(n)
    for (a in seq_len(n)) {
      for (b in seq_len(n)) {
        if (a != b) {
          x <- args[[real[a]]]
          y <- args[[real[b]]]
          m[a, b] <- if (flags[real[a]] && flags[real[b]] && identical(x, y)) {
            1
          } else if (flags[real[a]] && flags[real[b]]) {
            as.double(correlation(x, y))
          } else {
            0
          }
        }
      }
    }
    if (any(m[row(m) != col(m)] != 0)) {
      corr <- as.double(t(m))
    }
  }
  sel <- if (any(is_sel)) noms[which(is_sel)[1L]] else 0
  res <- .Call(C_ffit_propagate, fn, noms[real], sds[real], corr, sel)
  if (res[[1L]] != 0L) {
    .ffit_finish(fn, list(res[[1L]], NA_real_, res[[6L]], res[[7L]]))
  }
  kind <- bitwAnd(res[[4L]], 255L)
  position <- bitwShiftR(res[[4L]], 8L) - 1L
  if (kind == 2L) {
    stop(.ffit_error(sprintf("%s: output unavailable: a seam is too close to the nominal point", fn),
                     fn, kind = "no_value", field = fn,
                     reason = "output unavailable: a seam is too close to the nominal point"))
  }
  if (kind == 1L) {
    who <- if (position >= 0L && position < n) params[real[position + 1L]] else "an input"
    warning(.ffit_warning(sprintf("%s: input %s is near a limit", fn, who), fn, who))
  }
  result <- do.call(get(fn, mode = "function", envir = topenv()), as.list(noms))
  grad <- res[[5L]]
  for (slot in seq_len(n)) {
    i <- real[slot]
    if (flags[i]) {
      result <- result + grad[slot] * (args[[i]] - noms[i])
    }
  }
  result
}
