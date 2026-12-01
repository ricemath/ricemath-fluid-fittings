//! Pipe entrances (from a large reservoir into a pipe) and the pipe exit.
//!
//! Status: planned. Row `ENTRANCES-AND-EXIT` writes this module and its test file
//! `tests/entrance.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Each `K` is referred to the velocity in the
//! pipe. Angles are in degrees; lengths in any one unit.
//!
//! ```text
//! #[must_use] pub fn entrance_sharp<T: Float>() -> T
//! pub fn entrance_rounded<T: Float>(d: T, rc: T) -> Result<T, Error>
//! pub fn entrance_angled<T: Float>(angle: T) -> Result<T, Error>
//! pub fn entrance_beveled<T: Float>(d: T, l: T, angle: T) -> Result<T, Error>
//! pub fn entrance_distance<T: Float>(d: T, t: T) -> Result<T, Error>
//! #[must_use] pub fn exit_normal<T: Float>() -> T
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/entrance.yaml` | the six functions above | `values.tsv entrance_rounded` and the other names |
//!
//! Input rules (checked first, in the order of the signature; `crate::error::check_positive`
//! and `check_non_negative`, else an `Error::InvalidInput` with the name of the argument):
//! `d` finite and `> 0`; `rc`, `l`, `t` finite and `>= 0`; `entrance_angled`: `angle` finite,
//! `0 < angle <= 90`; `entrance_beveled`: `angle` finite, `0 <= angle <= 90`. A result that is
//! not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals.
//!
//! ```text
//! entrance_sharp = 0.57;   exit_normal = 1.0
//! entrance_rounded: r = rc / d;  r > 1: 0.03;  else
//!     s  = 0.30 (1 - r) / (1 + sqrt(r)) + 0.70 (1 - r)      (= 1 - 0.30 sqrt(r) - 0.70 r)
//!     l1 = 0.622 s^4  (s2 = s * s, l1 = 0.622 * (s2 * s2));   lam = 1 + l1
//!     K  = 0.0696 (1 - 0.569 r) lam^2 + l1^2
//! entrance_angled: c = cos(angle * pi / 180);  K = 0.57 + c (0.30 + 0.20 c)
//! entrance_beveled: x = l / d;  a = angle / 90;  cb = (1 - a) a^(1 / (1 + x))  (powf)
//!     l1 = 0.622 (1 - 1.5 cb x^((1 - x^0.25) / 2))  (powf; x = 0 gives x^(1/2) = 0)
//!     K  = 0.0696 (1 - cb x) (1 + l1)^2 + l1^2
//! entrance_distance: r = t / d;  r > 0.05: 0.57;  else K = 1.12 + r (-22 + r (216 + 80 r))
//! ```
//!
//! The branch tests use the computed ratio (`r > 1`, `r > 0.05`). `entrance_rounded` with
//! `rc = 0` and `entrance_beveled` with `l = 0` give the sharp-edged value 0.5700 (to four
//! digits; the correlations are not exactly continuous there).
