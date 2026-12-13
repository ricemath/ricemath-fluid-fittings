Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs line 64 (call) | replace body with `Ok(Ok(Default::default()))` | Line 64 is the `#[cfg(not(feature = "std"))]` copy of `call`; the default build (feature `std`) does not compile it, so the mutated code never runs. |

Timeout: capi/src/lib.rs line 139 (copy_text), delete `!`. Without `!`, the loop `while text.is_char_boundary(end)` has no limit once `end` is a boundary: `end` is never changed. The code is not changed in this row; the test timeout stops the run. In the real code the loop ends, because `end` only decreases and index 0 is always a boundary.
