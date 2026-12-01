//! The kinds of differential pressure meters of ISO 5167 that the crate knows.
//!
//! These types are complete in the seed. The functions that take them are in the modules
//! [`orifice`](crate::orifice), [`nozzle`](crate::nozzle) and [`flow`](crate::flow).

/// The pressure tap arrangement of an orifice plate (ISO 5167-2). It sets the tap distances
/// `L1` and `L2'` of the Reader-Harris/Gallagher equation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Taps {
    /// Corner taps: `L1 = L2' = 0`.
    Corner,
    /// Flange taps: `L1 = L2' = 0.0254 m / D`.
    Flange,
    /// D and D/2 taps: `L1 = 1`, `L2' = 0.47`.
    DAndHalfD,
}

/// A differential pressure meter whose discharge coefficient `C` the crate computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Meter {
    /// A square-edged orifice plate (ISO 5167-2) with the given taps.
    Orifice(Taps),
    /// An ISA 1932 nozzle (ISO 5167-3).
    Isa1932Nozzle,
    /// A long radius nozzle (ISO 5167-3).
    LongRadiusNozzle,
    /// A venturi nozzle (ISO 5167-3).
    VenturiNozzle,
}

#[cfg(test)]
mod tests {
    use super::{Meter, Taps};

    #[test]
    fn meters_compare() {
        assert_eq!(Meter::Orifice(Taps::Flange), Meter::Orifice(Taps::Flange));
        assert_ne!(
            Meter::Orifice(Taps::Corner),
            Meter::Orifice(Taps::DAndHalfD)
        );
        assert_ne!(Meter::Isa1932Nozzle, Meter::LongRadiusNozzle);
        assert_ne!(Meter::VenturiNozzle, Meter::Isa1932Nozzle);
    }
}
