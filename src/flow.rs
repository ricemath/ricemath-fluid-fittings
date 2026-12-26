//! The flow equation of a differential pressure meter (ISO 5167-1): the mass flow from a
//! measured differential pressure (an iteration, because the discharge coefficient depends
//! on the Reynolds number of the flow), and the differential pressure of a given mass flow.
//!
//! Status: implemented. Row `METER-FLOW-SOLUTION` writes this module and its test file
//! `tests/flow.rs`, and sets `status: implemented` in the spec file named below.
//! It needs the functions of the modules `orifice` and `nozzle`.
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

use crate::error::{Error, check_positive, ratio, value};
use crate::float::Float;
use crate::meter::Meter;
use crate::nozzle::{
    isa_1932_nozzle_coefficient, long_radius_nozzle_coefficient, venturi_nozzle_coefficient,
};
use crate::orifice::orifice_coefficient;

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// Tells you how much fluid flows in a pipe when you measured the pressure difference across a
/// meter. Use it to read a flow from a meter gauge.
///
/// Mass flow in kg/s: `qm = C(Re_D) epsilon (pi/4) d_o^2 sqrt(2 dp rho) / sqrt(1-beta^4)`,
/// where `beta = d_o/d` and `Re_D = 4 qm / (pi d mu)`.
///
/// Uses SI units, finite positive diameters with `d_o < d`, positive finite `dp`, `rho`,
/// `mu`, and finite `0 < epsilon <= 1`. The coefficient's stated correlation ranges
/// are documented in [`crate::orifice`] and [`crate::nozzle`], and are not checked (G4).
/// Spec `range_note`: SI units; `d_o < d`; `dp`, `qm`, `rho`, `mu > 0`;
/// `0 < epsilon <= 1`; no convergence after 100 steps; coefficient errors pass through.
///
/// # Usage
///
/// Use to infer kg/s from meter pressure difference; use [`differential_pressure`]
/// for the inverse. Select the geometry and taps with `meter`.
/// Finite positive `d`, `d_o` are in m with `d_o < d`; `dp` is positive Pa,
/// `rho` positive kg/m^3, `mu` positive Pa s, all finite. Dimensionless
/// `epsilon` is finite in `(0, 1]`: use 1 for liquids, an expansibility model for gas.
/// Do not use permanent pressure loss for `dp` or kinematic viscosity for `mu`.
/// Check the selected coefficient's validity limits in [`crate::orifice`] or
/// [`crate::nozzle`]; these correlation limits are not enforced.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (diameters checked by `d_o`, then
/// `d`, then strict inequality; followed by `dp`, `rho`, `mu`, `epsilon`). Coefficient
/// errors pass through. [`Error::NoValue`] means the result is not finite;
/// [`Error::NoConvergence`] means the fixed point did not converge in 100 steps.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{mass_flow, venturi_nozzle_coefficient, Meter};
/// let qm = mass_flow(Meter::VenturiNozzle, 0.1_f64, 0.05, 100.0, 998.0, 1e-3, 1.0).unwrap();
/// let c = venturi_nozzle_coefficient(0.1_f64, 0.05).unwrap();
/// let expected = c * core::f64::consts::PI / 4.0 * 0.05_f64.powi(2)
///     * (2.0_f64 * 100.0 * 998.0).sqrt() / (1.0_f64 - 0.5_f64.powi(4)).sqrt();
/// assert!((qm - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Choose the coefficient with `meter`. For gas, get epsilon from
/// [`orifice_expansibility`](crate::orifice_expansibility) or
/// [`nozzle_expansibility`](crate::nozzle_expansibility). The direct reverse is
/// [`differential_pressure`]. Method: see [fixed-point
/// iteration](https://en.wikipedia.org/wiki/Fixed-point_iteration).
///
/// # See also
///
/// - [`differential_pressure`]: direct inverse.
/// - [`orifice_expansibility`](crate::orifice_expansibility): gas correction for an orifice.
/// - [`nozzle_expansibility`](crate::nozzle_expansibility): gas correction for a nozzle.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: ISO 5167-1:2003, Part 1: General principles and requirements; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/flow.yaml` for validation routes and domain versus recalled validity ranges.
pub fn mass_flow<T: Float>(
    meter: Meter,
    d: T,
    d_o: T,
    dp: T,
    rho: T,
    mu: T,
    epsilon: T,
) -> Result<T, Error> {
    if is_withdrawn(meter) {
        return Err(withdrawn());
    }
    let om4 = throat(d, d_o)?;
    check_flow_inputs("dp", dp, rho, mu, epsilon)?;
    let h = epsilon * ((T::PI * T::from_f64(0.25)) * d_o * d_o) / om4.sqrt();
    let w = h * (T::from_f64(2.0) * dp * rho).sqrt();
    let mut q = w;
    for _ in 0..100 {
        let re = (q * T::from_f64(4.0)) / ((T::PI * d) * mu);
        let qn = w * coefficient(meter, d, d_o, re)?;
        if (qn - q).abs() <= T::from_f64(4.0) * T::EPSILON * qn {
            return value(qn);
        }
        q = qn;
    }
    Err(Error::NoConvergence {
        reason: "the meter mass flow fixed point did not converge in 100 steps",
    })
}

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// Tells you the pressure difference that a meter shows for a given flow. Use it to check what a
/// gauge must read.
///
/// Differential pressure in Pa: `dp = (qm / (C(Re_D) h))^2 / (2 rho)`, with
/// `h = epsilon (pi/4) d_o^2 / sqrt(1-beta^4)` and `Re_D = 4 qm / (pi d mu)`.
///
/// Uses SI units, finite positive diameters with `d_o < d`, positive finite `qm`, `rho`,
/// `mu`, and finite `0 < epsilon <= 1`. The coefficient's stated correlation ranges
/// are documented in [`crate::orifice`] and [`crate::nozzle`], and are not checked (G4).
/// Spec `range_note`: SI units; `d_o < d`; `dp`, `qm`, `rho`, `mu > 0`;
/// `0 < epsilon <= 1`; coefficient errors pass through. This inverse is direct;
/// the 100-step convergence limit applies to [`mass_flow`].
///
/// # Usage
///
/// Use to predict meter differential pressure in Pa from kg/s;
/// use [`mass_flow`] for the iterative inverse. Select geometry and taps with `meter`.
/// Finite positive `d`, `d_o` are in m with `d_o < d`; `qm` is positive kg/s,
/// `rho` positive kg/m^3, `mu` positive Pa s, all finite. Dimensionless
/// `epsilon` is finite in `(0, 1]`: use 1 for liquids, an expansibility model for gas.
/// Do not confuse this pressure difference with permanent loss, or kg/s with m^3/s.
/// Check the selected coefficient's validity limits in [`crate::orifice`] or
/// [`crate::nozzle`]; these correlation limits are not enforced.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (diameters checked by `d_o`, then
/// `d`, then strict inequality; followed by `qm`, `rho`, `mu`, `epsilon`). Coefficient
/// errors pass through. [`Error::NoValue`] means the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{mass_flow, differential_pressure, Meter};
/// let meter = Meter::VenturiNozzle;
/// let qm = mass_flow(meter, 0.1_f64, 0.05, 100.0, 998.0, 1e-3, 1.0).unwrap();
/// let dp = differential_pressure(meter, 0.1, 0.05, qm, 998.0, 1e-3, 1.0).unwrap();
/// assert!((dp - 100.0).abs() <= 128.0 * f64::EPSILON * 100.0);
/// ```
///
/// # How it fits
///
/// Choose the coefficient with `meter`. For gas, get epsilon from
/// [`orifice_expansibility`](crate::orifice_expansibility) or
/// [`nozzle_expansibility`](crate::nozzle_expansibility). The reverse is
/// [`mass_flow`]. Method: see [differential pressure flow
/// meter](https://en.wikipedia.org/wiki/Flow_measurement).
///
/// # See also
///
/// - [`mass_flow`]: iterative inverse.
/// - [`orifice_pressure_loss`](crate::orifice_pressure_loss): permanent loss for an orifice.
/// - [`nozzle_expansibility`](crate::nozzle_expansibility): gas correction for a nozzle.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: ISO 5167-1:2003, Part 1: General principles and requirements; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/flow.yaml` for validation routes and domain versus recalled validity ranges.
pub fn differential_pressure<T: Float>(
    meter: Meter,
    d: T,
    d_o: T,
    qm: T,
    rho: T,
    mu: T,
    epsilon: T,
) -> Result<T, Error> {
    if is_withdrawn(meter) {
        return Err(withdrawn());
    }
    let om4 = throat(d, d_o)?;
    check_flow_inputs("qm", qm, rho, mu, epsilon)?;
    let h = epsilon * ((T::PI * T::from_f64(0.25)) * d_o * d_o) / om4.sqrt();
    let re = (qm * T::from_f64(4.0)) / ((T::PI * d) * mu);
    let f = coefficient(meter, d, d_o, re)? * h;
    let v = qm / f;
    value((v * v) / (T::from_f64(2.0) * rho))
}

/// Check the throat and return the stable `1 - beta^4`.
fn throat<T: Float>(d: T, d_o: T) -> Result<T, Error> {
    let r = ratio("d_o", d_o, "d", d)?;
    if d_o >= d {
        return Err(Error::InvalidInput {
            name: "d_o",
            reason: "must be smaller than the pipe diameter",
        });
    }
    Ok(r.one_minus_pow(4))
}

/// Check the remaining inputs in signature order.
fn check_flow_inputs<T: Float>(
    name: &'static str,
    x: T,
    rho: T,
    mu: T,
    epsilon: T,
) -> Result<(), Error> {
    check_positive(name, x)?;
    check_positive("rho", rho)?;
    check_positive("mu", mu)?;
    check_positive("epsilon", epsilon)?;
    if epsilon > T::ONE {
        return Err(Error::InvalidInput {
            name: "epsilon",
            reason: "must not be greater than 1",
        });
    }
    Ok(())
}

/// The nozzle meters are withdrawn: their discharge coefficients are not in this library.
pub(crate) fn is_withdrawn(meter: Meter) -> bool {
    !matches!(meter, Meter::Orifice(_))
}

/// Dispatch to the selected meter's existing discharge coefficient.
fn coefficient<T: Float>(meter: Meter, d: T, d_o: T, re: T) -> Result<T, Error> {
    match meter {
        Meter::Orifice(taps) => orifice_coefficient(d, d_o, re, taps),
        Meter::Isa1932Nozzle | Meter::LongRadiusNozzle | Meter::VenturiNozzle => Err(withdrawn()),
    }
}
pub use crate::uncertain::flow_u::*;
