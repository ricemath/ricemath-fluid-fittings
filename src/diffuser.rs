//! The conical diffuser (gradual expansion) from the diameter `d1` to the larger diameter
//! `d2`.
//!
//! Status: planned. Row `CONICAL-DIFFUSER` writes this module and its test file
//! `tests/diffuser.rs`, and sets `status: implemented` in the spec file named below. Nothing
//! else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `K` is referred to the velocity in the small
//! diameter `d1`. The angle is in degrees (the full cone angle); lengths in any one unit;
//! `fd` is the Darcy friction factor that the caller gives.
//!
//! ```text
//! pub fn diffuser_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/diffuser.yaml` | `diffuser_conical` | `values.tsv diffuser_conical` |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d1", d1, "d2", d2)` (each finite and `> 0`, `d1 <= d2`); `angle`
//! finite and `0 < angle <= 180`; `fd` finite and `>= 0`. A result that is not finite is
//! `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = beta = d1 / d2`,
//! `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)` (no cancellation near `b = 1`; the
//! fixtures have rows with `1 - b = 2^-20` and `2^-40`). `e = om_2 * om_2` (`= (1 - b^2)^2`).
//! `h = angle * pi / 360`; `fr = fd om_4 / (8 sin(h))`. Constants are `T::from_f64` of the
//! decimal literals; the branch tests use `angle` and `b` as given.
//!
//! ```text
//! angle <= 20:            K = 8.30 tan(h)^1.75 e + fr                                  (powf)
//! 20 < angle <= 60:       g = 1.366 sqrt(sin((angle - 15) * pi / 90)) - 0.170
//!                         b < 0.5: g = g - 3.28 (0.0625 - b^4) sqrt((angle - 20) / 40)
//!                         K = g e + fr
//! angle > 60, b < 0.5:    K = (1.205 - 3.28 (0.0625 - b^4) - 12.8 b^6 sqrt((angle - 60) / 120)) e
//! angle > 60, b >= 0.5:   K = (1.205 - 0.20 sqrt((angle - 60) / 120)) e
//! ```
//!
//! Above 60 degrees the friction term is not part of the correlation.
