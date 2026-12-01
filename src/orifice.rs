//! The square-edged orifice plate of ISO 5167-2: the discharge coefficient
//! (Reader-Harris/Gallagher equation), the expansibility factor, the pressure loss and the
//! loss coefficient.
//!
//! Status: planned. Row `ORIFICE-PLATE-ISO-5167-2` writes this module and its test file
//! `tests/orifice.rs`, and sets `status: implemented` in the spec file named below. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). SI units: `d` (pipe) and `d_o` (orifice) in
//! m, `re_d` the Reynolds number of the pipe, pressures in Pa, `kappa` the isentropic
//! exponent, `c` a discharge coefficient.
//!
//! ```text
//! pub fn orifice_coefficient<T: Float>(d: T, d_o: T, re_d: T, taps: Taps) -> Result<T, Error>
//! pub fn orifice_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error>
//! pub fn orifice_pressure_loss<T: Float>(d: T, d_o: T, c: T, dp: T) -> Result<T, Error>
//! pub fn orifice_loss_coefficient<T: Float>(d: T, d_o: T, c: T) -> Result<T, Error>
//! ```
//!
//! `Taps` is `crate::meter::Taps` (`Corner`, `Flange`, `DAndHalfD`).
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/orifice.yaml` | the four functions above | `values.tsv orifice_coefficient` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d_o", d_o, "d", d)` (each finite and `> 0`, `d_o <= d`);
//! `orifice_coefficient` also needs `d_o < d` (else `InvalidInput` `d_o`); `re_d`, `p1`,
//! `p2`, `kappa`, `c` finite and `> 0`; `p2 <= p1` (else `InvalidInput` `p2`); `dp` finite
//! and `>= 0`. A result that is not finite is `Error::NoValue`. The stated ranges of ISO
//! 5167-2 are documented, not checked (design point G4).
//!
//! Method (design point G8 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = d_o / d`,
//! `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)`, `b2 = b * b`, `b4 = b2 * b2`,
//! `b8 = b4 * b4`. Constants are `T::from_f64` of the decimal literals.
//!
//! ```text
//! orifice_coefficient (the terms added in this order):
//!   Corner: L1 = L2 = 0;  DAndHalfD: L1 = 1, L2 = 0.47;  Flange: L1 = L2 = 0.0254 / d
//!   a  = (19000 b / re_d)^0.8
//!   C  = 0.5961 + 0.0261 b2 - 0.216 b8
//!      + 0.000521 (1e6 b / re_d)^0.7
//!      + (0.0188 + 0.0063 a) b^3.5 (1e6 / re_d)^0.3
//!      + (0.043 + 0.080 exp(-10 L1) - 0.123 exp(-7 L1)) (1 - 0.11 a) b4 / om_4
//!      - 0.031 (m2 - 0.8 m2^1.1) b^1.3,       m2 = 2 L2 / om_1  (om_1 = Ratio::one_minus)
//!      + (d < 0.07112 only) 0.011 (0.75 - b) (2.8 - d / 0.0254)
//!   (all powers with a non-integer exponent by powf; powf(0, 1.1) = 0)
//! orifice_expansibility:  u = (p1 - p2) / p1;  w = -exp_m1(ln_1p(-u) / kappa)  (= 1 - (p2/p1)^(1/kappa))
//!   eps = 1 - (0.351 + 0.256 b4 + 0.93 b8) w
//! orifice_pressure_loss:  cb = c b2;  q = sqrt(om_4 + cb * cb)   (= sqrt(1 - b^4 (1 - c^2)))
//!   loss = om_4 / ((q + cb) (q + cb)) * dp       (= (q - cb) / (q + cb) dp, no cancellation)
//! orifice_loss_coefficient:  g = om_4 / ((q + cb) cb);  K = g * g   (= (q / cb - 1)^2)
//! ```
//!
//! `orifice_loss_coefficient` is referred to the velocity in the pipe `d`.
