# Methods: loss coefficient basis (src/basis.rs)

## change_k_basis

Calculates the loss coefficient K2 for the speed in a pipe of diameter d2, from K1 that is given for the speed in a pipe of diameter d1.

Equation (K no unit, d any one length unit): K2 = K1 (d2 / d1)^4.

Steps of the code: check that k1 is finite and not negative, and that d1 and d2 are finite and more than 0; form r = d2 / d1; square it twice; multiply by k1; return the product, or the no-value error when it is not finite. There is no branch, series or iteration.

Range and errors: `InvalidInput` names the first bad argument (k1, d1, d2). `NoValue` when the result is not finite.

Derivation. The loss dp is the same in both bases: dp = K1 rho v1^2 / 2 = K2 rho v2^2 / 2. Continuity for an incompressible fluid gives v1 d1^2 = v2 d2^2, so v1 / v2 = (d2 / d1)^2. Then K2 = K1 (v1 / v2)^2 = K1 (d2 / d1)^4. The starting equations are the definition of K and the continuity equation.

## pressure_drop

Calculates the pressure drop dp = K rho v^2 / 2 (pascal) for a loss coefficient K, a density rho (kg/m3) and a speed v (m/s). This is the definition of K.

Steps: check k is finite and not negative, rho finite and more than 0, v finite; return k * rho * v^2 * 0.5. The sign of v does not matter. No branch or iteration.

Errors: `InvalidInput` (k, rho, v), `NoValue` when the result is not finite.

## k_from_pressure_drop

Calculates K = 2 dp / (rho v^2), the definition of K solved for K.

Steps: check dp is finite and not negative, rho finite and more than 0, v finite; refuse v = 0; return 2 dp / (rho v^2).

Errors: `InvalidInput` (dp, rho, v; v = 0 is refused with "must not be 0"), `NoValue` when the result is not finite.
