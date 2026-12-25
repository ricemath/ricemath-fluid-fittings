//! The measured `_u` and `_f32_u` exports of the nine flow functions that gained uncertain forms:
//! reference rows, the f32 tolerance, the correlated `_propagate` covariance, the seam and the
//! error path.

use core::ptr::null_mut;
use ricemath_fluid_fittings::uncertain::Measured as Core;
use ricemath_fluid_fittings_capi as c;
use ricemath_fluid_fittings_capi::measured::{Measured, MeasuredOut};

const DATA: &str = include_str!("../../tests/data/uncertain_reference.tsv");
const SENTINEL: f64 = -7.25;
const NAMES: [&str; 9] = [
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
    "nozzle_expansibility",
    "orifice_expansibility",
    "orifice_pressure_loss",
    "orifice_loss_coefficient",
    "orifice_quarter_circle_coefficient",
    "orifice_coefficient_from_loss",
];

type Prop = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut c::RmFluidfittingsErrorDetail,
) -> i32;

/// The result of a C call: the status code, the value, the deviation and the note.
#[derive(Debug)]
struct Res {
    code: i32,
    value: f64,
    std_dev: f64,
    note: i32,
}

fn m64(value: f64, std_dev: f64) -> Measured<f64> {
    Measured { value, std_dev }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the f32 call takes narrowed inputs"
)]
fn m32(value: f64, std_dev: f64) -> Measured<f32> {
    Measured {
        value: value as f32,
        std_dev: std_dev as f32,
    }
}

fn core(value: f64, std_dev: f64) -> Core<f64> {
    Core::new(value, std_dev).unwrap_or_else(|_| Core::exact(f64::NAN))
}

fn call64(name: &str, x: &[f64], u: &[f64]) -> Res {
    let mut o = MeasuredOut {
        value: SENTINEL,
        std_dev: SENTINEL,
        note: -9,
    };
    // SAFETY: `o` is writable for one value; `detail` is null (allowed).
    let code = match name {
        "isa_1932_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_isa_1932_nozzle_coefficient_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "long_radius_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_long_radius_nozzle_coefficient_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "venturi_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_venturi_nozzle_coefficient_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                &raw mut o,
                null_mut(),
            )
        },
        "nozzle_expansibility" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_nozzle_expansibility_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                m64(at(x, 3), at(u, 3)),
                m64(at(x, 4), at(u, 4)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_expansibility" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_expansibility_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                m64(at(x, 3), at(u, 3)),
                m64(at(x, 4), at(u, 4)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_pressure_loss" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_pressure_loss_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                m64(at(x, 3), at(u, 3)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_loss_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_loss_coefficient_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_quarter_circle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_quarter_circle_coefficient_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_coefficient_from_loss" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_coefficient_from_loss_u(
                m64(at(x, 0), at(u, 0)),
                m64(at(x, 1), at(u, 1)),
                m64(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        _ => Res::none(),
    };
    Res {
        code,
        value: o.value,
        std_dev: o.std_dev,
        note: o.note,
    }
}

fn call32(name: &str, x: &[f64], u: &[f64]) -> Res {
    let mut o = MeasuredOut::<f32> {
        value: -7.25,
        std_dev: -7.25,
        note: -9,
    };
    // SAFETY: `o` is writable for one value; `detail` is null (allowed).
    let code = match name {
        "isa_1932_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_isa_1932_nozzle_coefficient_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "long_radius_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_long_radius_nozzle_coefficient_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "venturi_nozzle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_venturi_nozzle_coefficient_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                &raw mut o,
                null_mut(),
            )
        },
        "nozzle_expansibility" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_nozzle_expansibility_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                m32(at(x, 3), at(u, 3)),
                m32(at(x, 4), at(u, 4)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_expansibility" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_expansibility_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                m32(at(x, 3), at(u, 3)),
                m32(at(x, 4), at(u, 4)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_pressure_loss" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_pressure_loss_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                m32(at(x, 3), at(u, 3)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_loss_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_loss_coefficient_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_quarter_circle_coefficient" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_quarter_circle_coefficient_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                &raw mut o,
                null_mut(),
            )
        },
        "orifice_coefficient_from_loss" => {
            // SAFETY: `o` is writable for one value; `detail` is null (allowed).
            unsafe {
            c::measured::rm_fluid_fittings_orifice_coefficient_from_loss_f32_u(
                m32(at(x, 0), at(u, 0)),
                m32(at(x, 1), at(u, 1)),
                m32(at(x, 2), at(u, 2)),
                &raw mut o,
                null_mut(),
            )
        },
        _ => Res::none(),
    };
    Res {
        code,
        value: f64::from(o.value),
        std_dev: f64::from(o.std_dev),
        note: o.note,
    }
}

/// The Rust core result: value, deviation and whether it carries a warning.
fn call_core(name: &str, x: &[f64], u: &[f64]) -> Option<(f64, f64, bool)> {
    match name {
        "isa_1932_nozzle_coefficient" => {
            ricemath_fluid_fittings::nozzle::isa_1932_nozzle_coefficient_u(
                core(at(x, 0), at(u, 0)),
                core(at(x, 1), at(u, 1)),
                core(at(x, 2), at(u, 2)),
            )
            .ok()
            .map(|r| (r.value, r.std_dev, r.warning.is_some()))
        }
        "long_radius_nozzle_coefficient" => {
            ricemath_fluid_fittings::nozzle::long_radius_nozzle_coefficient_u(
                core(at(x, 0), at(u, 0)),
                core(at(x, 1), at(u, 1)),
                core(at(x, 2), at(u, 2)),
            )
            .ok()
            .map(|r| (r.value, r.std_dev, r.warning.is_some()))
        }
        "venturi_nozzle_coefficient" => {
            ricemath_fluid_fittings::nozzle::venturi_nozzle_coefficient_u(
                core(at(x, 0), at(u, 0)),
                core(at(x, 1), at(u, 1)),
            )
            .ok()
            .map(|r| (r.value, r.std_dev, r.warning.is_some()))
        }
        "nozzle_expansibility" => ricemath_fluid_fittings::nozzle::nozzle_expansibility_u(
            core(at(x, 0), at(u, 0)),
            core(at(x, 1), at(u, 1)),
            core(at(x, 2), at(u, 2)),
            core(at(x, 3), at(u, 3)),
            core(at(x, 4), at(u, 4)),
        )
        .ok()
        .map(|r| (r.value, r.std_dev, r.warning.is_some())),
        "orifice_expansibility" => ricemath_fluid_fittings::orifice::orifice_expansibility_u(
            core(at(x, 0), at(u, 0)),
            core(at(x, 1), at(u, 1)),
            core(at(x, 2), at(u, 2)),
            core(at(x, 3), at(u, 3)),
            core(at(x, 4), at(u, 4)),
        )
        .ok()
        .map(|r| (r.value, r.std_dev, r.warning.is_some())),
        "orifice_pressure_loss" => ricemath_fluid_fittings::orifice::orifice_pressure_loss_u(
            core(at(x, 0), at(u, 0)),
            core(at(x, 1), at(u, 1)),
            core(at(x, 2), at(u, 2)),
            core(at(x, 3), at(u, 3)),
        )
        .ok()
        .map(|r| (r.value, r.std_dev, r.warning.is_some())),
        "orifice_loss_coefficient" => ricemath_fluid_fittings::orifice::orifice_loss_coefficient_u(
            core(at(x, 0), at(u, 0)),
            core(at(x, 1), at(u, 1)),
            core(at(x, 2), at(u, 2)),
        )
        .ok()
        .map(|r| (r.value, r.std_dev, r.warning.is_some())),
        "orifice_quarter_circle_coefficient" => {
            ricemath_fluid_fittings::orifice::orifice_quarter_circle_coefficient_u(
                core(at(x, 0), at(u, 0)),
                core(at(x, 1), at(u, 1)),
            )
            .ok()
            .map(|r| (r.value, r.std_dev, r.warning.is_some()))
        }
        "orifice_coefficient_from_loss" => {
            ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss_u(
                core(at(x, 0), at(u, 0)),
                core(at(x, 1), at(u, 1)),
                core(at(x, 2), at(u, 2)),
            )
            .ok()
            .map(|r| (r.value, r.std_dev, r.warning.is_some()))
        }
        other => panic!("unknown function {other}"),
    }
}

fn prop(name: &str) -> Prop {
    match name {
        "isa_1932_nozzle_coefficient" => c::rm_fluidfittings_isa_1932_nozzle_coefficient_propagate,
        "long_radius_nozzle_coefficient" => {
            c::rm_fluidfittings_long_radius_nozzle_coefficient_propagate
        }
        "venturi_nozzle_coefficient" => c::rm_fluidfittings_venturi_nozzle_coefficient_propagate,
        "nozzle_expansibility" => c::rm_fluidfittings_nozzle_expansibility_propagate,
        "orifice_expansibility" => c::rm_fluidfittings_orifice_expansibility_propagate,
        "orifice_pressure_loss" => c::rm_fluidfittings_orifice_pressure_loss_propagate,
        "orifice_loss_coefficient" => c::rm_fluidfittings_orifice_loss_coefficient_propagate,
        "orifice_quarter_circle_coefficient" => {
            c::rm_fluidfittings_orifice_quarter_circle_coefficient_propagate
        }
        "orifice_coefficient_from_loss" => {
            c::rm_fluidfittings_orifice_coefficient_from_loss_propagate
        }
        other => panic!("unknown function {other}"),
    }
}

fn near(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs()
}

type Row = (String, f64, Vec<f64>, Vec<f64>);

/// The reference rows of the nine functions: name, value, inputs, gradient.
fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    for l in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let mut cells = l.split('\t');
        let name = cells.next().unwrap_or_default().to_string();
        if !NAMES.contains(&name.as_str()) {
            continue;
        }
        let mut nums = cells.map(|s| s.parse::<f64>().unwrap_or(f64::NAN));
        let value = nums.next().unwrap_or(f64::NAN);
        let (mut x, mut g) = (Vec::new(), Vec::new());
        while let (Some(a), Some(b)) = (nums.next(), nums.next()) {
            x.push(a);
            g.push(b);
        }
        out.push((name, value, x, g));
    }
    out
}

/// The deviation of a result from independent inputs: the root of the sum of squares.
fn root_sum(g: &[f64], u: &[f64]) -> f64 {
    g.iter()
        .zip(u)
        .map(|(a, b)| (a * b) * (a * b))
        .sum::<f64>()
        .sqrt()
}

#[test]
fn given_the_reference_rows_when_called_through_u_then_value_and_deviation_agree() {
    let rows = rows();
    assert!(rows.len() >= 18);
    for (name, value, x, g) in &rows {
        let zero = vec![0.0; x.len()];
        let a = call64(name, x, &zero);
        assert_eq!((a.code, a.note), (0, 0), "{name}");
        assert!(near(a.value, *value, 1e-9), "{name}: {a:?}");
        assert_eq!(a.std_dev, 0.0, "{name}");
        let u: Vec<f64> = x.iter().map(|v| 0.0001 * v.abs()).collect();
        let a = call64(name, x, &u);
        assert_eq!(a.code, 0, "{name}");
        assert!(near(a.value, *value, 1e-9), "{name}");
        assert!(near(a.std_dev, root_sum(g, &u), 1e-6), "{name}: {a:?}");
    }
}

#[test]
fn given_correlated_inputs_when_propagated_then_the_covariance_matches_the_reference() {
    for (name, value, x, g) in rows() {
        let n = x.len();
        let u: Vec<f64> = x.iter().map(|v| 0.0001 * v.abs()).collect();
        let mut corr = vec![0.5; n * n];
        for i in 0..n {
            corr[i * n + i] = 1.0;
        }
        let (mut v, mut s, mut note) = (SENTINEL, SENTINEL, -9);
        let mut grad = vec![SENTINEL; n];
        // SAFETY: `x` and `u` hold n values, `corr` holds n * n, each output is writable.
        let code = unsafe {
            prop(&name)(
                x.as_ptr(),
                u.as_ptr(),
                corr.as_ptr(),
                &raw mut v,
                &raw mut s,
                &raw mut note,
                grad.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(code, 0, "{name}");
        assert!(near(v, value, 1e-9), "{name}");
        let mut var = 0.0;
        for i in 0..n {
            for j in 0..n {
                var += g[i] * g[j] * u[i] * u[j] * corr[i * n + j];
            }
        }
        assert!(near(s, var.sqrt(), 1e-6), "{name}: {s} vs {}", var.sqrt());
    }
}

#[test]
fn given_an_f32_call_when_compared_with_f64_then_it_agrees_within_the_f32_tolerance() {
    for (name, value, x, _) in rows() {
        let u: Vec<f64> = x.iter().map(|v| 0.01 * v.abs()).collect();
        let wide = call64(&name, &x, &u);
        let narrow = call32(&name, &x, &u);
        assert_eq!((wide.code, narrow.code), (0, 0), "{name}");
        assert!(near(narrow.value, value, 1e-4), "{name}: {narrow:?}");
        assert!(near(narrow.value, wide.value, 1e-4), "{name}");
        assert!(
            near(narrow.std_dev, wide.std_dev, 2e-3),
            "{name}: {narrow:?} {wide:?}"
        );
    }
}

#[test]
fn given_every_call_when_compared_with_the_core_then_bits_and_notes_agree() {
    for (name, _, x, _) in rows() {
        let u: Vec<f64> = x.iter().map(|v| 0.01 * v.abs()).collect();
        let a = call64(&name, &x, &u);
        let want = call_core(&name, &x, &u);
        let (v, s, warned) = want.unwrap_or((f64::NAN, f64::NAN, false));
        assert_eq!(a.code, 0, "{name}");
        assert_eq!(a.value.to_bits(), v.to_bits(), "{name}");
        assert_eq!(a.std_dev.to_bits(), s.to_bits(), "{name}");
        assert_eq!(a.note != 0, warned, "{name}");
    }
}

#[test]
fn given_equal_pressures_when_called_then_the_seam_rule_and_the_note_match_the_core() {
    let x = [0.1, 0.05, 2.0e5, 2.0e5, 1.4];
    let u = [0.0, 0.0, 100.0, 100.0, 0.0];
    let a = call64("nozzle_expansibility", &x, &u);
    let (v, s, warned) =
        call_core("nozzle_expansibility", &x, &u).unwrap_or((f64::NAN, f64::NAN, false));
    assert_eq!(a.code, 0, "{a:?}");
    assert_eq!(a.value.to_bits(), v.to_bits());
    assert_eq!(a.std_dev.to_bits(), s.to_bits());
    assert_eq!(a.note != 0, warned);
    assert!(near(a.value, 1.0, 1e-12));
    let xo = [0.1, 0.05, 2.0e5, 2.0e5, 1.4];
    let o = call64("orifice_expansibility", &xo, &u);
    let (ov, _, ow) =
        call_core("orifice_expansibility", &xo, &u).unwrap_or((f64::NAN, f64::NAN, false));
    assert_eq!(o.code, 0, "{o:?}");
    assert_eq!(o.value.to_bits(), ov.to_bits());
    assert_eq!(o.note != 0, ow);
    assert!(near(o.value, 1.0, 1e-12));
}

#[test]
fn given_an_input_near_its_limit_when_called_then_the_note_matches_the_core() {
    let x = [0.1, 0.05];
    let u = [0.0, 0.03];
    let a = call64("venturi_nozzle_coefficient", &x, &u);
    let (_, _, warned) =
        call_core("venturi_nozzle_coefficient", &x, &u).unwrap_or((0.0, 0.0, false));
    assert_eq!(a.code, 0, "{a:?}");
    assert!(warned);
    assert_eq!(a.note, 1 + 256 * 2, "{a:?}");
    let far = call64("venturi_nozzle_coefficient", &x, &[0.0, 0.0001]);
    assert_eq!((far.code, far.note), (0, 0));
}

#[test]
fn given_an_invalid_input_when_called_then_the_error_is_returned_and_the_output_kept() {
    for (name, _, x, _) in rows() {
        let mut bad = x.clone();
        bad[0] = -1.0;
        let zero = vec![0.0; x.len()];
        for r in [call64(&name, &bad, &zero), call32(&name, &bad, &zero)] {
            assert_ne!(r.code, 0, "{name}");
            assert_eq!(r.note, -9, "{name}");
            assert_eq!(r.value.to_bits(), SENTINEL.to_bits(), "{name}");
        }
        let mut nan = zero.clone();
        nan[x.len() - 1] = f64::NAN;
        let r = call64(&name, &x, &nan);
        assert_ne!(r.code, 0, "{name}");
        assert_eq!(r.value.to_bits(), SENTINEL.to_bits(), "{name}");
    }
}
