# Methods: valve coefficients (src/valve.rs)

The functions cv_to_kv, kv_to_cv, k_to_kv and kv_to_k are closed (docs/withdrawn.txt) and have no method section.

Constants of the code: US gallon 0.003785411784 m3, psi = 0.45359237 kg x 9.80665 m/s2 / (0.0254 m)^2 in Pa, water 1000 kg/m3, gpm = gallon / 60 in m3/s. These are exact unit definitions.

Relation (NASA KSC-STD-Z-0017, 2014, eq. 1, p. 19): K = 890.3 d^4 / Cv^2 with d in inch. The code has 889.49 in the same form (water of 1000 kg/m3), which is 0.09 % lower.

## cv_to_k

Calculates K from Cv (US gpm at 1 psi drop of water) and the pipe diameter d (m). Steps: v = Cv gpm / (pi d^2 / 4); K = 2 psi / (rho v^2). Errors: `InvalidInput` (cv, d more than 0), `NoValue`.

## k_to_cv

The same relation solved for Cv: v = sqrt(2 psi / (rho K)); Cv = v (pi d^2 / 4) / gpm. Errors: `InvalidInput` (k, d more than 0), `NoValue`.
