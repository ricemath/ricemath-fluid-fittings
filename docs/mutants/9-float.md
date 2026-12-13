Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs line 167 (f32_from_f64) | `^` to `|` | The left operand 0x7f80_0000 and the right operand (at most 23 low bits) share no set bit, so XOR and OR give the same value. |
| src/float.rs line 179 (f32_from_f64) | `^` to `|` | `fraction` is masked to 52 bits, so bit 52 is never set in it and `fraction ^ (1 << 52)` equals `fraction | (1 << 52)`. |
| src/float.rs line 184 (f32_from_f64) | `^` to `|` | `sign` only has bit 31 and `magnitude` is at most 0x7f80_0000, so the operands share no set bit. |
| src/float.rs line 198 (f64_from_f32) | `^` to `|` | `sign` only has bit 63 and the constant 0x7ff8_0000_0000_0000 has bits 62 to 51, so the operands share no set bit. |
