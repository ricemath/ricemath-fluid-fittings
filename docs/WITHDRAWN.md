# Withdrawn functions

## What is withdrawn and why

Eight functions and the forms that depend on them are withdrawn. The list is in `docs/withdrawn.txt`
(one line for each function: name, TAB, reason).

- `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`: the only
  free source of the fitted numbers takes them from a paid standard.
- `orifice_quarter_circle_coefficient`: the free paper takes the equation from a paid document, and one
  constant differs.
- `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`: no free primary source was found for the definition of Kv.
- The `_propagate` and `_u` forms of these eight functions.
- `mass_flow` and `differential_pressure`, with their `_propagate` and `_u` forms, only for the meters
  `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`. The orifice meters stay.

These functions stay and keep their values: `mass_flow` and `differential_pressure` (orifice meters),
`orifice_coefficient`, `orifice_expansibility`, `orifice_loss_coefficient`, `orifice_pressure_loss`,
`orifice_coefficient_from_loss`, `nozzle_expansibility`, `cv_to_k` and `k_to_cv`.

This is caution. It is no statement that the code infringed a right.

## The decision

Owner decision of 2026-12-25: this library uses only public academic, government and open source works.
Functions without a clear free source are withdrawn, to respect the rights of other people.

Each call of a withdrawn function returns `Error::NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" }` for every input, and nobody works on the function. `cv_to_k` and `k_to_cv` no longer call the Kv functions: with v = Cv gal/min divided by the pipe area, K = 2 dp / (rho v^2) at dp = 1 psi and rho = 1000 kg/m3. NASA KSC-STD-Z-0017 Eq. 1 prints 890.3 d^4/Cv^2 (d in inch), 0.09 % higher.

## What a user can do

- Give the value as an input (for example the discharge coefficient or the Kv value).
- Use the standard that you own, and take the value from it.

## What must be true before a function can come back

1. A free source was read, and each number has a known origin in it.
2. The owner writes a new decision.
