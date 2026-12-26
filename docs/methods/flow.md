# Methods: meter flow (src/flow.rs)

Only orifice meters (`Meter::Orifice`) are open. A nozzle or Venturi meter returns the withdrawn error before any calculation (docs/WITHDRAWN.md).

Flow equation (Reader-Harris, Hodges and Rushworth, NSFMW 2008, paper 12, eq. 1): qm = C eps (pi / 4) d_o^2 sqrt(2 dp rho) / sqrt(1 - beta^4), with beta = d_o / d. Units: d, d_o in m, dp in Pa, rho in kg/m3, mu in Pa s, qm in kg/s; C and eps have no unit.

## mass_flow

Calculates qm from dp. C depends on the pipe Reynolds number Re_D = 4 qm / (pi d mu), and qm depends on C, so the code iterates.

Steps: refuse a withdrawn meter; check 0 < d_o < d (error names d_o); check dp, rho, mu and epsilon are finite and more than 0 and epsilon <= 1; form h = eps (pi / 4) d_o^2 / sqrt(1 - beta^4) and w = h sqrt(2 dp rho), the flow for C = 1. Start with q = w. Repeat at most 100 times: Re = 4 q / (pi d mu); qn = w * orifice_coefficient(d, d_o, Re, taps); stop and return qn when |qn - q| <= 4 machine epsilon qn; else q = qn. After 100 rounds the function returns `NoConvergence`.

Errors: `InvalidInput`, `NoConvergence`, `NoValue`, and the withdrawn error.

## differential_pressure

The same relation solved for dp from a given qm. Re_D follows from qm, so there is no loop: Re = 4 qm / (pi d mu); f = orifice_coefficient(...) * h; v = qm / f; dp = v^2 / (2 rho). The input checks are those of mass_flow with qm in the place of dp. Errors: `InvalidInput`, `NoValue`, and the withdrawn error.
