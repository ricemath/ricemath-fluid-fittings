Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | The body has `#[cfg(not(feature = "std"))]`, and the mutation command builds the default `std` feature, so this body is not compiled into the program under test. |

This mutant is equivalent only in the default-feature build. In a no_std build,
the replacement needs `T: Default`, and the generic signature of `call` does not
require it, so the mutant does not compile there (unviable). No production
signature or feature setting is changed.

`capi/tests/mutants_20_call.rs` checks what a C caller sees when `call` forwards a
result, through exports that earlier rows did not test:
`rm_fluidfittings_pressure_drop`, `rm_fluidfittings_k_from_pressure_drop` (f64
and f32) and `rm_fluidfittings_entrance_sharp` (f64 and f32). The inputs are
ordinary values, zero, the smallest normal value, negative, NaN and infinite
arguments. For each call the tests compare with the core crate result: the exact
code, the kind (`code & 255`), the kind name, all fields and `set` bits of the
detail, and the output bits. On an error, they check that the output is
unchanged. Each test needs at least two non-zero results, so a skipped closure
that writes a default zero fails. A further test checks that a null out pointer
gives code 1028 (`null_pointer` at position 3), with field `out`.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no limit for ASCII or empty text: `end.saturating_sub(1)` stays at 0, and 0 is always a UTF-8 boundary, so the condition stays true. |

The real loop stops at a UTF-8 boundary, and 0 is the last possible stop,
because the negated condition is false there. The timeout comes from the
mutation only. No production change is made.

The mutation command of the row was not run in this session because the
session's permission check refused it. The new tests pass and run in 0.00
seconds in total.
