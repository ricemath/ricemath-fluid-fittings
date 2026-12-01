//! The nozzles of ISO 5167-3: the discharge coefficients of the ISA 1932 nozzle, the long
//! radius nozzle and the venturi nozzle, and the expansibility factor of a nozzle.
//!
//! Status: implemented. Row `NOZZLES-ISO-5167-3` writes this module and its test file
//! `tests/nozzle.rs`, and sets `status: implemented` in the spec file named below. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `d` (pipe) and `d_o` (throat) in one length
//! unit, `re_d` the Reynolds number of the pipe, pressures in Pa, `kappa` the isentropic
//! exponent.
//!
//! ```text
//! pub fn isa_1932_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error>
//! pub fn long_radius_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error>
//! pub fn venturi_nozzle_coefficient<T: Float>(d: T, d_o: T) -> Result<T, Error>
//! pub fn nozzle_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/nozzle.yaml` | the four functions above | `values.tsv isa_1932_nozzle_coefficient` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d_o", d_o, "d", d)` (each finite and `> 0`, `d_o <= d`); every
//! function also needs `d_o < d` (else `InvalidInput` `d_o`); `re_d`, `p1`, `p2`
//! finite and `> 0`; `p2 <= p1` (else `InvalidInput` `p2`); `kappa` finite and `> 1`. A
//! result that is not finite is `Error::NoValue`. The stated ranges of ISO 5167-3 are
//! documented, not checked (design point G4).
//!
//! Method (design point G8 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = d_o / d`,
//! `om_4 = Ratio::one_minus_pow(4)`, `b2 = b * b`, `b4 = b2 * b2`. Constants are
//! `T::from_f64` of the decimal literals; non-integer powers by powf.
//!
//! ```text
//! isa_1932_nozzle_coefficient:    C = 0.9900 - 0.2262 b^4.1 - (0.00175 b2 - 0.0033 b^4.15) (1e6 / re_d)^1.15
//! long_radius_nozzle_coefficient: C = 0.9965 - 0.00653 sqrt((b * 1e6) / re_d)
//! venturi_nozzle_coefficient:     C = 0.9858 - 0.196 b^4.5
//! nozzle_expansibility:  p2 == p1 gives exactly 1;  else
//!   u = (p1 - p2) / p1;  t = ln_1p(-u)          (t = ln(p2 / p1), u = 1 - p2 / p1)
//!   g = exp(2 t / kappa)                         (= (p2/p1)^(2/kappa))
//!   w = -exp_m1(t (kappa - 1) / kappa)           (= 1 - (p2/p1)^((kappa-1)/kappa))
//!   eps = sqrt( (kappa g / (kappa - 1)) * (om_4 / (1 - b4 g)) * (w / u) )
//! ```
//!
//! The quotient `w / u` is the stable form of `(1 - tau^((k-1)/k)) / (1 - tau)`: the
//! fixtures have rows with `p2 / p1 = 1 - 1e-10`, where the plain form loses most bits.
