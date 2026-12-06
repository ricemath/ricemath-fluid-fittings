Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Surviving mutation

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call` | Replace body with `Ok(Ok(Default::default()))` | The default-feature run enables `std`, so `#[cfg(not(feature = "std"))]` removes this definition and its replacement from the compiled library. |

This is equivalence only for the requested default-feature configuration. With `std`
disabled, the exact replacement needs a `T: Default` bound that `call<T>` does not
have, making it unviable rather than a behaviorally equivalent implementation.
Production code is unchanged.

## Regression coverage

In `capi/tests/mutants_9_call.rs`:

- Given valid inputs, when exported calls run, then f64 and f32 output bits match
  the core result, success clears a dirty detail, and a null detail is supported.
- Given a zero diameter, when called, then code 513, kind 1, the core field and
  reason, zero detail flags and numbers, and unchanged output are checked.
- Given null output, when called, then code 772, kind 4 and output-position detail
  are checked.
- Given packed codes, when decoded, then all documented kinds and their exact
  names are checked, including success and unknown kinds.

The new `capi/src/lib.rs` unit test
`given_utf8_at_buffer_bound_when_copied_then_only_complete_characters_fit`
checks UTF-8 truncation and the final nul at the exact buffer length. Existing
unit coverage also checks zero-length and single-byte buffers.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop on ASCII: it decrements to zero, where `saturating_sub(1)` stays zero and `is_char_boundary(0)` remains true forever. |

The original loop terminates: it decreases the offset until it reaches a UTF-8
boundary, and zero is always a boundary. No production change is needed or made.

## Validation

Two full runs with cargo-mutants 27.1.0 each tested 49 mutations: 42 caught,
5 unviable, 1 missed and 1 timeout. Both reported exactly the two entries above.
The command used two jobs instead of four to respect the repository CPU limit.

The supplemental run with `--no-default-features`,
`--features ricemath-fluid-fittings/std`, `--re ':64:5:'` and
`--cargo-arg=--test=mutants_9_call` passed its baseline and classified the exact
replacement as unviable. Enabling the core dependency's `std` feature supplies
the host runtime while leaving the C API's `std` feature disabled.

All four new integration tests pass in both C API feature modes in 0.00 seconds;
the new UTF-8 unit test also passes. Formatting and C API Clippy checks pass.
The full project gate passed every stage before the final XLL Wine harness.
The initial run stopped because staticcheck's default cache was read-only;
rerunning with `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR` under `target/` passed Go
analysis and all subsequent checks through XLL cross compilation and linting.
Wine then failed to create its server directory under read-only
`/run/user/1000/wine`, despite the writable runtime setting. The gate exited 1
and did not print `GATE GREEN`; the final Wine harness needs an environment with
a writable Wine server directory. No gate checks or production files were changed.
