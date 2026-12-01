//! Pipe bends: the smooth (rounded) bend and the miter bend.
//!
//! Status: planned. Row `BENDS-ROUNDED-AND-MITER` writes this module and its test file
//! `tests/bend.rs`, and sets `status: implemented` in the spec file named below. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Each `K` is referred to the velocity in the
//! pipe. Angles are in degrees (the bend angle); lengths in any one unit; `fd` is the Darcy
//! friction factor that the caller gives.
//!
//! ```text
//! pub fn bend_rounded<T: Float>(d: T, rc: T, angle: T, fd: T) -> Result<T, Error>
//! pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/bend.yaml` | `bend_rounded`, `bend_miter` | `values.tsv bend_rounded`, `values.tsv bend_miter` |
//!
//! Input rules (checked first, in the order of the signature): `d` and `rc` finite and
//! `> 0` (`crate::error::check_positive`); `angle` finite and `0 < angle <= 180`; `fd` finite
//! and `>= 0`. A result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals.
//!
//! ```text
//! bend_rounded:  r = rc / d;  a = angle * pi / 180;  s = sin(a / 2)
//!     K = fd a r + (0.10 + 2.4 fd) s + 6.6 fd (sqrt(s) + s) / r^(angle / 45)   (powf)
//!     (the exponent 4 a / pi is computed as angle / 45)
//! bend_miter:    s = sin(angle * pi / 360);  K = 0.42 s + 2.56 s^3   (s^3 = s * s * s)
//! ```
