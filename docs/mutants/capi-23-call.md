Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs line 64 (`call`) | replace `call` with `Ok(Ok(Default::default()))` | Line 64 is in the `#[cfg(not(feature = "std"))]` version of `call`, which the default build (feature `std`) does not compile, so the default-feature test run cannot tell it from the real code. |

The new tests in `capi/tests/mutants_23_call.rs` (nonzero value and core error) also fail on this mutant when run with `cargo test -p ricemath-fluid-fittings-capi --no-default-features`.

TIMEOUT: capi/src/lib.rs line 139 (`copy_text`), delete `!` in `while !text.is_char_boundary(end)`. With the `!` deleted, the loop runs while `end` is on a char boundary and `end` does not change when it is on one, so for ASCII text it has no limit. This is not a mutant of this row's list of missed mutants; the code is not changed in this row.
