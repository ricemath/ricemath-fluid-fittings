Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The equivalence is limited to the default-feature build used by the supplied
mutation command; it is not semantic equivalence in an executed no_std body.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Default features exclude this function through `#[cfg(not(feature = "std"))]`, so its replacement cannot affect that build; compiling the replacement without default features requires a `T: Default` bound absent from the signature. |

For a defaultable result type, an executed replacement would skip the closure
and fabricate a value. Existing private helper tests already check invocation,
non-default results and errors. The production signature and feature selection
were left unchanged.

`capi/tests/mutants_17_call.rs` tests the exported expansion functions in f64 and
f32 against the core crate, including nonzero results, equal-diameter boundaries,
zero and reversed diameters, NaN, infinity, null output precedence and null
detail. It checks exact codes, kinds, output bits, cleared numeric detail and
set bits, and zero-terminated field and reason text. A separate test checks all
kind names, including unknown kinds and codes with an argument position.
These tests do not claim to kill a definition excluded from the default build.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating limit for ASCII or empty text: `end.saturating_sub(1)` stays at zero, which is always a character boundary. |

The original loop terminates at a UTF-8 boundary, at the latest at zero.
The mutated loop can instead stop at a split character, or run indefinitely.
No production change was made. Existing private tests cover zero and short
buffers, exact capacity, truncation and the final nul.

Validation uses two mutation workers to obey the repository CPU limit.
