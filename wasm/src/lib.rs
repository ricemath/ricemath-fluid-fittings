//! A WebAssembly module over `ricemath-fluid-fittings` with a plain C ABI and no import. The host
//! writes the argument list (`f64`) into module memory, calls one numbered export and reads the
//! result list (`f64`) and a status. The module has no formula of its own: `call` runs the core
//! function with the argument order of its test closure. The state is one thread-local record.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{
    Error, Float, basis, bend, contraction, diffuser, entrance, expansion, flow, nozzle, orifice,
    valve,
};
use ricemath_fluid_fittings_capi::{self as capi, RmFluidfittingsErrorDetail as Detail};

/// Status of a call with a wrong argument count, an unknown function number or a list that is too long.
pub const RM_FLUIDFITTINGS_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions; the index is the function number. Numbers 0 to 31 follow the export
/// lines of the C library; numbers 32 to 37 are the functions that the C library does not export.
pub const FUNCTION_NAMES: [&CStr; 38] = [
    c"cv_to_kv",
    c"kv_to_cv",
    c"k_to_kv",
    c"kv_to_k",
    c"k_to_cv",
    c"cv_to_k",
    c"change_k_basis",
    c"pressure_drop",
    c"k_from_pressure_drop",
    c"expansion_sudden",
    c"entrance_sharp",
    c"exit_normal",
    c"entrance_rounded",
    c"entrance_angled",
    c"entrance_beveled",
    c"entrance_distance",
    c"contraction_sudden",
    c"contraction_rounded",
    c"contraction_conical",
    c"diffuser_conical",
    c"bend_rounded",
    c"bend_miter",
    c"orifice_expansibility",
    c"orifice_pressure_loss",
    c"orifice_loss_coefficient",
    c"isa_1932_nozzle_coefficient",
    c"long_radius_nozzle_coefficient",
    c"venturi_nozzle_coefficient",
    c"nozzle_expansibility",
    c"orifice_coefficient",
    c"mass_flow",
    c"differential_pressure",
    c"contraction_beveled",
    c"diffuser_curved",
    c"diffuser_pipe_reducer",
    c"entrance_beveled_orifice",
    c"orifice_quarter_circle_coefficient",
    c"orifice_coefficient_from_loss",
];

/// Why a call gave no value.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call itself is wrong (status 100); the text says why.
    BadCall(&'static str),
    /// A core error, with its C library fault.
    Core(capi::Fault),
}

/// The code of an enum argument (meter or taps): the integer value, or -1 for any other value.
fn code_of(v: f64) -> i32 {
    (0..=5)
        .find(|k| v.to_bits() == f64::from(*k).to_bits())
        .unwrap_or(-1)
}

/// Converts the list to `T`, runs `f` and appends the result.
fn one<T: Float, const N: usize>(
    args: &[f64],
    names: [&str; N],
    out: &mut Vec<f64>,
    f: impl FnOnce([T; N]) -> Result<T, Error>,
) -> Result<(), Fault> {
    if args.len() != N {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let a: [T; N] = core::array::from_fn(|i| T::from_f64(args.get(i).copied().unwrap_or(0.0)));
    match f(a) {
        Ok(v) => {
            out.push(v.to_f64());
            Ok(())
        }
        Err(e) => Err(Fault::Core(capi::fault_of(&e, &names))),
    }
}

/// Runs function number `function` with `args` as type `T` and appends the result values to `out`.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or more than `MAX_VALUES` values;
/// `Fault::Core` for a core error.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("the argument list is too long"));
    }
    match function {
        0 => one::<T, _>(args, ["cv"], out, |[a]| valve::cv_to_kv(a)),
        1 => one::<T, _>(args, ["kv"], out, |[a]| valve::kv_to_cv(a)),
        2 => one::<T, _>(args, ["k", "d"], out, |[a, b]| valve::k_to_kv(a, b)),
        3 => one::<T, _>(args, ["kv", "d"], out, |[a, b]| valve::kv_to_k(a, b)),
        4 => one::<T, _>(args, ["k", "d"], out, |[a, b]| valve::k_to_cv(a, b)),
        5 => one::<T, _>(args, ["cv", "d"], out, |[a, b]| valve::cv_to_k(a, b)),
        6 => one::<T, _>(args, ["k1", "d1", "d2"], out, |[a, b, c]| basis::change_k_basis(a, b, c)),
        7 => one::<T, _>(args, ["k", "rho", "v"], out, |[a, b, c]| basis::pressure_drop(a, b, c)),
        8 => one::<T, _>(args, ["dp", "rho", "v"], out, |[a, b, c]| basis::k_from_pressure_drop(a, b, c)),
        9 => one::<T, _>(args, ["d1", "d2"], out, |[a, b]| expansion::expansion_sudden(a, b)),
        10 => one::<T, _>(args, [], out, |[]| Ok(entrance::entrance_sharp())),
        11 => one::<T, _>(args, [], out, |[]| Ok(entrance::exit_normal())),
        12 => one::<T, _>(args, ["d", "rc"], out, |[a, b]| entrance::entrance_rounded(a, b)),
        13 => one::<T, _>(args, ["angle"], out, |[a]| entrance::entrance_angled(a)),
        14 => one::<T, _>(args, ["d", "l", "angle"], out, |[a, b, c]| entrance::entrance_beveled(a, b, c)),
        15 => one::<T, _>(args, ["d", "t"], out, |[a, b]| entrance::entrance_distance(a, b)),
        16 => one::<T, _>(args, ["d1", "d2"], out, |[a, b]| contraction::contraction_sudden(a, b)),
        17 => one::<T, _>(args, ["d1", "d2", "rc"], out, |[a, b, c]| contraction::contraction_rounded(a, b, c)),
        18 => one::<T, _>(args, ["d1", "d2", "angle", "fd"], out, |[a, b, c, d]| contraction::contraction_conical(a, b, c, d)),
        19 => one::<T, _>(args, ["d1", "d2", "angle", "fd"], out, |[a, b, c, d]| diffuser::diffuser_conical(a, b, c, d)),
        20 => one::<T, _>(args, ["d", "rc", "angle", "fd"], out, |[a, b, c, d]| bend::bend_rounded(a, b, c, d)),
        21 => one::<T, _>(args, ["angle"], out, |[a]| bend::bend_miter(a)),
        22 => one::<T, _>(args, ["d", "d_o", "p1", "p2", "kappa"], out, |[a, b, c, d, e]| orifice::orifice_expansibility(a, b, c, d, e)),
        23 => one::<T, _>(args, ["d", "d_o", "c", "dp"], out, |[a, b, c, d]| orifice::orifice_pressure_loss(a, b, c, d)),
        24 => one::<T, _>(args, ["d", "d_o", "c"], out, |[a, b, c]| orifice::orifice_loss_coefficient(a, b, c)),
        25 => one::<T, _>(args, ["d", "d_o", "re_d"], out, |[a, b, c]| nozzle::isa_1932_nozzle_coefficient(a, b, c)),
        26 => one::<T, _>(args, ["d", "d_o", "re_d"], out, |[a, b, c]| nozzle::long_radius_nozzle_coefficient(a, b, c)),
        27 => one::<T, _>(args, ["d", "d_o"], out, |[a, b]| nozzle::venturi_nozzle_coefficient(a, b)),
        28 => one::<T, _>(args, ["d", "d_o", "p1", "p2", "kappa"], out, |[a, b, c, d, e]| nozzle::nozzle_expansibility(a, b, c, d, e)),
        29 => one::<T, _>(args, ["d", "d_o", "re_d", "taps"], out, |[a, b, c, t]: [T; 4]| {
            capi::taps_of(code_of(t.to_f64())).and_then(|t| orifice::orifice_coefficient(a, b, c, t))
        }),
        30 => one::<T, _>(args, ["meter", "d", "d_o", "dp", "rho", "mu", "epsilon"], out, |[m, a, b, c, d, e, f]: [T; 7]| {
            capi::meter_of(code_of(m.to_f64())).and_then(|m| flow::mass_flow(m, a, b, c, d, e, f))
        }),
        31 => one::<T, _>(args, ["meter", "d", "d_o", "qm", "rho", "mu", "epsilon"], out, |[m, a, b, c, d, e, f]: [T; 7]| {
            capi::meter_of(code_of(m.to_f64())).and_then(|m| flow::differential_pressure(m, a, b, c, d, e, f))
        }),
        32 => one::<T, _>(args, ["d1", "d2", "l", "angle"], out, |[a, b, c, d]| contraction::contraction_beveled(a, b, c, d)),
        33 => one::<T, _>(args, ["d1", "d2", "l"], out, |[a, b, c]| diffuser::diffuser_curved(a, b, c)),
        34 => one::<T, _>(args, ["d1", "d2", "l", "fd1", "fd2"], out, |[a, b, c, d, e]| diffuser::diffuser_pipe_reducer(a, b, c, d, e)),
        35 => one::<T, _>(args, ["d", "d_o", "l", "angle"], out, |[a, b, c, d]| entrance::entrance_beveled_orifice(a, b, c, d)),
        36 => one::<T, _>(args, ["d", "d_o"], out, |[a, b]| orifice::orifice_quarter_circle_coefficient(a, b)),
        37 => one::<T, _>(args, ["d", "d_o", "k"], out, |[a, b, c]| orifice::orifice_coefficient_from_loss(a, b, c)),
        _ => Err(Fault::BadCall("unknown function number")),
    }
}

const ZERO_DETAIL: Detail = Detail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: Detail,
    rejected_args: bool,
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: ZERO_DETAIL, rejected_args: false })
    };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// An address in module memory, as `u32` (0 if it does not fit).
fn addr<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn detail_of(fault: &Fault) -> Detail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::BadCall(reason) => {
            let mut d = ZERO_DETAIL;
            d.code = RM_FLUIDFITTINGS_WASM_BAD_CALL;
            for (dst, b) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
                *dst = c_char::from_ne_bytes([b]);
            }
            d
        }
    }
}

fn execute<T: Float>(function: u32) -> i32 {
    with(|s| {
        s.result.clear();
        let result = if s.rejected_args {
            Err(Fault::BadCall("the argument list is too long"))
        } else {
            call::<T>(function, &s.args, &mut s.result)
        };
        match result {
            Ok(()) => {
                s.detail = ZERO_DETAIL;
                0
            }
            Err(f) => {
                s.result.clear();
                s.detail = detail_of(&f);
                s.detail.code
            }
        }
    })
}

/// Sets the argument list to `count` zeros and returns the address of its first value (0 if
/// `count` is above 16777216). The host writes the `f64` arguments there.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    with(|s| {
        s.args.clear();
        s.result.clear();
        s.rejected_args = n > MAX_VALUES;
        s.detail = ZERO_DETAIL;
        if s.rejected_args {
            s.detail = detail_of(&Fault::BadCall("the argument list is too long"));
            return 0;
        }
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}

/// Calls function number `function` with the argument list as `f64`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_call(function: u32) -> i32 {
    execute::<f64>(function)
}

/// Like `rm_fluidfittings_wasm_call`, with each argument rounded to `f32` and the core in `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_call_f32(function: u32) -> i32 {
    execute::<f32>(function)
}

/// Address of the result list of the last call (`f64` values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_result_ptr() -> u32 {
    with(|s| addr(s.result.as_ptr()))
}

/// Number of values in the result list of the last call (0 after an error).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_result_len() -> u32 {
    with(|s| u32::try_from(s.result.len()).unwrap_or(0))
}

/// Address of the detail record of the last call (the C library struct `RmFluidfittingsErrorDetail`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_error_ptr() -> u32 {
    with(|s| addr(&raw const s.detail))
}

/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the zero-ended name of a function (0 for an unknown number).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_function_name(function: u32) -> u32 {
    let i = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(i).map_or(0, |n| addr(n.as_ptr()))
}

/// Address of the zero-ended name of the kind of a status (`status & 255`): `ok`,
/// `invalid_input`, `no_value`, `no_convergence`, `bad_call` or `unknown_error`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_status_name(status: i32) -> u32 {
    let name = match status & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        RM_FLUIDFITTINGS_WASM_BAD_CALL => c"bad_call",
        _ => c"unknown_error",
    };
    addr(name.as_ptr())
}

/// Address of the zero-ended version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_wasm_version() -> u32 {
    static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    addr(VERSION.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run<T: Float>(f: u32, a: &[f64]) -> Result<Vec<f64>, Fault> {
        let mut out = Vec::new();
        call::<T>(f, a, &mut out).map(|()| out)
    }

    /// One valid call: the bits of `call` equal the bits of the core, as f64 and as f32.
    macro_rules! bits {
        ($n:ident, $f:expr, $($core:ident)::+, [$($x:expr),*]) => {
            #[test]
            fn $n() {
            let got = run::<f64>($f, &[$($x),*]).unwrap();
            assert_eq!(got.len(), 1);
            assert_eq!(got[0].to_bits(), $($core)::+::<f64>($($x),*).unwrap().to_bits());
            let got = run::<f32>($f, &[$($x),*]).unwrap();
            let want = $($core)::+::<f32>($(Float::from_f64($x)),*).unwrap();
            assert_eq!(got[0].to_bits(), want.to_f64().to_bits());
            }
        };
    }

    bits!(f0, 0, valve::cv_to_kv, [10.0]);
    bits!(f1, 1, valve::kv_to_cv, [8.0]);
    bits!(f2, 2, valve::k_to_kv, [0.5, 0.1]);
    bits!(f3, 3, valve::kv_to_k, [8.0, 0.1]);
    bits!(f4, 4, valve::k_to_cv, [0.5, 0.1]);
    bits!(f5, 5, valve::cv_to_k, [10.0, 0.1]);
    bits!(f6, 6, basis::change_k_basis, [0.5, 0.1, 0.05]);
    bits!(f7, 7, basis::pressure_drop, [0.5, 998.0, 2.0]);
    bits!(f8, 8, basis::k_from_pressure_drop, [1000.0, 998.0, 2.0]);
    bits!(f9, 9, expansion::expansion_sudden, [0.05, 0.1]);
    bits!(f12, 12, entrance::entrance_rounded, [0.1, 0.02]);
    bits!(f13, 13, entrance::entrance_angled, [30.0]);
    bits!(f14, 14, entrance::entrance_beveled, [0.1, 0.01, 30.0]);
    bits!(f15, 15, entrance::entrance_distance, [0.1, 0.001]);
    bits!(f16, 16, contraction::contraction_sudden, [0.1, 0.05]);
    bits!(f17, 17, contraction::contraction_rounded, [0.1, 0.05, 0.02]);
    bits!(
        f18,
        18,
        contraction::contraction_conical,
        [0.1, 0.05, 30.0, 0.02]
    );
    bits!(f19, 19, diffuser::diffuser_conical, [0.05, 0.1, 30.0, 0.02]);
    bits!(f20, 20, bend::bend_rounded, [0.1, 0.02, 30.0, 0.02]);
    bits!(f21, 21, bend::bend_miter, [30.0]);
    bits!(
        f22,
        22,
        orifice::orifice_expansibility,
        [0.1, 0.05, 2e5, 1.9e5, 1.4]
    );
    bits!(
        f23,
        23,
        orifice::orifice_pressure_loss,
        [0.1, 0.05, 0.6, 1000.0]
    );
    bits!(f24, 24, orifice::orifice_loss_coefficient, [0.1, 0.05, 0.6]);
    bits!(
        f25,
        25,
        nozzle::isa_1932_nozzle_coefficient,
        [0.1, 0.05, 1e5]
    );
    bits!(
        f26,
        26,
        nozzle::long_radius_nozzle_coefficient,
        [0.1, 0.05, 1e5]
    );
    bits!(f27, 27, nozzle::venturi_nozzle_coefficient, [0.1, 0.05]);
    bits!(
        f28,
        28,
        nozzle::nozzle_expansibility,
        [0.1, 0.05, 2e5, 1.9e5, 1.4]
    );
    bits!(
        f32,
        32,
        contraction::contraction_beveled,
        [0.1, 0.05, 0.02, 30.0]
    );
    bits!(f33, 33, diffuser::diffuser_curved, [0.05, 0.1, 0.1]);
    bits!(
        f34,
        34,
        diffuser::diffuser_pipe_reducer,
        [0.05, 0.1, 0.1, 0.02, 0.02]
    );
    bits!(
        f35,
        35,
        entrance::entrance_beveled_orifice,
        [0.1, 0.05, 0.01, 30.0]
    );
    bits!(
        f36,
        36,
        orifice::orifice_quarter_circle_coefficient,
        [0.1, 0.05]
    );
    bits!(
        f37,
        37,
        orifice::orifice_coefficient_from_loss,
        [0.1, 0.05, 0.6]
    );

    fn enum_and_constant_bits<T: Float>() {
        for (f, want) in [
            (10, entrance::entrance_sharp::<T>()),
            (11, entrance::exit_normal::<T>()),
        ] {
            assert_eq!(
                run::<T>(f, &[]).unwrap()[0].to_bits(),
                want.to_f64().to_bits()
            );
        }
        for t in 0..3 {
            let want = orifice::orifice_coefficient::<T>(
                T::from_f64(0.1),
                T::from_f64(0.05),
                T::from_f64(1e5),
                capi::taps_of(t).unwrap(),
            )
            .unwrap();
            assert_eq!(
                run::<T>(29, &[0.1, 0.05, 1e5, f64::from(t)]).unwrap()[0].to_bits(),
                want.to_f64().to_bits()
            );
        }
        for m in 0..6 {
            let me = capi::meter_of(m).unwrap();
            let a = [0.1, 0.05, 100.0, 998.0, 1e-3, 1.0].map(T::from_f64);
            let [d, d_o, dp, rho, mu, epsilon] = a;
            let want = flow::mass_flow(me, d, d_o, dp, rho, mu, epsilon).unwrap();
            assert_eq!(
                run::<T>(30, &[f64::from(m), 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0]).unwrap()[0]
                    .to_bits(),
                want.to_f64().to_bits()
            );
            let want = flow::differential_pressure(me, d, d_o, T::from_f64(0.8), rho, mu, epsilon)
                .unwrap();
            assert_eq!(
                run::<T>(31, &[f64::from(m), 0.1, 0.05, 0.8, 998.0, 1e-3, 1.0]).unwrap()[0]
                    .to_bits(),
                want.to_f64().to_bits()
            );
        }
    }

    #[test]
    fn enums_and_constants_give_core_bits_in_both_precisions() {
        enum_and_constant_bits::<f64>();
        enum_and_constant_bits::<f32>();
    }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        let cases: [(u32, &[f64], i32, &str); 11] = [
            (2, &[-1.0, 0.1], 257, "k"),
            (7, &[0.5, 998.0, f64::NAN], 769, "v"),
            (9, &[-1.0, 0.1], 257, "d1"),
            (12, &[-1.0, 0.02], 257, "d"),
            (16, &[-1.0, 0.05], 257, "d1"),
            (19, &[-1.0, 0.1, 30.0, 0.02], 257, "d1"),
            (20, &[-1.0, 0.02, 30.0, 0.02], 257, "d"),
            (25, &[-1.0, 0.05, 1e5], 257, "d"),
            (29, &[0.1, 0.05, 1e5, 3.0], 1025, "taps"),
            (
                30,
                &[0.0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.5],
                1793,
                "epsilon",
            ),
            (30, &[9.0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0], 257, "meter"),
        ];
        for (f, a, code, field) in cases {
            with(|s| {
                s.args = a.to_vec();
                s.rejected_args = false;
            });
            assert_eq!(rm_fluidfittings_wasm_call(f), code);
            assert_eq!(rm_fluidfittings_wasm_call_f32(f), code);
            assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
            let d = with(|s| s.detail);
            assert_eq!(d.code, code);
            let bytes = d.field.map(|c| c.to_ne_bytes()[0]);
            let name = CStr::from_bytes_until_nul(&bytes).unwrap();
            assert_eq!(name.to_str().unwrap(), field);
        }
    }

    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        let counts: [usize; 38] = [
            1, 1, 2, 2, 2, 2, 3, 3, 3, 2, 0, 0, 2, 1, 3, 2, 2, 3, 4, 4, 4, 1, 5, 4, 3, 3, 3, 2, 5,
            4, 7, 7, 4, 3, 5, 4, 2, 3,
        ];
        for (f, count) in counts.into_iter().enumerate() {
            for n in [count.saturating_sub(1), count + 1] {
                if n == count {
                    continue;
                }
                with(|s| {
                    s.args = vec![1.0; n];
                    s.result = vec![42.0];
                });
                let f = u32::try_from(f).unwrap();
                assert_eq!(rm_fluidfittings_wasm_call(f), 100);
                assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
                assert_eq!(rm_fluidfittings_wasm_call_f32(f), 100);
                assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
            }
        }
        for f in [38, u32::MAX] {
            with(|s| {
                s.args.clear();
                s.result = vec![42.0];
            });
            assert_eq!(rm_fluidfittings_wasm_call(f), 100);
            assert_eq!(rm_fluidfittings_wasm_call_f32(f), 100);
            assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
        }
        with(|s| s.args = vec![1.0; MAX_VALUES + 1]);
        assert_eq!(rm_fluidfittings_wasm_call(10), 100);
        assert_eq!(rm_fluidfittings_wasm_call_f32(10), 100);
        assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
    }

    #[test]
    fn oversized_args_cannot_reuse_a_previous_call() {
        rm_fluidfittings_wasm_args(0);
        assert_eq!(rm_fluidfittings_wasm_call(10), 0);
        assert_eq!(rm_fluidfittings_wasm_result_len(), 1);
        assert_eq!(rm_fluidfittings_wasm_args(16_777_217), 0);
        assert_eq!(rm_fluidfittings_wasm_result_len(), 0);
        assert_eq!(rm_fluidfittings_wasm_call(10), 100);
        assert_eq!(rm_fluidfittings_wasm_call_f32(11), 100);
        with(|s| assert_eq!(s.detail.code, 100));
        rm_fluidfittings_wasm_args(0);
        assert_eq!(rm_fluidfittings_wasm_call(11), 0);
        with(|s| assert_eq!(s.detail, ZERO_DETAIL));
    }

    #[test]
    fn function_names_count_the_c_exports_and_more() {
        assert_eq!(rm_fluidfittings_wasm_function_count(), 38);
        // Only the original C exports constrain numbering; later C additions are outside this row.
        let names: Vec<_> = include_str!("../../capi/src/lib.rs")
            .lines()
            .filter(|line| {
                [
                    "f0!(", "f1!(", "f2!(", "f3!(", "f4!(", "f5!(", "taps!(", "meter!(",
                ]
                .iter()
                .any(|prefix| line.starts_with(prefix))
            })
            .filter_map(|line| line.split("\", ").nth(1))
            .filter_map(|tail| tail.split(',').next())
            .map(str::trim)
            .filter(|name| {
                FUNCTION_NAMES
                    .iter()
                    .take(32)
                    .any(|n| *name == format!("rm_fluidfittings_{}", n.to_str().unwrap()))
            })
            .collect();
        assert_eq!(names.len() + 6, FUNCTION_NAMES.len());
        for (name, expected) in names.iter().zip(FUNCTION_NAMES) {
            assert_eq!(
                *name,
                format!("rm_fluidfittings_{}", expected.to_str().unwrap())
            );
        }
        assert_eq!(rm_fluidfittings_wasm_function_name(38), 0);
    }
}
