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
