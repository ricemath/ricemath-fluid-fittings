# Methods: nozzles (src/nozzle.rs)

The three nozzle coefficient functions are closed (docs/withdrawn.txt) and have no method section.

## nozzle_expansibility

Calculates the expansibility factor eps of a nozzle for a gas of isentropic exponent kappa, with tau = p2 / p1, beta = d_o / d:

eps = sqrt( (kappa tau^(2/kappa) / (kappa - 1)) (1 - beta^4) / (1 - beta^4 tau^(2/kappa)) (1 - tau^((kappa - 1)/kappa)) / (1 - tau) ).

Source: 40 CFR 1065.640, eq. 1065.640-6 and -7. It is isentropic flow theory; the code equals the equation after algebra.

Steps: check 0 < d_o < d, p1 and p2 more than 0, p2 <= p1, kappa finite and more than 1. When p1 = p2 return 1 (the quotient is 0/0). Otherwise u = (p1 - p2) / p1, t = ln(1 - u), g = exp(2 t / kappa) = tau^(2/kappa), w = -expm1(t (kappa - 1) / kappa) = 1 - tau^((kappa - 1)/kappa), frac = (1 - beta^4) / (1 - beta^4 g); return sqrt(kappa g / (kappa - 1) frac w / u). The `ln_1p` and `expm1` forms keep the digits when p2 is near p1.

Errors: `InvalidInput` (d_o, d, p1, p2, kappa), `NoValue`.
