Previously uncaught: 5; killed by this row: 0; equivalent: 5.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/diffuser.rs:141`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where `b4 = 0.0625` exactly in both float types, so the correction `3.28 (0.0625 - b4) sqrt(...)` is positive zero and `g - 0` leaves `g` unchanged. |
| `src/diffuser.rs:150`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where `0.0625 - b4` is exactly zero and `b6 = 1/64` scales the literal `12.8` exactly (a power of two) to the literal `0.20`, so both branches compute `1.205 - 0.20 * root` with the same bits. |
| `src/float.rs:167`, `f32_from_f64` | `0x7f80_0000 \| ...` to `^` | The NaN payload `(fraction >> 29) \| 0x0040_0000` is below `2^23` (fraction has 52 bits), so it shares no bit with `0x7f80_0000` and XOR equals OR. |
| `src/float.rs:179`, `f32_from_f64` | `fraction \| (1 << 52)` to `^` | `fraction` is masked to `0x000f_ffff_ffff_ffff`, below `2^52`, so bit 52 is never set in it and XOR equals OR. |
| `src/float.rs:184`, `f32_from_f64` | `sign \| magnitude` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7fff_ffff` (NaN) or `0x7f80_0000` (the largest rounding carry from exponent 1150 reaches exactly infinity), so the fields do not overlap and XOR equals OR. |

These are the same five mutants as `docs/mutants/3-float-diffuser.md`; the diffuser lines
moved by three since that row. In `diffuser_conical` the ratio is checked first, so `b` is
finite and no NaN reaches either comparison; `20 < angle` and `60 < angle` keep each square
root finite.

`tests/mutants_4_float_diffuser.rs` pins the boundary at `b = 0.5` for `f64` and `f32` in
the 20-to-60-degree and the above-60-degree branches: the result is finite, positive and
joins the value one step below `0.5` without a jump. The `f32` narrowing is already pinned
at its joined bit fields by `tests/mutants_3_float_diffuser.rs`.

Check method: the cargo-mutants run of step 1 needed a permission that the session did not
have. Step 1 allows a fallback: each of the five mutations was made by hand, the full
`cargo test --offline` suite ran with no failure for each, and each change was undone.

No production-code defect was found; production code is unchanged.
