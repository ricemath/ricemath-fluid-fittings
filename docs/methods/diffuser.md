# Methods: diffusers (src/diffuser.rs)

All three functions are gaps: the book named for them (Rennels and Hudson, 2012) was not read; the correlations were recalled. See docs/missing-citations.txt.

## diffuser_conical

For d1 < d2 with beta = d1 / d2, E = (1 - beta^2)^2, h = angle / 2 in radians (angle in (0, 180] degrees) and the friction term fr = fd (1 - beta^4) / (8 sin h). Three branches on the angle as given:
- angle <= 20: K = 8.30 tan(h)^1.75 E + fr.
- 20 < angle <= 60: g = 1.366 sqrt(sin((angle - 15) pi / 90)) - 0.170; when beta <= 0.5, g is reduced by 3.28 (0.0625 - beta^4) sqrt((angle - 20) / 40). K = g E + fr.
- angle > 60: with root = sqrt((angle - 60) / 120): for beta <= 0.5, g = 1.205 - 3.28 (0.0625 - beta^4) - 12.8 beta^6 root; otherwise g = 1.205 - 0.20 root. K = g E (no friction term).
Errors: `InvalidInput` (the ratio, angle, fd); `NoValue`.

## diffuser_curved

With t = l / d1 and the polynomial phi = 1.01 - 0.624 t + 0.30 t^2 - 0.074 t^3 + 0.0070 t^4: K = phi (1.43 - 1.3 beta^2) (1 - beta^2)^2. Errors: `InvalidInput` (the ratio, l negative); `NoValue`.

## diffuser_pipe_reducer

For d1 != d2 and l > 0, with z = (d2 - d1) / (1.2 l): K = 0.20 fd1 l / d1 + fd1 1.2 l sqrt(1 + z^2) / (8 d2) + 0.20 fd2 (l / d2) beta^4. Errors: `InvalidInput` (the ratio; d1 = d2; l; fd1; fd2); `NoValue`.
