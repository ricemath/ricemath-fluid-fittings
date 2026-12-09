Not caught before this row: 4. Killed by this row: 0. Listed as equivalent: 4.

# Equivalent mutants in `src/float.rs`

cargo-mutants 27.1.0 reports these 4 mutants of `src/float.rs` as MISSED (73 tested, 69 caught, no timeout).
In each, the two operands of `^` share no set bit, so `^` and `|` give the same value for every input.
No test can tell them apart, and this row adds no test.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/float.rs:167:13` (`f32_from_f64`, NaN and infinity) | `0x7f80_0000 ^ payload` to `\|` | The payload is `0` or `(fraction >> 29) \| 0x0040_0000`, which uses only bits 0 to 22 because `fraction` has 52 bits, and `0x7f80_0000` uses only bits 23 to 30. |
| `src/float.rs:179:35` (`f32_from_f64`, subnormal result) | `fraction ^ (1 << 52)` to `\|` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is never set in it. |
| `src/float.rs:184:34` (`f32_from_f64`, assembly) | `sign ^ magnitude` to `\|` | `sign` is `0` or bit 31 only, and `magnitude` is at most `0x7fff_ffff` in every branch. |
| `src/float.rs:198:29` (`f64_from_f32`, NaN) | `sign ^ 0x7ff8_0000_0000_0000` to `\|` | `sign` is `0` or bit 63 only and the constant has only bits 51 to 62 (`^` binds before the following `\| payload`). |

## Note on the source text

The documents `3-float-diffuser.md` to `6-float-diffuser.md` give `|` as the real code at these four places
and `<` as the real comparison at two places in `src/diffuser.rs`. The source now has `^` and `<=`: trial
mutations were committed with the earlier work. The results are the same bits (the reasons above and in those
documents), but the source should be restored in a change that may edit `src/`.
