Previously uncaught: 5; killed by this row: 0; equivalent: 5.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/diffuser.rs:138`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where `b4 = 0.0625` exactly in both float types, so the correction `3.28 (0.0625 - b4) sqrt(...)` is positive zero and `g - 0` leaves `g` unchanged. |
| `src/diffuser.rs:147`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where the `0.0625 - b4` term is exactly zero and `b6 = 1/64` scales the literal `12.8` exactly (power of two) to the literal `0.20`, so both branches compute the same subtraction with the same bits. |
| `src/float.rs:167`, `f32_from_f64` | `0x7f80_0000 \| ...` to `^` | The NaN payload `(fraction >> 29) \| 0x0040_0000` is below `2^23` (fraction has 52 bits), so it shares no bit with `0x7f80_0000` and XOR equals OR. |
| `src/float.rs:179`, `f32_from_f64` | `fraction \| (1 << 52)` to `^` | `fraction` is masked to `0x000f_ffff_ffff_ffff`, below `2^52`, so bit 52 is never set in it and XOR equals OR. |
| `src/float.rs:184`, `f32_from_f64` | `sign \| magnitude` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7f80_0000` (the largest rounding carry from exponent 1150 reaches exactly infinity), so the fields do not overlap and XOR equals OR. |

The float trait is sealed to binary32 and binary64. In `diffuser_conical` the ratio is
checked first, so `b` is finite and no NaN reaches either comparison; `20 < angle` and
`60 < angle` keep each square root finite. The diffuser boundary at `b = 0.5` is already
covered by `tests/mutants_2_diffuser.rs` (row 2 found the same two equivalents).

`tests/mutants_3_float_diffuser.rs` pins the public `f32` narrowing at the inputs where
all three joined bit fields are set at once: quiet NaNs with payload bits and both signs,
negative zero, negative subnormals and the negative finite and infinite limits (each an
exact round trip of a widened `f32`), plus the signed ties at half and three halves of the
smallest subnormal. These tests exercise each `|` with non-zero operands on both sides but
cannot tell `|` from `^`, because the operands never share a bit.

No production-code defect was found; production code is unchanged.

The cargo-mutants rerun of step 1 was not done in this row's session: the run was refused
by the session's permission controls. The table rests on the code facts above, which a
reviewer can check at each location.
