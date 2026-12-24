# Functions of the package. Each calls the C library and stops with a condition of
# class "ricemathfluidfittings_error" when the C library rejects the input.

cv_to_kv <- function(cv) {
  if (!(is.numeric(cv))) {
    return(.ffit_u("cv_to_kv", c("cv"), list(cv)))
  }
  .ffit_finish("cv_to_kv", .Call(C_ffit_cv_to_kv, .ffit_arg(cv, "cv", "cv_to_kv")))
}

kv_to_cv <- function(kv) {
  if (!(is.numeric(kv))) {
    return(.ffit_u("kv_to_cv", c("kv"), list(kv)))
  }
  .ffit_finish("kv_to_cv", .Call(C_ffit_kv_to_cv, .ffit_arg(kv, "kv", "kv_to_cv")))
}

k_to_kv <- function(k, d) {
  if (!(is.numeric(k) && is.numeric(d))) {
    return(.ffit_u("k_to_kv", c("k", "d"), list(k, d)))
  }
  .ffit_finish("k_to_kv", .Call(C_ffit_k_to_kv, .ffit_arg(k, "k", "k_to_kv"), .ffit_arg(d, "d", "k_to_kv")))
}

kv_to_k <- function(kv, d) {
  if (!(is.numeric(kv) && is.numeric(d))) {
    return(.ffit_u("kv_to_k", c("kv", "d"), list(kv, d)))
  }
  .ffit_finish("kv_to_k", .Call(C_ffit_kv_to_k, .ffit_arg(kv, "kv", "kv_to_k"), .ffit_arg(d, "d", "kv_to_k")))
}

k_to_cv <- function(k, d) {
  if (!(is.numeric(k) && is.numeric(d))) {
    return(.ffit_u("k_to_cv", c("k", "d"), list(k, d)))
  }
  .ffit_finish("k_to_cv", .Call(C_ffit_k_to_cv, .ffit_arg(k, "k", "k_to_cv"), .ffit_arg(d, "d", "k_to_cv")))
}

cv_to_k <- function(cv, d) {
  if (!(is.numeric(cv) && is.numeric(d))) {
    return(.ffit_u("cv_to_k", c("cv", "d"), list(cv, d)))
  }
  .ffit_finish("cv_to_k", .Call(C_ffit_cv_to_k, .ffit_arg(cv, "cv", "cv_to_k"), .ffit_arg(d, "d", "cv_to_k")))
}

change_k_basis <- function(k1, d1, d2) {
  if (!(is.numeric(k1) && is.numeric(d1) && is.numeric(d2))) {
    return(.ffit_u("change_k_basis", c("k1", "d1", "d2"), list(k1, d1, d2)))
  }
  .ffit_finish("change_k_basis", .Call(C_ffit_change_k_basis, .ffit_arg(k1, "k1", "change_k_basis"), .ffit_arg(d1, "d1", "change_k_basis"), .ffit_arg(d2, "d2", "change_k_basis")))
}

pressure_drop <- function(k, rho, v) {
  if (!(is.numeric(k) && is.numeric(rho) && is.numeric(v))) {
    return(.ffit_u("pressure_drop", c("k", "rho", "v"), list(k, rho, v)))
  }
  .ffit_finish("pressure_drop", .Call(C_ffit_pressure_drop, .ffit_arg(k, "k", "pressure_drop"), .ffit_arg(rho, "rho", "pressure_drop"), .ffit_arg(v, "v", "pressure_drop")))
}

k_from_pressure_drop <- function(dp, rho, v) {
  if (!(is.numeric(dp) && is.numeric(rho) && is.numeric(v))) {
    return(.ffit_u("k_from_pressure_drop", c("dp", "rho", "v"), list(dp, rho, v)))
  }
  .ffit_finish("k_from_pressure_drop", .Call(C_ffit_k_from_pressure_drop, .ffit_arg(dp, "dp", "k_from_pressure_drop"), .ffit_arg(rho, "rho", "k_from_pressure_drop"), .ffit_arg(v, "v", "k_from_pressure_drop")))
}

expansion_sudden <- function(d1, d2) {
  if (!(is.numeric(d1) && is.numeric(d2))) {
    return(.ffit_u("expansion_sudden", c("d1", "d2"), list(d1, d2)))
  }
  .ffit_finish("expansion_sudden", .Call(C_ffit_expansion_sudden, .ffit_arg(d1, "d1", "expansion_sudden"), .ffit_arg(d2, "d2", "expansion_sudden")))
}

entrance_sharp <- function() {
  .ffit_finish("entrance_sharp", .Call(C_ffit_entrance_sharp))
}

exit_normal <- function() {
  .ffit_finish("exit_normal", .Call(C_ffit_exit_normal))
}

entrance_rounded <- function(d, rc) {
  if (!(is.numeric(d) && is.numeric(rc))) {
    return(.ffit_u("entrance_rounded", c("d", "rc"), list(d, rc)))
  }
  .ffit_finish("entrance_rounded", .Call(C_ffit_entrance_rounded, .ffit_arg(d, "d", "entrance_rounded"), .ffit_arg(rc, "rc", "entrance_rounded")))
}

entrance_angled <- function(angle) {
  if (!(is.numeric(angle))) {
    return(.ffit_u("entrance_angled", c("angle"), list(angle)))
  }
  .ffit_finish("entrance_angled", .Call(C_ffit_entrance_angled, .ffit_arg(angle, "angle", "entrance_angled")))
}

entrance_beveled <- function(d, l, angle) {
  if (!(is.numeric(d) && is.numeric(l) && is.numeric(angle))) {
    return(.ffit_u("entrance_beveled", c("d", "l", "angle"), list(d, l, angle)))
  }
  .ffit_finish("entrance_beveled", .Call(C_ffit_entrance_beveled, .ffit_arg(d, "d", "entrance_beveled"), .ffit_arg(l, "l", "entrance_beveled"), .ffit_arg(angle, "angle", "entrance_beveled")))
}

entrance_distance <- function(d, t) {
  if (!(is.numeric(d) && is.numeric(t))) {
    return(.ffit_u("entrance_distance", c("d", "t"), list(d, t)))
  }
  .ffit_finish("entrance_distance", .Call(C_ffit_entrance_distance, .ffit_arg(d, "d", "entrance_distance"), .ffit_arg(t, "t", "entrance_distance")))
}

contraction_sudden <- function(d1, d2) {
  if (!(is.numeric(d1) && is.numeric(d2))) {
    return(.ffit_u("contraction_sudden", c("d1", "d2"), list(d1, d2)))
  }
  .ffit_finish("contraction_sudden", .Call(C_ffit_contraction_sudden, .ffit_arg(d1, "d1", "contraction_sudden"), .ffit_arg(d2, "d2", "contraction_sudden")))
}

contraction_rounded <- function(d1, d2, rc) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(rc))) {
    return(.ffit_u("contraction_rounded", c("d1", "d2", "rc"), list(d1, d2, rc)))
  }
  .ffit_finish("contraction_rounded", .Call(C_ffit_contraction_rounded, .ffit_arg(d1, "d1", "contraction_rounded"), .ffit_arg(d2, "d2", "contraction_rounded"), .ffit_arg(rc, "rc", "contraction_rounded")))
}

contraction_conical <- function(d1, d2, angle, fd) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(angle) && is.numeric(fd))) {
    return(.ffit_u("contraction_conical", c("d1", "d2", "angle", "fd"), list(d1, d2, angle, fd)))
  }
  .ffit_finish("contraction_conical", .Call(C_ffit_contraction_conical, .ffit_arg(d1, "d1", "contraction_conical"), .ffit_arg(d2, "d2", "contraction_conical"), .ffit_arg(angle, "angle", "contraction_conical"), .ffit_arg(fd, "fd", "contraction_conical")))
}

diffuser_conical <- function(d1, d2, angle, fd) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(angle) && is.numeric(fd))) {
    return(.ffit_u("diffuser_conical", c("d1", "d2", "angle", "fd"), list(d1, d2, angle, fd)))
  }
  .ffit_finish("diffuser_conical", .Call(C_ffit_diffuser_conical, .ffit_arg(d1, "d1", "diffuser_conical"), .ffit_arg(d2, "d2", "diffuser_conical"), .ffit_arg(angle, "angle", "diffuser_conical"), .ffit_arg(fd, "fd", "diffuser_conical")))
}

bend_rounded <- function(d, rc, angle, fd) {
  if (!(is.numeric(d) && is.numeric(rc) && is.numeric(angle) && is.numeric(fd))) {
    return(.ffit_u("bend_rounded", c("d", "rc", "angle", "fd"), list(d, rc, angle, fd)))
  }
  .ffit_finish("bend_rounded", .Call(C_ffit_bend_rounded, .ffit_arg(d, "d", "bend_rounded"), .ffit_arg(rc, "rc", "bend_rounded"), .ffit_arg(angle, "angle", "bend_rounded"), .ffit_arg(fd, "fd", "bend_rounded")))
}

bend_miter <- function(angle) {
  if (!(is.numeric(angle))) {
    return(.ffit_u("bend_miter", c("angle"), list(angle)))
  }
  .ffit_finish("bend_miter", .Call(C_ffit_bend_miter, .ffit_arg(angle, "angle", "bend_miter")))
}

orifice_expansibility <- function(d, d_o, p1, p2, kappa) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(p1) && is.numeric(p2) && is.numeric(kappa))) {
    return(.ffit_u("orifice_expansibility", c("d", "d_o", "p1", "p2", "kappa"), list(d, d_o, p1, p2, kappa)))
  }
  .ffit_finish("orifice_expansibility", .Call(C_ffit_orifice_expansibility, .ffit_arg(d, "d", "orifice_expansibility"), .ffit_arg(d_o, "d_o", "orifice_expansibility"), .ffit_arg(p1, "p1", "orifice_expansibility"), .ffit_arg(p2, "p2", "orifice_expansibility"), .ffit_arg(kappa, "kappa", "orifice_expansibility")))
}

orifice_pressure_loss <- function(d, d_o, c, dp) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(c) && is.numeric(dp))) {
    return(.ffit_u("orifice_pressure_loss", c("d", "d_o", "c", "dp"), list(d, d_o, c, dp)))
  }
  .ffit_finish("orifice_pressure_loss", .Call(C_ffit_orifice_pressure_loss, .ffit_arg(d, "d", "orifice_pressure_loss"), .ffit_arg(d_o, "d_o", "orifice_pressure_loss"), .ffit_arg(c, "c", "orifice_pressure_loss"), .ffit_arg(dp, "dp", "orifice_pressure_loss")))
}

orifice_loss_coefficient <- function(d, d_o, c) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(c))) {
    return(.ffit_u("orifice_loss_coefficient", c("d", "d_o", "c"), list(d, d_o, c)))
  }
  .ffit_finish("orifice_loss_coefficient", .Call(C_ffit_orifice_loss_coefficient, .ffit_arg(d, "d", "orifice_loss_coefficient"), .ffit_arg(d_o, "d_o", "orifice_loss_coefficient"), .ffit_arg(c, "c", "orifice_loss_coefficient")))
}

isa_1932_nozzle_coefficient <- function(d, d_o, re_d) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(re_d))) {
    return(.ffit_u("isa_1932_nozzle_coefficient", c("d", "d_o", "re_d"), list(d, d_o, re_d)))
  }
  .ffit_finish("isa_1932_nozzle_coefficient", .Call(C_ffit_isa_1932_nozzle_coefficient, .ffit_arg(d, "d", "isa_1932_nozzle_coefficient"), .ffit_arg(d_o, "d_o", "isa_1932_nozzle_coefficient"), .ffit_arg(re_d, "re_d", "isa_1932_nozzle_coefficient")))
}

long_radius_nozzle_coefficient <- function(d, d_o, re_d) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(re_d))) {
    return(.ffit_u("long_radius_nozzle_coefficient", c("d", "d_o", "re_d"), list(d, d_o, re_d)))
  }
  .ffit_finish("long_radius_nozzle_coefficient", .Call(C_ffit_long_radius_nozzle_coefficient, .ffit_arg(d, "d", "long_radius_nozzle_coefficient"), .ffit_arg(d_o, "d_o", "long_radius_nozzle_coefficient"), .ffit_arg(re_d, "re_d", "long_radius_nozzle_coefficient")))
}

venturi_nozzle_coefficient <- function(d, d_o) {
  if (!(is.numeric(d) && is.numeric(d_o))) {
    return(.ffit_u("venturi_nozzle_coefficient", c("d", "d_o"), list(d, d_o)))
  }
  .ffit_finish("venturi_nozzle_coefficient", .Call(C_ffit_venturi_nozzle_coefficient, .ffit_arg(d, "d", "venturi_nozzle_coefficient"), .ffit_arg(d_o, "d_o", "venturi_nozzle_coefficient")))
}

nozzle_expansibility <- function(d, d_o, p1, p2, kappa) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(p1) && is.numeric(p2) && is.numeric(kappa))) {
    return(.ffit_u("nozzle_expansibility", c("d", "d_o", "p1", "p2", "kappa"), list(d, d_o, p1, p2, kappa)))
  }
  .ffit_finish("nozzle_expansibility", .Call(C_ffit_nozzle_expansibility, .ffit_arg(d, "d", "nozzle_expansibility"), .ffit_arg(d_o, "d_o", "nozzle_expansibility"), .ffit_arg(p1, "p1", "nozzle_expansibility"), .ffit_arg(p2, "p2", "nozzle_expansibility"), .ffit_arg(kappa, "kappa", "nozzle_expansibility")))
}

orifice_coefficient <- function(d, d_o, re_d, taps) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(re_d) && is.numeric(taps))) {
    return(.ffit_u("orifice_coefficient", c("d", "d_o", "re_d", "taps"), list(d, d_o, re_d, taps)))
  }
  .ffit_finish("orifice_coefficient", .Call(C_ffit_orifice_coefficient, .ffit_arg(d, "d", "orifice_coefficient"), .ffit_arg(d_o, "d_o", "orifice_coefficient"), .ffit_arg(re_d, "re_d", "orifice_coefficient"), .ffit_arg(taps, "taps", "orifice_coefficient", TRUE)))
}

mass_flow <- function(meter, d, d_o, dp, rho, mu, epsilon) {
  if (!(is.numeric(meter) && is.numeric(d) && is.numeric(d_o) && is.numeric(dp) && is.numeric(rho) && is.numeric(mu) && is.numeric(epsilon))) {
    return(.ffit_u("mass_flow", c("meter", "d", "d_o", "dp", "rho", "mu", "epsilon"), list(meter, d, d_o, dp, rho, mu, epsilon)))
  }
  .ffit_finish("mass_flow", .Call(C_ffit_mass_flow, .ffit_arg(meter, "meter", "mass_flow", TRUE), .ffit_arg(d, "d", "mass_flow"), .ffit_arg(d_o, "d_o", "mass_flow"), .ffit_arg(dp, "dp", "mass_flow"), .ffit_arg(rho, "rho", "mass_flow"), .ffit_arg(mu, "mu", "mass_flow"), .ffit_arg(epsilon, "epsilon", "mass_flow")))
}

differential_pressure <- function(meter, d, d_o, qm, rho, mu, epsilon) {
  if (!(is.numeric(meter) && is.numeric(d) && is.numeric(d_o) && is.numeric(qm) && is.numeric(rho) && is.numeric(mu) && is.numeric(epsilon))) {
    return(.ffit_u("differential_pressure", c("meter", "d", "d_o", "qm", "rho", "mu", "epsilon"), list(meter, d, d_o, qm, rho, mu, epsilon)))
  }
  .ffit_finish("differential_pressure", .Call(C_ffit_differential_pressure, .ffit_arg(meter, "meter", "differential_pressure", TRUE), .ffit_arg(d, "d", "differential_pressure"), .ffit_arg(d_o, "d_o", "differential_pressure"), .ffit_arg(qm, "qm", "differential_pressure"), .ffit_arg(rho, "rho", "differential_pressure"), .ffit_arg(mu, "mu", "differential_pressure"), .ffit_arg(epsilon, "epsilon", "differential_pressure")))
}

contraction_beveled <- function(d1, d2, l, angle) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(l) && is.numeric(angle))) {
    return(.ffit_u("contraction_beveled", c("d1", "d2", "l", "angle"), list(d1, d2, l, angle)))
  }
  .ffit_finish("contraction_beveled", .Call(C_ffit_contraction_beveled, .ffit_arg(d1, "d1", "contraction_beveled"), .ffit_arg(d2, "d2", "contraction_beveled"), .ffit_arg(l, "l", "contraction_beveled"), .ffit_arg(angle, "angle", "contraction_beveled")))
}

diffuser_curved <- function(d1, d2, l) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(l))) {
    return(.ffit_u("diffuser_curved", c("d1", "d2", "l"), list(d1, d2, l)))
  }
  .ffit_finish("diffuser_curved", .Call(C_ffit_diffuser_curved, .ffit_arg(d1, "d1", "diffuser_curved"), .ffit_arg(d2, "d2", "diffuser_curved"), .ffit_arg(l, "l", "diffuser_curved")))
}

diffuser_pipe_reducer <- function(d1, d2, l, fd1, fd2) {
  if (!(is.numeric(d1) && is.numeric(d2) && is.numeric(l) && is.numeric(fd1) && is.numeric(fd2))) {
    return(.ffit_u("diffuser_pipe_reducer", c("d1", "d2", "l", "fd1", "fd2"), list(d1, d2, l, fd1, fd2)))
  }
  .ffit_finish("diffuser_pipe_reducer", .Call(C_ffit_diffuser_pipe_reducer, .ffit_arg(d1, "d1", "diffuser_pipe_reducer"), .ffit_arg(d2, "d2", "diffuser_pipe_reducer"), .ffit_arg(l, "l", "diffuser_pipe_reducer"), .ffit_arg(fd1, "fd1", "diffuser_pipe_reducer"), .ffit_arg(fd2, "fd2", "diffuser_pipe_reducer")))
}

entrance_beveled_orifice <- function(d, d_o, l, angle) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(l) && is.numeric(angle))) {
    return(.ffit_u("entrance_beveled_orifice", c("d", "d_o", "l", "angle"), list(d, d_o, l, angle)))
  }
  .ffit_finish("entrance_beveled_orifice", .Call(C_ffit_entrance_beveled_orifice, .ffit_arg(d, "d", "entrance_beveled_orifice"), .ffit_arg(d_o, "d_o", "entrance_beveled_orifice"), .ffit_arg(l, "l", "entrance_beveled_orifice"), .ffit_arg(angle, "angle", "entrance_beveled_orifice")))
}

orifice_quarter_circle_coefficient <- function(d, d_o) {
  if (!(is.numeric(d) && is.numeric(d_o))) {
    return(.ffit_u("orifice_quarter_circle_coefficient", c("d", "d_o"), list(d, d_o)))
  }
  .ffit_finish("orifice_quarter_circle_coefficient", .Call(C_ffit_orifice_quarter_circle_coefficient, .ffit_arg(d, "d", "orifice_quarter_circle_coefficient"), .ffit_arg(d_o, "d_o", "orifice_quarter_circle_coefficient")))
}

orifice_coefficient_from_loss <- function(d, d_o, k) {
  if (!(is.numeric(d) && is.numeric(d_o) && is.numeric(k))) {
    return(.ffit_u("orifice_coefficient_from_loss", c("d", "d_o", "k"), list(d, d_o, k)))
  }
  .ffit_finish("orifice_coefficient_from_loss", .Call(C_ffit_orifice_coefficient_from_loss, .ffit_arg(d, "d", "orifice_coefficient_from_loss"), .ffit_arg(d_o, "d_o", "orifice_coefficient_from_loss"), .ffit_arg(k, "k", "orifice_coefficient_from_loss")))
}
