# Methods: entrances and exit (src/entrance.rs)

Each function that has a source is a gap: the books named (Rennels and Hudson, 2012; Idelchik) were not read and the correlations were recalled. See docs/missing-citations.txt. Only exit_normal has a derivation.

## entrance_sharp

Returns the constant K = 0.57. No input, no error.

## entrance_rounded

With r = rc / d: for r > 1 the result is 0.03. Otherwise s = 0.30 (1 - r) / (1 + sqrt(r)) + 0.70 (1 - r), l1 = 0.622 s^4, K = 0.0696 (1 - 0.569 r) (1 + l1)^2 + l1^2. Errors: `InvalidInput` (d more than 0, rc not negative), `NoValue`.

## entrance_angled

For an angle in (0, 90] degrees, c = cos(angle): K = 0.57 + c (0.30 + 0.20 c). Errors: `InvalidInput` (angle), `NoValue`.

## entrance_beveled

With x = l / d, a = angle / 90 (angle in [0, 90]), cb = (1 - a) a^(1 / (1 + x)), expo = (1 - x^0.25) / 2, l1 = 0.622 (1 - 1.5 cb x^expo): K = 0.0696 (1 - cb x) (1 + l1)^2 + l1^2. Errors: `InvalidInput` (d, l, angle), `NoValue`.

## entrance_beveled_orifice

With beta = d_o / d, t = l / d_o, g = angle / 90, cb = (1 - g) g^(1 / (1 + t)), expo = (1 - t^0.25) / 2, lam = 1 + 0.622 (1 - cb t^expo), delta = lam - beta^2: K = 0.0696 (1 - cb t) lam^2 + delta^2. Errors: `InvalidInput` (the ratio, l, angle), `NoValue`.

## entrance_distance

With r = t / d: K = 0.57 for r > 0.05; otherwise K = 1.12 + r (-22 + r (216 + 80 r)). Errors: `InvalidInput` (d, t), `NoValue`.

## exit_normal

Returns K = 1.0. No input, no error. Derivation: the sudden expansion K = (1 - beta^2)^2 (see expansion_sudden, derived there from the momentum balance) goes to 1 when beta = d1 / d2 goes to 0, which is a pipe that ends in a very large space; all the kinetic energy of the pipe flow is lost.
