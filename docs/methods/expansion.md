# Methods: sudden expansion (src/expansion.rs)

## expansion_sudden

Calculates the loss coefficient K of a sudden widening from diameter d1 to diameter d2 (d1 < d2), for the speed in the small pipe.

Equation: K = (1 - (d1 / d2)^2)^2 (K no unit).

Steps of the code: check the two diameters and form beta = d1 / d2 (the shared `ratio` check); form 1 - beta^2 without cancellation near beta = 1; square it; return it or the no-value error. There is no branch or iteration.

Errors: `InvalidInput` when a diameter is not finite or not more than 0, or when the ratio is out of range; `NoValue` when the result is not finite.

Derivation (Borda-Carnot). Take a control volume from the small pipe (area A1, speed v1, pressure p1) to a place in the large pipe where the flow is uniform again (area A2, speed v2, pressure p2). Assumptions: incompressible fluid, uniform speed in each section, the pressure on the step face is p1, no wall friction. Continuity: v1 A1 = v2 A2. Momentum: (p1 - p2) A2 = rho v2^2 A2 - rho v1^2 A1 = rho v2 A2 (v2 - v1), so p1 - p2 = rho v2 (v2 - v1). Energy with loss: p1 + rho v1^2 / 2 = p2 + rho v2^2 / 2 + dp_loss. So dp_loss = (p1 - p2) + rho (v1^2 - v2^2) / 2 = rho v2^2 - rho v1 v2 + rho v1^2 / 2 - rho v2^2 / 2 = rho (v1 - v2)^2 / 2. With v2 = v1 A1 / A2 = v1 beta^2: dp_loss = (rho v1^2 / 2) (1 - beta^2)^2, so K = (1 - beta^2)^2.
