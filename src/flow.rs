//! The flow equation of a differential pressure meter (ISO 5167-1): the mass flow from a
//! measured differential pressure (an iteration, because the discharge coefficient depends
//! on the Reynolds number of the flow), and the differential pressure of a given mass flow.
//!
//! Status: planned. Row `METER-FLOW-SOLUTION` writes this module and its test file
//! `tests/flow.rs`, and sets `status: implemented` in the spec file named below. Nothing else
//! is in this file yet. It needs the functions of the modules `orifice` and `nozzle`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). SI units: `d`, `d_o` in m, `dp` in Pa, `rho`
//! the density upstream in kg/m^3, `mu` the dynamic viscosity in Pa s, `qm` the mass flow
//! in kg/s, `epsilon` the expansibility factor (1 for a liquid; else from
//! `orifice_expansibility` or `nozzle_expansibility`).
//!
//! ```text
//! pub fn mass_flow<T: Float>(meter: Meter, d: T, d_o: T, dp: T, rho: T, mu: T, epsilon: T) -> Result<T, Error>
//! pub fn differential_pressure<T: Float>(meter: Meter, d: T, d_o: T, qm: T, rho: T, mu: T, epsilon: T) -> Result<T, Error>
//! ```
//!
//! `Meter` is `crate::meter::Meter`.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/flow.yaml` | `mass_flow`, `differential_pressure` | `values.tsv mass_flow`, `values.tsv differential_pressure` |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d_o", d_o, "d", d)` and `d_o < d` (else `InvalidInput` `d_o`); `dp`,
//! `qm`, `rho`, `mu` finite and `> 0`; `epsilon` finite, `> 0` and `<= 1`. An error of the
//! discharge coefficient function is passed on. A result that is not finite is
//! `Error::NoValue`.
//!
//! Method (design point G9 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals.
//!
//! ```text
//! C(re)  = the coefficient of the meter at the pipe Reynolds number re:
//!          Orifice(taps): crate::orifice::orifice_coefficient(d, d_o, re, taps)
//!          Isa1932Nozzle: crate::nozzle::isa_1932_nozzle_coefficient(d, d_o, re)
//!          LongRadiusNozzle: crate::nozzle::long_radius_nozzle_coefficient(d, d_o, re)
//!          VenturiNozzle: crate::nozzle::venturi_nozzle_coefficient(d, d_o)
//! re(q)  = (q * 4) / ((pi * d) * mu)
//! h      = epsilon * ((pi * 0.25) * d_o * d_o) / sqrt(om_4)      (om_4 = 1 - (d_o/d)^4, Ratio)
//! mass_flow:  w = h * sqrt(2 * dp * rho);  q = w;
//!             repeat at most 100 times: qn = w * C(re(q)); if |qn - q| <= 4 eps qn: return qn; q = qn
//!             after 100 steps: Error::NoConvergence
//! differential_pressure:  f = C(re(qm)) * h;  v = qm / f;  dp = (v * v) / (2 * rho)
//! ```
//!
//! The iteration is a fixed point: the coefficient changes little with the Reynolds number,
//! so it converges in about 10 steps (one step for the venturi nozzle).
