Not caught before this row: 6. Killed by this row: 0. Listed as equivalent: 6.

# Equivalent mutants in `src/float.rs` and `src/diffuser.rs`

cargo-mutants 27.1.0 reported these 6 mutants as MISSED. No test can tell them from the real code, for the
reasons below. Each reason can be checked by reading the line named.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/diffuser.rs:141:14` (`diffuser_conical`, 20 to 60 degree branch) | `b < half` to `b <= half` | The mutant changes only the case `b == 0.5`, where `b4 = 0.25 * 0.25 = 0.0625` exactly, so the correction `3.28 * (0.0625 - b4) * sqrt(...)` is exactly `0` (the root is finite because `angle > 20`) and `g - 0 == g`. |
| `src/diffuser.rs:150:22` (`diffuser_conical`, above 60 degrees) | `b < half` to `b <= half` | At `b == 0.5` the low-ratio branch gives `1.205 - 3.28 * 0 - (12.8 * b6) * root` with `b6 = 2^-6` exact, and `12.8 * 2^-6` rounds to the same value as the constant `0.20` in both `f64` and `f32` (a power-of-two scale keeps the nearest value), so both branches return the same bits. |
| `src/float.rs:167:13` (`f32_from_f64`, NaN and infinity) | `0x7f80_0000 \| payload` to `^` | The payload `(fraction >> 29) \| 0x0040_0000` is at most `0x007f_ffff` (bits 0 to 22) and `0x7f80_0000` has only bits 23 to 30, so the operands share no set bit and `\|` equals `^`. |
| `src/float.rs:179:35` (`f32_from_f64`, subnormal result) | `fraction \| (1 << 52)` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so bit 52 is never set in it and `\|` equals `^`. |
| `src/float.rs:184:34` (`f32_from_f64`, assembly) | `sign \| magnitude` to `^` | `sign` is `0` or bit 31 only, and every branch of `magnitude` is at most `0x7fff_ffff` (the NaN branch is `0x7f80_0000 \| 0x007f_ffff` at most, the normal branch is `(254 << 23) + 2^23` at most since `exponent <= 1150`, the subnormal branch is below `2^24`), so the operands share no set bit. |
| `src/float.rs:198:29` (`f64_from_f32`, NaN) | `sign \| 0x7ff8_0000_0000_0000` to `^` | `sign` is `0` or bit 63 only and the constant has bits 51 to 62 only, so the first `\|` has disjoint operands and equals `^` (the second `\|`, with `payload`, is not mutated here). |
