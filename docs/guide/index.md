# Find a pipe loss or meter flow calculation

Find Rust functions for pipe fitting loss coefficient K, pressure drop in Pa, valve Cv/Kv conversion and ISO 5167 orifice or nozzle mass flow in kg/s.

## Choose a calculation

The task groups follow [the README](../../README.md#what-you-can-compute).

- [Convert valve Cv, Kv and K](convert-valve-flow-coefficients.md): Convert a valve data sheet coefficient with exact water-flow unit definitions.
- [Compute pressure drop from a loss coefficient](pressure-drop-from-loss-coefficient.md): Convert K to pressure loss, recover K from pressure loss, or change its velocity basis.
- [Compute pipe entrance and exit losses](pipe-entrance-and-exit-loss-coefficients.md): Choose a Rennels and Hudson or Idelchik entrance correlation and combine it with a normal exit loss.
- [Compute expansion, contraction and diffuser losses](expansion-and-contraction-loss-coefficients.md): Use Borda-Carnot for a sudden expansion or Rennels and Hudson for reducers and conical diffusers.
- [Compute rounded and miter bend losses](pipe-bend-loss-coefficients.md): Calculate elbow K with Rennels and Hudson using bend angle, radius and a supplied Darcy factor.
- [Compute ISO 5167 orifice and nozzle flow](iso-5167-orifice-and-nozzle-flow.md): Select Reader-Harris/Gallagher or a nozzle correlation, calculate mass flow or differential pressure, and distinguish permanent orifice loss.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Optional. Give each measured input a standard deviation and get one for the result.

## Which function do I need?

| Question or search term | Public function | Guide |
|---|---|---|
| How do I convert valve Cv to Kv, or a valve flow coefficient to K? | `cv_to_kv`, `kv_to_cv`, `cv_to_k`, `kv_to_k`, `k_to_cv`, `k_to_kv` | [Valve coefficients](convert-valve-flow-coefficients.md) |
| How do I compute pressure drop, pressure loss or Δp from K? | `pressure_drop` | [Pressure drop](pressure-drop-from-loss-coefficient.md) |
| How do I recover K from measured loss, or change the reference pipe velocity? | `k_from_pressure_drop`, `change_k_basis` | [K and velocity basis](pressure-drop-from-loss-coefficient.md) |
| What is K for a sharp, rounded, angled, beveled or re-entrant inlet? | `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance` | [Entrance losses](pipe-entrance-and-exit-loss-coefficients.md) |
| What is the loss from a normal pipe outlet or exit? | `exit_normal` | [Exit loss](pipe-entrance-and-exit-loss-coefficients.md) |
| How do I compute Borda-Carnot sudden expansion loss? | `expansion_sudden` | [Expansion loss](expansion-and-contraction-loss-coefficients.md) |
| What is K for a reducer, sudden contraction, rounded contraction or conical taper? | `contraction_sudden`, `contraction_rounded`, `contraction_conical` | [Contraction losses](expansion-and-contraction-loss-coefficients.md) |
| How do I compute a conical diffuser loss? | `diffuser_conical` | [Diffuser loss](expansion-and-contraction-loss-coefficients.md) |
| What is K for a smooth elbow, rounded bend, miter or mitre bend? | `bend_rounded`, `bend_miter` | [Bend losses](pipe-bend-loss-coefficients.md) |
| How do I find mass flow from meter differential pressure, or pressure from flow? | `mass_flow`, `differential_pressure` | [ISO 5167 flow](iso-5167-orifice-and-nozzle-flow.md) |
| How do I get the Reader-Harris/Gallagher orifice discharge coefficient C? | `orifice_coefficient` | [ISO 5167-2 orifice](iso-5167-orifice-and-nozzle-flow.md) |
| How do I select an ISA 1932, long radius or Venturi nozzle coefficient? | `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient` | [ISO 5167-3 nozzles](iso-5167-orifice-and-nozzle-flow.md) |
| How do I correct gas flow for expansibility or expansion factor epsilon? | `orifice_expansibility`, `nozzle_expansibility` | [Gas expansibility](iso-5167-orifice-and-nozzle-flow.md) |
| What is the permanent orifice pressure loss or pipe-based K? | `orifice_pressure_loss`, `orifice_loss_coefficient` | [Permanent orifice loss](iso-5167-orifice-and-nozzle-flow.md) |
| How do I get a standard deviation for a result, when my inputs are measured? | the `_u` form of each function | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

Each guide includes a runnable example, input domains, units, errors and observed formula errors from [the validation report](../validation-report.json). Correlation validity ranges are documented, not checked. [PLAN.md](../../PLAN.md#correlations-validity-ranges-and-error-rules) records recalled ranges and missing measurement uncertainties; source books and standards were not read.
