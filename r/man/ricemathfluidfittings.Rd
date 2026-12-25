\name{ricemathfluidfittings}
\alias{ricemathfluidfittings}
\alias{cv_to_kv}
\alias{kv_to_cv}
\alias{k_to_kv}
\alias{kv_to_k}
\alias{k_to_cv}
\alias{cv_to_k}
\alias{change_k_basis}
\alias{pressure_drop}
\alias{k_from_pressure_drop}
\alias{expansion_sudden}
\alias{entrance_sharp}
\alias{exit_normal}
\alias{entrance_rounded}
\alias{entrance_angled}
\alias{entrance_beveled}
\alias{entrance_distance}
\alias{contraction_sudden}
\alias{contraction_rounded}
\alias{contraction_conical}
\alias{diffuser_conical}
\alias{bend_rounded}
\alias{bend_miter}
\alias{orifice_expansibility}
\alias{orifice_pressure_loss}
\alias{orifice_loss_coefficient}
\alias{isa_1932_nozzle_coefficient}
\alias{long_radius_nozzle_coefficient}
\alias{venturi_nozzle_coefficient}
\alias{nozzle_expansibility}
\alias{orifice_coefficient}
\alias{mass_flow}
\alias{differential_pressure}
\alias{contraction_beveled}
\alias{diffuser_curved}
\alias{diffuser_pipe_reducer}
\alias{entrance_beveled_orifice}
\alias{orifice_quarter_circle_coefficient}
\alias{orifice_coefficient_from_loss}
\alias{ffit_version}
\alias{ffit_kind_name}
\title{Pressure loss of pipe fittings and flow meters}
\description{Small calculations for pipes: loss coefficients K of fittings, valve Kv and Cv, and flow meters. Each function takes plain numbers, one value for each input, and returns one number.}
\usage{
cv_to_kv(cv)
kv_to_cv(kv)
k_to_kv(k, d)
kv_to_k(kv, d)
k_to_cv(k, d)
cv_to_k(cv, d)
change_k_basis(k1, d1, d2)
pressure_drop(k, rho, v)
k_from_pressure_drop(dp, rho, v)
expansion_sudden(d1, d2)
entrance_sharp()
exit_normal()
entrance_rounded(d, rc)
entrance_angled(angle)
entrance_beveled(d, l, angle)
entrance_distance(d, t)
contraction_sudden(d1, d2)
contraction_rounded(d1, d2, rc)
contraction_conical(d1, d2, angle, fd)
diffuser_conical(d1, d2, angle, fd)
bend_rounded(d, rc, angle, fd)
bend_miter(angle)
orifice_expansibility(d, d_o, p1, p2, kappa)
orifice_pressure_loss(d, d_o, c, dp)
orifice_loss_coefficient(d, d_o, c)
isa_1932_nozzle_coefficient(d, d_o, re_d)
long_radius_nozzle_coefficient(d, d_o, re_d)
venturi_nozzle_coefficient(d, d_o)
nozzle_expansibility(d, d_o, p1, p2, kappa)
orifice_coefficient(d, d_o, re_d, taps)
mass_flow(meter, d, d_o, dp, rho, mu, epsilon)
differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)
contraction_beveled(d1, d2, l, angle)
diffuser_curved(d1, d2, l)
diffuser_pipe_reducer(d1, d2, l, fd1, fd2)
entrance_beveled_orifice(d, d_o, l, angle)
orifice_quarter_circle_coefficient(d, d_o)
orifice_coefficient_from_loss(d, d_o, k)
ffit_version()
ffit_kind_name(code)
}
\arguments{
\item{...}{Numbers, one value for each input, in the order of the usage lines. Loss coefficient lengths are in any one common unit; meter lengths are in metres. Angles are in degrees. Pressures are in Pa, density in kg/m^3, viscosity in Pa s. The argument \code{taps} is 0 (corner), 1 (flange) or 2 (D and D/2). The argument \code{meter} is 0 to 5.}
\item{code}{A status code of an error.}
}
\value{A single number. When the C library rejects an input, the function stops with an error of class \code{ricemathfluidfittings_error}; use \code{tryCatch} to catch it. \code{ffit_version} gives the version of the C library.}
\details{
\itemize{
\item \code{cv_to_kv}: Kv from Cv; m^3/h. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{kv_to_cv}: Cv from Kv; US gal/min. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{k_to_kv}: Kv from K and the pipe diameter; m^3/h. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{kv_to_k}: K from Kv and the pipe diameter; dimensionless K. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{k_to_cv}: Cv from K and the pipe diameter; US gal/min.
\item \code{cv_to_k}: K from Cv and the pipe diameter; dimensionless K.
\item \code{change_k_basis}: K on a new diameter basis; dimensionless K.
\item \code{pressure_drop}: Pressure drop from K, density and velocity; Pa.
\item \code{k_from_pressure_drop}: K from pressure drop, density and velocity; dimensionless K.
\item \code{expansion_sudden}: K of a sudden expansion from inlet and outlet diameters; dimensionless K.
\item \code{entrance_sharp}: K of a sharp entrance; dimensionless K.
\item \code{exit_normal}: K of a normal exit; dimensionless K.
\item \code{entrance_rounded}: K of a rounded entrance; dimensionless K.
\item \code{entrance_angled}: K of an angled entrance; dimensionless K. The angle is in degrees.
\item \code{entrance_beveled}: K of a beveled entrance; dimensionless K. The angle is in degrees.
\item \code{entrance_distance}: K of an entrance with a protruding pipe; dimensionless K.
\item \code{contraction_sudden}: K of a sudden contraction; dimensionless K.
\item \code{contraction_rounded}: K of a rounded contraction; dimensionless K.
\item \code{contraction_conical}: K of a conical contraction; dimensionless K. The angle is in degrees.
\item \code{diffuser_conical}: K of a conical diffuser; dimensionless K. The angle is in degrees.
\item \code{bend_rounded}: K of a rounded bend; dimensionless K. The angle is in degrees.
\item \code{bend_miter}: K of a miter bend; dimensionless K. The angle is in degrees.
\item \code{orifice_expansibility}: Expansibility of an orifice plate; dimensionless epsilon.
\item \code{orifice_pressure_loss}: Permanent pressure loss of an orifice plate; Pa.
\item \code{orifice_loss_coefficient}: Loss coefficient of an orifice plate; dimensionless K.
\item \code{isa_1932_nozzle_coefficient}: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{long_radius_nozzle_coefficient}: Discharge coefficient of a long radius nozzle; dimensionless C. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{venturi_nozzle_coefficient}: Discharge coefficient of a venturi nozzle; dimensionless C. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{nozzle_expansibility}: Expansibility of a nozzle; dimensionless epsilon.
\item \code{orifice_coefficient}: Discharge coefficient of an orifice plate; dimensionless C. taps is 0 (corner), 1 (flange) or 2 (D and D/2).
\item \code{mass_flow}: Mass flow of a meter from the pressure difference; kg/s. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*).
\item \code{differential_pressure}: Pressure difference of a meter from the mass flow; Pa. meter is 0 to 5 (RM_FLUIDFITTINGS_METER_*).
\item \code{contraction_beveled}: K of contraction beveled; dimensionless K.
\item \code{diffuser_curved}: K of diffuser curved; dimensionless K.
\item \code{diffuser_pipe_reducer}: K of diffuser pipe reducer; dimensionless K.
\item \code{entrance_beveled_orifice}: K of entrance beveled orifice; dimensionless K.
\item \code{orifice_quarter_circle_coefficient}: Discharge coefficient of a quarter-circle orifice; dimensionless C. Withdrawn: see docs/WITHDRAWN.md in the repository.
\item \code{orifice_coefficient_from_loss}: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.
}
}
\examples{
cv_to_kv(10)
tryCatch(cv_to_kv(-1), ricemathfluidfittings_error = function(e) conditionMessage(e))
}
