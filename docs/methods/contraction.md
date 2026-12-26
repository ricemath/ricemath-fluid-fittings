# Methods: contractions (src/contraction.rs)

All four functions are gaps: the book named for them (Rennels and Hudson, 2012) was not read; the correlations were recalled. See docs/missing-citations.txt.

Shared steps. beta = d2 / d1 comes from the shared `ratio` check. M = 0.215 (1 - beta^2) + 0.785 (1 - beta^5). The helper then returns K = lead (1 - beta^5) (1 + l1)^2 + l1^2, where l1 is "lambda - 1" and lead is a function-specific factor.

## contraction_sudden

lead = 0.0696 and l1 = 0.622 M. Errors: `InvalidInput` from the ratio check; `NoValue`.

## contraction_rounded

With r = rc / d2 (rc must be in [0, d2]), q = (1 - r) / (1 + sqrt(r)), s = 0.30 q + 0.70 (1 - r): l1 = 0.622 s^4 M and lead = 0.0696 (1 - 0.569 r) (1 - beta + beta q). Errors: `InvalidInput` for rc (negative or above d2) and the ratio; `NoValue`.

## contraction_conical

With the angle in (0, 180] degrees, h = angle / 2 in radians: l1 = 0.622 (angle / 180)^0.8 M and lead = 0.0696 sin(h). The friction term fd (1 - beta^4) / (8 sin h) is added to K. Errors: `InvalidInput` (angle, fd, the ratio); `NoValue`.

## contraction_beveled

For a bevel of length l and angle in (0, 180): if d2 = d1 the result is 0. Otherwise h = angle / 2, cb = (l / d2) 2 beta tan(h) / (1 - beta) and p = (angle / 180)^0.8; l1 = 0.622 (1 + cb (p - 1)) M and lead = 0.0696 (1 + cb (sin h - 1)). Errors: `InvalidInput` (l, angle, the ratio); `NoValue`.
