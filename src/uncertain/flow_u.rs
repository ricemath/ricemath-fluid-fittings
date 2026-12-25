//! Uncertain forms of the functions of `flow`.
//!
//! `mass_flow` solves `q = W C(Re)` with `Re = 4 q / (pi d mu)` by a fixed-point loop. Its
//! slopes are the implicit slopes of that equation at the converged `q`, never a derivative
//! of the loop: `dq/dx = (W_x C + W (C_x + C_Re Re_x)) / (1 - W C_Re 4 / (pi d mu))`.
//! `differential_pressure` is explicit. For an orifice meter the seam of the coefficient at
//! `d = 0.07112 m` is inherited (a corner: its step is 0).

use crate::error::Error;
use crate::float::Float;
use crate::flow::{differential_pressure, mass_flow};
use crate::meter::Meter;
use crate::nozzle::{
    isa_1932_nozzle_coefficient, long_radius_nozzle_coefficient, venturi_nozzle_coefficient,
};
use crate::orifice::orifice_coefficient;
use crate::uncertain::orifice_u::{coefficient_slopes, mark_seam, seam_gradient};
use crate::uncertain::{
    Limit, Measured, Propagated, Uncertain, UncertainError, above, finish, split,
};

/// The limits of the six real inputs of a flow function, with `name` the name of the third.
fn limits(name: &'static str, d: f64, d_o: f64) -> [Limit; 6] {
    let mut plate = above("d_o", 0.0);
    plate.hi = Some(d);
    let mut eps = above("epsilon", 0.0);
    eps.hi = Some(1.0);
    [
        above("d", d_o),
        plate,
        above(name, 0.0),
        above("rho", 0.0),
        above("mu", 0.0),
        eps,
    ]
}

/// The coefficient and its slopes `[d, d_o, re]` for the meter on one side of the seam.
fn meter_slopes(meter: Meter, d: f64, d_o: f64, re: f64, small: bool) -> (f64, [f64; 3]) {
    let b = d_o / d;
    match meter {
        Meter::Orifice(taps) => (
            orifice_coefficient(d, d_o, re, taps).unwrap_or(f64::NAN),
            coefficient_slopes(d, d_o, re, taps, small),
        ),
        Meter::Isa1932Nozzle => {
            let q = libm::pow(1.0e6 / re, 1.15);
            let slope = 0.00175 * b * b - 0.0033 * libm::pow(b, 4.15);
            let db = -0.2262 * 4.1 * libm::pow(b, 3.1)
                - (0.0035 * b - 0.0033 * 4.15 * libm::pow(b, 3.15)) * q;
            (
                isa_1932_nozzle_coefficient(d, d_o, re).unwrap_or(f64::NAN),
                [-db * b / d, db / d, slope * 1.15 * q / re],
            )
        }
        Meter::LongRadiusNozzle => {
            let r = libm::sqrt(b * 1.0e6 / re);
            let db = -0.00653 * r / (2.0 * b);
            (
                long_radius_nozzle_coefficient(d, d_o, re).unwrap_or(f64::NAN),
                [-db * b / d, db / d, 0.00653 * r / (2.0 * re)],
            )
        }
        Meter::VenturiNozzle => {
            let db = -0.196 * 4.5 * libm::pow(b, 3.5);
            (
                venturi_nozzle_coefficient(d, d_o).unwrap_or(f64::NAN),
                [-db * b / d, db / d, 0.0],
            )
        }
    }
}

/// The gradient of the flow function, on the seam side `small`, and for the nominal `x`.
///
/// `x` is `[d, d_o, load, rho, mu, epsilon]`; `load` is `dp` for the mass flow and `qm` for
/// the differential pressure.
fn flow_slopes(meter: Meter, x: &[f64; 6], mass: bool, small: bool) -> [f64; 6] {
    let [d, d_o, load, rho, mu, eps] = *x;
    let b = d_o / d;
    let b3 = b * b * b;
    let om4 = 1.0 - b * b3;
    // Log slopes of `h = eps pi/4 d_o^2 / sqrt(om4)` for d and d_o.
    let h_d = -2.0 * b * b3 / (d * om4);
    let h_do = 2.0 / d_o + 2.0 * b3 / (d * om4);
    if mass {
        let q = mass_flow(meter, d, d_o, load, rho, mu, eps).unwrap_or(f64::NAN);
        let re = 4.0 * q / (core::f64::consts::PI * d * mu);
        let (c, [cd, cdo, cre]) = meter_slopes(meter, d, d_o, re, small);
        let w = q / c;
        let den = 1.0 - w * cre * re / q;
        let cd_tot = cd - cre * re / d;
        let cmu_tot = -cre * re / mu;
        [
            (w * h_d * c + w * cd_tot) / den,
            (w * h_do * c + w * cdo) / den,
            w * c / (2.0 * load) / den,
            w * c / (2.0 * rho) / den,
            w * cmu_tot / den,
            w * c / eps / den,
        ]
    } else {
        let re = 4.0 * load / (core::f64::consts::PI * d * mu);
        let (c, [cd, cdo, cre]) = meter_slopes(meter, d, d_o, re, small);
        let h = eps * (core::f64::consts::PI * 0.25) * d_o * d_o / libm::sqrt(om4);
        let f = c * h;
        let p = (load / f) * (load / f) / (2.0 * rho);
        [
            p * (-2.0 * (cd - cre * re / d) / c - 2.0 * h_d),
            p * (-2.0 * cdo / c - 2.0 * h_do),
            p * (2.0 / load - 2.0 * cre * re / (load * c)),
            -p / rho,
            p * 2.0 * cre * re / (c * mu),
            -2.0 * p / eps,
        ]
    }
}

/// The shared tail of the two propagate functions.
fn flow_propagate<T: Float>(
    plain: Result<T, Error>,
    meter: Meter,
    name: &'static str,
    mass: bool,
    values: [T; 6],
    std_devs: [T; 6],
    corr: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [d, d_o, ..] = values;
    let [sd, ..] = std_devs;
    let mut u = [0.0_f64; 6];
    for (dst, v) in u.iter_mut().zip(&std_devs) {
        *dst = v.to_f64();
    }
    let mut near = false;
    let mut result = finish(
        plain,
        &values,
        &std_devs,
        corr,
        &limits(name, d.to_f64(), d_o.to_f64()),
        |x| {
            let [d, ..] = *x;
            if matches!(meter, Meter::Orifice(_)) {
                let (g, n) = seam_gradient(d, sd.to_f64(), &u, corr, |small| {
                    flow_slopes(meter, x, mass, small)
                });
                near = n;
                g
            } else {
                flow_slopes(meter, x, mass, false)
            }
        },
    )?;
    mark_seam(&mut result, near);
    Ok(result)
}

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// # Usage
///
/// [`mass_flow`] with an uncertainty for each real input. The meter stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::flow::mass_flow_u;
/// use ricemath_fluid_fittings::meter::{Meter, Taps};
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = mass_flow_u(Meter::Orifice(Taps::Corner), m(0.1_f64, 0.0005), m(0.05, 0.0005), m(1.0e4, 100.0), m(998.0, 1.0), m(1.0e-3, 1.0e-5), m(0.99, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn mass_flow_u<T: Float>(
    meter: Meter,
    d: Measured<T>,
    d_o: Measured<T>,
    dp: Measured<T>,
    rho: Measured<T>,
    mu: Measured<T>,
    epsilon: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, dp, rho, mu, epsilon]);
    mass_flow_propagate(meter, v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// # Usage
///
/// [`mass_flow`] with the full gradient `[d, d_o, dp, rho, mu, epsilon]`. The slopes are the
/// implicit slopes of the fixed-point equation at the converged flow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::flow::mass_flow_propagate;
/// use ricemath_fluid_fittings::meter::{Meter, Taps};
/// let p = mass_flow_propagate(Meter::Orifice(Taps::Corner), [0.1_f64, 0.05, 1.0e4, 998.0, 1.0e-3, 0.99], [0.0_f64; 6], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn mass_flow_propagate<T: Float>(
    meter: Meter,
    values: [T; 6],
    std_devs: [T; 6],
    corr: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [d, d_o, dp, rho, mu, epsilon] = values;
    flow_propagate(
        mass_flow(meter, d, d_o, dp, rho, mu, epsilon),
        meter,
        "dp",
        true,
        values,
        std_devs,
        corr,
    )
}

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// # Usage
///
/// [`differential_pressure`] with an uncertainty for each real input. The meter stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::flow::differential_pressure_u;
/// use ricemath_fluid_fittings::meter::{Meter, Taps};
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = differential_pressure_u(Meter::Orifice(Taps::Corner), m(0.1_f64, 0.0005), m(0.05, 0.0005), m(5.0, 0.05), m(998.0, 1.0), m(1.0e-3, 1.0e-5), m(0.99, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn differential_pressure_u<T: Float>(
    meter: Meter,
    d: Measured<T>,
    d_o: Measured<T>,
    qm: Measured<T>,
    rho: Measured<T>,
    mu: Measured<T>,
    epsilon: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, qm, rho, mu, epsilon]);
    differential_pressure_propagate(meter, v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25 for the meters named below. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn for the meters `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`: they depend on a withdrawn nozzle coefficient; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The orifice meters stay.
///
/// # Usage
///
/// [`differential_pressure`] with the full gradient `[d, d_o, qm, rho, mu, epsilon]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::flow::differential_pressure_propagate;
/// use ricemath_fluid_fittings::meter::{Meter, Taps};
/// let p = differential_pressure_propagate(Meter::Orifice(Taps::Corner), [0.1_f64, 0.05, 5.0, 998.0, 1.0e-3, 0.99], [0.0_f64; 6], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn differential_pressure_propagate<T: Float>(
    meter: Meter,
    values: [T; 6],
    std_devs: [T; 6],
    corr: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [d, d_o, qm, rho, mu, epsilon] = values;
    flow_propagate(
        differential_pressure(meter, d, d_o, qm, rho, mu, epsilon),
        meter,
        "qm",
        false,
        values,
        std_devs,
        corr,
    )
}
