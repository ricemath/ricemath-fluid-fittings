Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | The body has `#[cfg(not(feature = "std"))]`, and the mutation command builds the default `std` feature, so this body is not compiled into the program under test. |

The mutant is equivalent only in the default-feature build. In a no_std build the
replacement does not compile (`T: Default` is not satisfied), because the signature of
`call` does not require it.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The changed loop has no limit for empty or ASCII text: `end.saturating_sub(1)` stays at 0, and 0 is always a UTF-8 boundary. |

The real loop has a limit: 0 is a boundary, so `!text.is_char_boundary(end)` is false
there at the latest. The test `mutants_22_call` in `capi/src/lib.rs` now catches this
mutant: if `copy_text` does not return in 4 seconds, the test aborts the test process,
so the run fails and does not hang. It is not part of the three counts above, which
count only the mutants not caught. No production line is changed.

The test is a unit test because the unit tests run before the files in `capi/tests/`,
and a hang there would stop the run before a later test starts. For this reason the
row adds no file `capi/tests/mutants_22_call.rs`.

Check method: each of the two mutants was made by hand, tested and undone. With the
line 64 change, all tests of the package pass with default features. With the line 139
change, the unit test process ends with SIGABRT. The full `cargo mutants` command of
the row was not run.
