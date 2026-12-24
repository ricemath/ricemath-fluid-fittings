//! Correlated-gradient propagation through the numbered functions of the module.
//!
//! The argument list is the plain argument list (an enum argument keeps its place and has no
//! deviation) followed by one standard deviation for each real input. The result list is
//! `value`, `std_dev`, `note`, then the full gradient. The note is 0, or the 1-based position
//! of the input named by the `near_limit` warning.
use super::{Fault, code_of};
use core::ffi::c_char;
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError, WarningKind};
use ricemath_fluid_fittings::{
    basis, bend, contraction, diffuser, entrance, expansion, flow, nozzle, orifice, valve,
};
use ricemath_fluid_fittings_capi::{self as capi, RmFluidfittingsErrorDetail as Detail};

/// Status kinds of the C library used here.
const INVALID_INPUT: i32 = 1;
const NO_VALUE: i32 = 2;
const UNKNOWN: i32 = 6;

fn text<const N: usize>(dst: &mut [c_char; N], src: &str) {
    for (d, b) in dst.iter_mut().zip(src.bytes().take(N - 1)) {
        *d = c_char::from_ne_bytes([b]);
    }
}

fn uncertain_detail(code: i32, field: &str, reason: &str) -> Detail {
    let mut d = super::ZERO_DETAIL;
    d.code = code;
    text(&mut d.field, field);
    text(&mut d.reason, reason);
    d
}

/// The fault of an uncertain error; `names` are the real inputs in order.
fn fault_of(e: &UncertainError, names: &[&str]) -> Fault {
    let d = match e {
        UncertainError::BadStdDev { input } => {
            let at = names.iter().position(|n| n == input);
            let code = at.map_or(INVALID_INPUT, |i| {
                INVALID_INPUT + 256 * i32::try_from(i + 1).unwrap_or(0)
            });
            uncertain_detail(code, "std_dev", "std_dev is negative, infinite or NaN")
        }
        UncertainError::BadCorrelation { reason } => {
            uncertain_detail(INVALID_INPUT, "corr", reason)
        }
        UncertainError::Unavailable(u) => uncertain_detail(NO_VALUE, "", u.reason),
        UncertainError::Plain(p) => capi::fault_of(p, names).detail(),
        _ => uncertain_detail(UNKNOWN, "", ""),
    };
    Fault::Uncertain(Box::new(d))
}

type Run<const N: usize> =
    fn([f64; N], [f64; N], i32) -> Result<Propagated<f64, N>, UncertainError>;

/// Runs `f`; `at` is the place of the enum argument, if any.
fn run<const N: usize>(
    args: &[f64],
    names: [&str; N],
    at: Option<usize>,
    out: &mut Vec<f64>,
    f: Run<N>,
) -> Result<(), Fault> {
    let plain = N + usize::from(at.is_some());
    if args.len() != plain + N {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut v = [0.0; N];
    let mut code = 0;
    let mut k = 0;
    for (i, a) in args.iter().take(plain).enumerate() {
        if Some(i) == at {
            code = code_of(*a);
        } else if let Some(slot) = v.get_mut(k) {
            *slot = *a;
            k += 1;
        }
    }
    let mut s = [0.0; N];
    for (slot, a) in s.iter_mut().zip(args.iter().skip(plain)) {
        *slot = *a;
    }
    let p = f(v, s, code).map_err(|e| fault_of(&e, &names))?;
    let note = match p.output.warning {
        Some(w) if w.kind == WarningKind::NearLimit => names
            .iter()
            .position(|n| *n == w.input)
            .map_or(0.0, |i| f64::from(u32::try_from(i + 1).unwrap_or(0))),
        _ => 0.0,
    };
    out.extend([p.output.value, p.output.std_dev, note]);
    out.extend(p.gradient);
    Ok(())
}

macro_rules! table {
    ($($n:literal => [$($name:literal),*], $at:expr, $f:expr;)*) => {
        /// Propagates function number `function`.
        ///
        /// # Errors
        /// `BadCall` for a function with no propagation or a wrong count, else the core fault.
        pub fn propagate(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            match function {
                $($n => run(args, [$($name),*], $at, out, $f),)*
                _ => Err(Fault::BadCall("no propagation for this function number")),
            }
        }
    };
}

fn taps(c: i32) -> Result<ricemath_fluid_fittings::Taps, UncertainError> {
    capi::taps_of(c).map_err(UncertainError::Plain)
}
fn meter(c: i32) -> Result<ricemath_fluid_fittings::Meter, UncertainError> {
    capi::meter_of(c).map_err(UncertainError::Plain)
}

#[rustfmt::skip]
table! {
    0 => ["cv"], None, |v, s, _| valve::cv_to_kv_propagate(v, s, None);
    1 => ["kv"], None, |v, s, _| valve::kv_to_cv_propagate(v, s, None);
    2 => ["k", "d"], None, |v, s, _| valve::k_to_kv_propagate(v, s, None);
    3 => ["kv", "d"], None, |v, s, _| valve::kv_to_k_propagate(v, s, None);
    4 => ["k", "d"], None, |v, s, _| valve::k_to_cv_propagate(v, s, None);
    5 => ["cv", "d"], None, |v, s, _| valve::cv_to_k_propagate(v, s, None);
    6 => ["k1", "d1", "d2"], None, |v, s, _| basis::change_k_basis_propagate(v, s, None);
    7 => ["k", "rho", "v"], None, |v, s, _| basis::pressure_drop_propagate(v, s, None);
    8 => ["dp", "rho", "v"], None, |v, s, _| basis::k_from_pressure_drop_propagate(v, s, None);
    9 => ["d1", "d2"], None, |v, s, _| expansion::expansion_sudden_propagate(v, s, None);
    12 => ["d", "rc"], None, |v, s, _| entrance::entrance_rounded_propagate(v, s, None);
    13 => ["angle"], None, |v, s, _| entrance::entrance_angled_propagate(v, s, None);
    14 => ["d", "l", "angle"], None, |v, s, _| entrance::entrance_beveled_propagate(v, s, None);
    15 => ["d", "t"], None, |v, s, _| entrance::entrance_distance_propagate(v, s, None);
    16 => ["d1", "d2"], None, |v, s, _| contraction::contraction_sudden_propagate(v, s, None);
    17 => ["d1", "d2", "rc"], None, |v, s, _| contraction::contraction_rounded_propagate(v, s, None);
    18 => ["d1", "d2", "angle", "fd"], None, |v, s, _| contraction::contraction_conical_propagate(v, s, None);
    19 => ["d1", "d2", "angle", "fd"], None, |v, s, _| diffuser::diffuser_conical_propagate(v, s, None);
    20 => ["d", "rc", "angle", "fd"], None, |v, s, _| bend::bend_rounded_propagate(v, s, None);
    21 => ["angle"], None, |v, s, _| bend::bend_miter_propagate(v, s, None);
    22 => ["d", "d_o", "p1", "p2", "kappa"], None, |v, s, _| orifice::orifice_expansibility_propagate(v, s, None);
    23 => ["d", "d_o", "c", "dp"], None, |v, s, _| orifice::orifice_pressure_loss_propagate(v, s, None);
    24 => ["d", "d_o", "c"], None, |v, s, _| orifice::orifice_loss_coefficient_propagate(v, s, None);
    25 => ["d", "d_o", "re_d"], None, |v, s, _| nozzle::isa_1932_nozzle_coefficient_propagate(v, s, None);
    26 => ["d", "d_o", "re_d"], None, |v, s, _| nozzle::long_radius_nozzle_coefficient_propagate(v, s, None);
    27 => ["d", "d_o"], None, |v, s, _| nozzle::venturi_nozzle_coefficient_propagate(v, s, None);
    28 => ["d", "d_o", "p1", "p2", "kappa"], None, |v, s, _| nozzle::nozzle_expansibility_propagate(v, s, None);
    29 => ["d", "d_o", "re_d"], Some(3), |v, s, e| orifice::orifice_coefficient_propagate(v, s, taps(e)?, None);
    30 => ["d", "d_o", "dp", "rho", "mu", "epsilon"], Some(0), |v, s, e| flow::mass_flow_propagate(meter(e)?, v, s, None);
    31 => ["d", "d_o", "qm", "rho", "mu", "epsilon"], Some(0), |v, s, e| flow::differential_pressure_propagate(meter(e)?, v, s, None);
    32 => ["d1", "d2", "l", "angle"], None, |v, s, _| contraction::contraction_beveled_propagate(v, s, None);
    33 => ["d1", "d2", "l"], None, |v, s, _| diffuser::diffuser_curved_propagate(v, s, None);
    34 => ["d1", "d2", "l", "fd1", "fd2"], None, |v, s, _| diffuser::diffuser_pipe_reducer_propagate(v, s, None);
    35 => ["d", "d_o", "l", "angle"], None, |v, s, _| entrance::entrance_beveled_orifice_propagate(v, s, None);
    36 => ["d", "d_o"], None, |v, s, _| orifice::orifice_quarter_circle_coefficient_propagate(v, s, None);
    37 => ["d", "d_o", "k"], None, |v, s, _| orifice::orifice_coefficient_from_loss_propagate(v, s, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propagation_matches_the_core_and_keeps_the_count_rule() {
        let mut out = Vec::new();
        propagate(6, &[0.5, 0.1, 0.05, 0.0, 0.001, 0.0], &mut out).unwrap();
        let p =
            basis::change_k_basis_propagate([0.5_f64, 0.1, 0.05], [0.0, 0.001, 0.0], None).unwrap();
        assert_eq!(out[0].to_bits(), p.output.value.to_bits());
        assert_eq!(out[1].to_bits(), p.output.std_dev.to_bits());
        assert_eq!(out[3..], p.gradient);
        assert!(matches!(
            propagate(6, &[0.5], &mut out),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            propagate(10, &[], &mut out),
            Err(Fault::BadCall(_))
        ));
        let bad = propagate(6, &[0.5, 0.1, 0.05, 0.0, -1.0, 0.0], &mut out);
        assert!(matches!(bad, Err(Fault::Uncertain(d)) if d.code == 513));
    }
}
