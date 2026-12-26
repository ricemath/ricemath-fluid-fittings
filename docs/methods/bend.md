# Methods: bends (src/bend.rs)

Both functions are gaps: the book named for them (Rennels and Hudson, 2012) was not read; the correlation was recalled. See docs/missing-citations.txt.

## bend_rounded

Calculates the loss coefficient K of a rounded bend of pipe diameter d, bend radius rc, bend angle (degrees) and Darcy friction factor fd.

With r = rc / d, a = angle in radians and s = sin(a / 2), the code returns
K = fd a r + (0.10 + 2.4 fd) s + 6.6 fd (sqrt(s) + s) / r^(angle / 45).

Steps: check d and rc more than 0, the angle in (0, 180], fd not negative; evaluate the line above; return it or the no-value error. No branch other than the checks; no iteration.

Errors: `InvalidInput` (d, rc, angle, fd); `NoValue` when the result is not finite.

## bend_miter

Calculates K of a mitre bend from the angle (degrees) only.

With s = sin(angle / 2 in radians), K = 0.42 s + 2.56 s^3. The angle must be in (0, 180]. Errors: `InvalidInput` (angle), `NoValue`.
