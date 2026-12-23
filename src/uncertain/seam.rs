//! Seams (places where a formula changes) for the `_u` functions.
//!
//! A seam is a comparison `q > c` of the plain function. Within 2 standard deviations of `q`
//! from `c`, every combination of sides is evaluated with the full gradient of its side. The
//! step `s` of the value across the seam is measured at the seam point. A corner (`s` at most
//! 0.01 `u`) gives `std_dev = u + s` with the gradient of the side that gives `u`, scaled by
//! `(u + s) / u`, and a warning. A jump, or a side with no finite slope, makes the output
//! unavailable.

use core::cell::Cell;

use crate::error::Error;
use crate::float::Float;
use crate::uncertain::dual::Dual;
use crate::uncertain::{
    Limit, Propagated, Uncertain, UncertainError, Unavailable, Warning, WarningKind, finish,
};

/// One comparison `q(x) > c` of a plain function.
#[derive(Clone, Copy)]
pub(crate) struct Seam<const N: usize> {
    /// The name of the input that the warning names.
    pub name: &'static str,
    /// The deciding quantity with its gradient.
    pub q: fn(&[Dual<N>; N]) -> Dual<N>,
    /// The threshold.
    pub c: f64,
    /// Moves a point onto the seam.
    pub project: fn(&[f64; N]) -> [f64; N],
}

/// The formula of the branches that the mask selects (bit `k` set: `q_k > c_k`).
pub(crate) type Eval<const N: usize> = fn(&[f64; N], u8) -> Dual<N>;

#[derive(Clone, Copy)]
enum Outcome {
    Plain,
    Corner(&'static str),
    Jump,
}

/// The standard deviation of the linear form with gradient `g`.
fn std_of<const N: usize>(g: &[f64; N], u: &[f64; N], corr: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0;
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            let r = match corr {
                Some(m) => m.get(i).and_then(|c| c.get(j)).copied().unwrap_or(0.0),
                None => f64::from(u8::from(i == j)),
            };
            var += gi * gj * ui * uj * r;
        }
    }
    libm::sqrt(var.max(0.0))
}

fn scaled<const N: usize>(g: &[f64; N], f: f64) -> [f64; N] {
    let mut out = *g;
    for s in &mut out {
        *s *= f;
    }
    out
}

fn gradient<const N: usize>(
    x: &[f64; N],
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    seams: &[Seam<N>],
    eval: Eval<N>,
) -> ([f64; N], Outcome) {
    let vars = Dual::vars(x);
    let mut mask0 = 0_u8;
    let mut near = 0_u8;
    let mut first = "";
    for (k, s) in seams.iter().enumerate() {
        let q = (s.q)(&vars);
        if q.v > s.c {
            mask0 |= 1 << k;
        }
        let sd = std_of(&q.d, u, corr);
        if sd > 0.0 && (q.v - s.c).abs() <= 2.0 * sd {
            near |= 1 << k;
            if first.is_empty() {
                first = s.name;
            }
        }
    }
    let nominal = eval(x, mask0);
    if near == 0 {
        return (nominal.d, Outcome::Plain);
    }
    let mut best = (-1.0_f64, nominal);
    let mut differs = false;
    for sub in 0..=near {
        if sub & !near != 0 {
            continue;
        }
        let cand = eval(x, (mask0 & !near) | sub);
        if !cand.is_finite() {
            return ([0.0; N], Outcome::Jump);
        }
        differs |= cand != nominal;
        let uc = std_of(&cand.d, u, corr);
        if uc > best.0 {
            best = (uc, cand);
        }
    }
    if !differs {
        return (nominal.d, Outcome::Plain);
    }
    let mut step = 0.0_f64;
    for (k, s) in seams.iter().enumerate() {
        if near & (1 << k) == 0 {
            continue;
        }
        let xs = (s.project)(x);
        let base = mask0 & !(1 << k);
        let (a, b) = (eval(&xs, base), eval(&xs, base | (1 << k)));
        if !(a.v.is_finite() && b.v.is_finite()) {
            return ([0.0; N], Outcome::Jump);
        }
        step = step.max((a.v - b.v).abs());
    }
    let uu = best.0;
    if step <= 0.01 * uu || (step == 0.0 && uu == 0.0) {
        let f = if uu > 0.0 { (uu + step) / uu } else { 1.0 };
        (scaled(&best.1.d, f), Outcome::Corner(first))
    } else {
        ([0.0; N], Outcome::Jump)
    }
}

/// `finish` with the seam rules.
pub(crate) fn finish_seams<T: Float, const N: usize>(
    plain: Result<T, Error>,
    values: &[T; N],
    std_devs: &[T; N],
    corr: Option<&[[f64; N]; N]>,
    limits: &[Limit; N],
    seams: &[Seam<N>],
    eval: Eval<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let outcome = Cell::new(Outcome::Plain);
    let result = finish(plain, values, std_devs, corr, limits, |x| {
        let mut u = [0.0_f64; N];
        for (dst, s) in u.iter_mut().zip(std_devs) {
            *dst = s.to_f64();
        }
        let (g, o) = gradient(x, &u, corr, seams, eval);
        outcome.set(o);
        g
    });
    let mut p = result?;
    match outcome.get() {
        Outcome::Plain => {}
        Outcome::Corner(name) => {
            if p.output.warning.is_none() {
                p.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
            }
        }
        Outcome::Jump => {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the formula changes within 2 standard deviations of the nominal point",
            }));
        }
    }
    Ok(p)
}

/// The `_u` result of a `_propagate` result. All inputs exact and no slope: the plain value
/// with `std_dev` 0.
pub(crate) fn output<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
    plain: impl FnOnce() -> Result<T, Error>,
    std_devs: &[T; N],
) -> Result<Uncertain<T>, UncertainError> {
    match r {
        Ok(p) => Ok(p.output),
        Err(UncertainError::Unavailable(_)) if std_devs.iter().all(|s| *s == T::ZERO) => {
            Ok(Uncertain {
                value: plain()?,
                std_dev: T::ZERO,
                warning: None,
            })
        }
        Err(e) => Err(e),
    }
}
