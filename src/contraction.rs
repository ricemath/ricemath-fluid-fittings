//! Contractions: sudden (sharp-edged), rounded and conical, from the diameter `d1` to the
//! smaller diameter `d2`.
//!
//! Status: planned. Row `CONTRACTIONS-SUDDEN-ROUNDED-CONICAL` writes this module and its
//! test file `tests/contraction.rs`, and sets `status: implemented` in the spec file named
//! below. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Each `K` is referred to the velocity in the
//! small diameter `d2`. Angles are in degrees (the full cone angle); lengths in any one unit;
//! `fd` is the Darcy friction factor that the caller gives.
//!
//! ```text
//! pub fn contraction_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error>
//! pub fn contraction_rounded<T: Float>(d1: T, d2: T, rc: T) -> Result<T, Error>
//! pub fn contraction_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/contraction.yaml` | the three functions above | `values.tsv contraction_sudden` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d2", d2, "d1", d1)` (each finite and `> 0`, `d2 <= d1`; the error
//! names `d2` when `d2 > d1`); `rc` finite, `>= 0` and `rc / d2 <= 1` (else
//! `InvalidInput` `rc`); `angle` finite and `0 < angle <= 180`; `fd` finite and `>= 0`. A
//! result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = beta = d2 / d1`
//! and `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)` (no cancellation near `b = 1`: the
//! fixtures have rows with `1 - b = 2^-20` and `2^-40`, where `K` goes to 0 and a form
//! `1.0 - b * b` fails). Constants are `T::from_f64` of the decimal literals.
//!
//! ```text
//! m  = 0.215 om_2 + 0.785 om_5               (= 1 - 0.215 b^2 - 0.785 b^5)
//! contraction_sudden:   l1 = 0.622 m;  K = 0.0696 om_5 (1 + l1)^2 + l1^2
//! contraction_rounded:  r = rc / d2;  q = (1 - r) / (1 + sqrt(r))    (= 1 - sqrt(r))
//!     s  = 0.30 q + 0.70 (1 - r);  s2 = s * s;  l1 = 0.622 (s2 * s2) m
//!     w  = (1 - b) + b q                     (= 1 - sqrt(r) b; 1 - b from Ratio::one_minus)
//!     K  = 0.0696 (1 - 0.569 r) w om_5 (1 + l1)^2 + l1^2
//! contraction_conical:  h = angle * pi / 360;  sh = sin(h)
//!     l1 = 0.622 (angle / 180)^0.8 m   (powf)
//!     K  = 0.0696 sh om_5 (1 + l1)^2 + l1^2 + fd om_4 / (8 sh)
//! ```
//!
//! `contraction_sudden` with a very small `b` tends to the sharp entrance (0.570).
