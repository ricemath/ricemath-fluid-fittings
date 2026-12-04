Not caught before this row: 3. Killed by this row: 2. Listed as equivalent: 1. (The timeout mutant is explained below.)

| Location | Mutation | Result |
| --- | --- | --- |
| capi/src/lib.rs line 426, `rm_fluidfittings_error_kind` | body replaced with `1` | Killed by `kind_is_the_low_byte_for_every_kind` in `capi/tests/mutants_1_call_error.rs`. |
| capi/src/lib.rs line 445, `VERSION_LEN` | `+` to `*` | Killed by `version_string_is_nul_terminated`: the real length adds one byte for the final nul, and `*` 1 leaves no room for it. |
| capi/src/lib.rs line 64, `call` | body replaced with `Ok(Ok(Default::default()))` | Equivalent: this function exists only with `cfg(not(feature = "std"))`, and the tests build with the default feature `std`, which compiles the other `call`. |

## Timeout

capi/src/lib.rs line 139 (`copy_text`), `delete !` in `while !text.is_char_boundary(end)`: with the `!` removed, the loop runs while `end` is on a boundary, and `end` goes down to 0 by `saturating_sub` where index 0 is always a boundary, so the loop has no limit for any text (the loop in the real code stops at a boundary, at the latest at 0). The mutant is stopped by the test timeout. Any test that builds a detail with a non-empty text (for example `rm_fluidfittings_cv_to_kv` with -1.0) already hangs with it, so it is detected. The code is not changed in this row.
