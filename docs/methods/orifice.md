# Methods: orifice plates (src/orifice.rs)

beta = d_o / d. gap4 = 1 - beta^4 is formed without cancellation. The functions orifice_quarter_circle_coefficient (closed, docs/withdrawn.txt) has no section. Units: diameters in m.

## orifice_coefficient

Calculates the discharge coefficient C of a square-edged orifice plate (Reader-Harris and Sattary, NSFMW 1996, paper 24, eq. 11a and 11b, p. 6). Re_D is the pipe Reynolds number. The paper's eq. 10 for Re < 4000 has terms that the code does not have.

Terms, added in this order, with A = (19000 beta / Re_D)^0.8, L1 and L2 the tap lengths (corner 0 and 0; D and D/2: 1 and 0.47; flange: both 0.0254 / d) and M2 = 2 L2 / (1 - beta):
1. 0.5961 + 0.0261 beta^2 - 0.216 beta^8
2. + 0.000521 (1e6 beta / Re_D)^0.7
3. + (0.0188 + 0.0063 A) beta^3.5 (1e6 / Re_D)^0.3
4. + (0.043 + 0.080 exp(-10 L1) - 0.123 exp(-7 L1)) (1 - 0.11 A) beta^4 / (1 - beta^4)
5. - 0.031 (M2 - 0.8 M2^1.1) beta^1.3
6. + 0.011 (0.75 - beta) (2.8 - d / 0.0254) only when d < 0.07112 m.

Range and errors: `InvalidInput` when d_o or d is not finite or not more than 0, when d_o >= d, or re_d is not finite or not more than 0. `NoValue` when not finite. The code does not check the range of validity of the paper.

## orifice_expansibility

eps = 1 - (0.351 + 0.256 beta^4 + 0.93 beta^8) (1 - tau^(1/kappa)), tau = p2 / p1 (Reader-Harris, NSFMW 1998, paper 22, eq. 8, p. 5). Code: u = (p1 - p2) / p1, w = -expm1(ln(1 - u) / kappa) = 1 - tau^(1/kappa), result 1 - poly w. Errors: `InvalidInput` (the diameters, p1, p2 more than 0, p2 <= p1, kappa more than 0), `NoValue`.

## orifice_pressure_loss

Calculates the permanent pressure loss dp_loss from the measured differential pressure dp and C: dp_loss = (1 - beta^4) / (q + C beta^2)^2 dp, with q = sqrt(1 - beta^4 (1 - C^2)). Code: root_terms gives gap4, q and cb = C beta^2; the result is gap4 / (q + cb)^2 dp.

Derivation. The loss coefficient for the pipe speed is K = (q / (C beta^2) - 1)^2 (NASA KSC-STD-Z-0017, 2014, eq. 20, p. 24; see orifice_loss_coefficient), and dp_loss = K rho v^2 / 2. The flow equation with eps = 1 gives the pipe speed v = C beta^2 sqrt(2 dp / rho) / sqrt(1 - beta^4). So dp_loss = K C^2 beta^4 dp / (1 - beta^4). Since q / cb - 1 = (q^2 - cb^2) / ((q + cb) cb) = (1 - beta^4) / ((q + cb) cb), K cb^2 = (1 - beta^4)^2 / (q + cb)^2, and dp_loss = (1 - beta^4) dp / (q + cb)^2.

Errors: `InvalidInput` (the ratio, c more than 0, dp not negative), `NoValue`.

## orifice_loss_coefficient

K = (sqrt(1 - beta^4 (1 - C^2)) / (C beta^2) - 1)^2 (NASA KSC-STD-Z-0017, 2014, eq. 20, p. 24). Code: g = gap4 / ((q + cb) cb), the same value without cancellation (shown above); K = g^2. Errors: `InvalidInput` (the ratio, c more than 0), `NoValue`.

## orifice_coefficient_from_loss

Calculates C from K: NASA eq. 20 solved for C. Steps: sqrt(K) + 1 = q / (C beta^2); square: 1 - beta^4 + C^2 beta^4 = C^2 beta^4 (K + 2 sqrt(K) + 1); so 1 - beta^4 = C^2 beta^4 (K + 2 sqrt(K)) and C = sqrt((1 - beta^4) / (beta^4 (K + 2 sqrt(K)))). The code evaluates this line. Errors: `InvalidInput` (the ratio, d_o >= d, k more than 0), `NoValue`.
