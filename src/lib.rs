//! Pipe fitting loss coefficients and the ISO 5167 flow meter equations, for `f32` and `f64`.
//!
//! In plain words: each bend, valve and change of pipe size takes some pressure from a flowing
//! fluid. This crate gives the loss coefficient `K` of many fittings. It turns `K` into a pressure
//! drop with [`pressure_drop`], and it turns the pressure difference across an orifice plate or a
//! nozzle into a flow with [`mass_flow`]. For the background, see
//! [minor losses in pipe flow](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow) and
//! [flow measurement](https://en.wikipedia.org/wiki/Flow_measurement).
//!
//! Release 0.1 holds the valve flow coefficients (`K`, `Kv`, `Cv` conversions), the basis
//! change of a loss coefficient and its pressure drop, the sudden expansion (Borda-Carnot),
//! the pipe entrances and the exit, the sudden, rounded and conical contractions, the conical
//! diffuser, the rounded and miter bends, the orifice plate of ISO 5167-2
//! (Reader-Harris/Gallagher), the nozzles of ISO 5167-3 and the iterative flow solution of a
//! differential pressure meter. Every function is generic over the sealed trait [`Float`] and
//! returns a value or an [`Error`].
//!
//! The function modules are [`basis`], [`bend`], [`contraction`], [`diffuser`],
//! [`entrance`], [`expansion`], [`flow`], [`nozzle`], [`orifice`] and [`valve`]; [`meter`]
//! holds the enums of the meters. Every public function of these modules is also re-exported
//! at the crate root:
//!
//! ```
//! use ricemath_fluid_fittings::{
//!     bend_miter, bend_rounded, change_k_basis, contraction_conical, contraction_rounded,
//!     contraction_sudden, cv_to_k, cv_to_kv, differential_pressure, diffuser_conical,
//!     entrance_angled, entrance_beveled, entrance_distance, entrance_rounded, entrance_sharp,
//!     exit_normal, expansion_sudden, isa_1932_nozzle_coefficient, k_from_pressure_drop,
//!     k_to_cv, k_to_kv, kv_to_cv, kv_to_k, long_radius_nozzle_coefficient, mass_flow,
//!     nozzle_expansibility, orifice_coefficient, orifice_expansibility,
//!     orifice_loss_coefficient, orifice_pressure_loss, pressure_drop,
//!     venturi_nozzle_coefficient,
//! };
//! ```
//!
//! A loss coefficient `K` gives the pressure drop `dp = K rho v^2 / 2` at the velocity `v`
//! of the cross-section that the function names. Angles are in degrees.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform. The
//! crate also uses `ricemath-core` for shared measured-value types and floating-point support.
//!
//! ```
//! use ricemath_fluid_fittings::{cv_to_kv, expansion_sudden, kv_to_k};
//! // `cv_to_kv` and `kv_to_k` are withdrawn: each call returns an error.
//! assert!(cv_to_kv(10.0_f64).is_err());
//! assert!(kv_to_k(400.0_f64, 0.1).is_err());
//! assert_eq!(expansion_sudden(0.5_f64, 1.0), Ok(0.5625));
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;

#[cfg(feature = "simd")]
#[cfg_attr(
    target_arch = "aarch64",
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod basis;
pub mod batch;
pub mod bend;
pub mod contraction;
pub mod diffuser;
pub mod entrance;
pub mod expansion;
pub mod flow;
pub mod meter;
pub mod nozzle;
pub mod orifice;
pub mod uncertain;
pub mod valve;

pub use batch::*;
pub use error::Error;
pub use float::Float;
pub use meter::{Meter, Taps};
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of every public function of the function modules.
pub use basis::{change_k_basis, k_from_pressure_drop, pressure_drop};
pub use bend::{bend_miter, bend_rounded};
pub use contraction::{
    contraction_beveled, contraction_conical, contraction_rounded, contraction_sudden,
};
pub use diffuser::{diffuser_conical, diffuser_curved, diffuser_pipe_reducer};
pub use entrance::{
    entrance_angled, entrance_beveled, entrance_beveled_orifice, entrance_distance,
    entrance_rounded, entrance_sharp, exit_normal,
};
pub use expansion::expansion_sudden;
pub use flow::{differential_pressure, mass_flow};
pub use nozzle::{
    isa_1932_nozzle_coefficient, long_radius_nozzle_coefficient, nozzle_expansibility,
    venturi_nozzle_coefficient,
};
pub use orifice::{
    orifice_coefficient, orifice_coefficient_from_loss, orifice_expansibility,
    orifice_loss_coefficient, orifice_pressure_loss, orifice_quarter_circle_coefficient,
};
pub use valve::{cv_to_k, cv_to_kv, k_to_cv, k_to_kv, kv_to_cv, kv_to_k};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
