Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs `f32_from_f64`, NaN/infinity branch (`0x7f80_0000 ^ if fraction == 0 {..}`) | `^` to `\|` | The constant `0x7f80_0000` sets only bits 23 to 30, and the other operand is 0 or `(fraction >> 29) \| 0x0040_0000`, which is below 2^23 (`fraction` is below 2^52), so the two operands share no set bit and `^` equals `\|`. |
| src/float.rs `f32_from_f64`, subnormal branch (`fraction ^ (1 << 52)`) | `^` to `\|` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so bit 52 is never set in it and `^` equals `\|`. |
| src/float.rs `f32_from_f64`, final line (`sign ^ magnitude`) | `^` to `\|` | `sign` has only bit 31 and `magnitude` is at most `0x7f80_0000` (the largest rebased exponent 254 plus a rounding carry gives 255 at most), so bit 31 is never set in it and `^` equals `\|`. |
| src/float.rs `f64_from_f32` (`sign ^ 0x7ff8_0000_0000_0000 \| payload`) | `^` to `\|` | `sign` has only bit 63 and the constant has only bits 51 to 62, so they share no set bit and `^` equals `\|`. |
