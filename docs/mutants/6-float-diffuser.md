Not caught before this row: 6. Killed by this row: 0. Listed as equivalent: 6.

# Equivalent mutants in `src/float.rs` and `src/diffuser.rs`

cargo-mutants 27.1.0 reported these 6 mutants as MISSED. No test can tell them from the real code, for the
reasons below. Each reason can be checked by reading the line named. They are the same 6 mutants as
`docs/mutants/5-float-diffuser.md`; the lines have not moved.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/diffuser.rs:141:14` (`diffuser_conical`, 20 to 60 degree branch) | `b < half` to `b <= half` | The mutant changes only `b == 0.5`, where `b4 = 0.0625` exactly, so the correction `3.28 * (0.0625 - b4) * sqrt(...)` is exactly `0` (the root is finite because `angle > 20`) and `g - 0 == g`. |
| `src/diffuser.rs:150:22` (`diffuser_conical`, above 60 degrees) | `b < half` to `b <= half` | At `b == 0.5` the low-ratio branch computes `1.205 - 0 - (12.8 * 2^-6) * root`, and `12.8 * 2^-6` is a power-of-two scale of the nearest `12.8`, which is the nearest `0.20` in both `f64` and `f32`, so both branches give the same bits. |
| `src/float.rs:167:13` (`f32_from_f64`, NaN and infinity) | `0x7f80_0000 \| payload` to `^` | The payload `(fraction >> 29) \| 0x0040_0000` uses only bits 0 to 22 (fraction has 52 bits) and `0x7f80_0000` uses only bits 23 to 30, so no bit is shared and `\|` equals `^`. |
| `src/float.rs:179:35` (`f32_from_f64`, subnormal) | `fraction \| (1 << 52)` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` on line 163, so bit 52 is never set in it and `\|` equals `^`. |
| `src/float.rs:184:34` (`f32_from_f64`, assembly) | `sign \| magnitude` to `^` | `sign` is bit 31 only (line 161) and `magnitude` is at most `0x7fff_ffff`, because the largest finite exponent 1150 rebases to 254 and a rounding carry reaches at most `0x7f80_0000`, so no bit is shared and `\|` equals `^`. |
| `src/float.rs:198:29` (`f64_from_f32`, NaN) | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is `(bits & 0x8000_0000) << 32`, which is bit 63 only, and `0x7ff8_0000_0000_0000` has only bits 51 to 62, so no bit is shared and `\|` equals `^`. |

`tests/mutants_6_float_diffuser.rs` pins the observable results at these places: the bits of a
widened `f32` NaN of each sign with the smallest and largest payload, the bits of a narrowed `f64`
NaN, of the largest value that rounds to infinity and of the smallest subnormal, and the result of
`diffuser_conical` at `d1 / d2 = 0.5` against the result just below it.
