Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | The default-feature mutation command excludes this body with `#[cfg(not(feature = "std"))]`, so its replacement cannot affect the tested program. |

This is equivalence only for the configured default-feature build. In an
executed no_std body, skipping the closure and fabricating a value would change
behavior. The exact replacement also requires `T: Default`, which the generic
production signature does not require; a no_std mutation check verifies this.
No production signature or feature configuration is changed.

`capi/tests/mutants_18_call.rs` compares f64 and f32 conversion exports with the
core crate for ordinary, smallest-normal, zero, negative, nonfinite and
overflowing inputs. It checks output bits, unchanged output on error, exact
status codes and kinds, all detail fields and set bits, null output precedence,
and null detail. Separate tests check every kind name and exact-capacity and
UTF-8 truncation of detail text. The integration tests run with default features and
do not claim to kill code excluded by the supplied default-feature command.
Existing private tests also check closure invocation and non-Default results.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating bound for ASCII or empty text because `end.saturating_sub(1)` stays at zero and zero is always a UTF-8 boundary. |

The original loop stops at a UTF-8 boundary, at the latest at zero. Deleting
the negation can instead stop at a split character or loop indefinitely. No
production change is made for this timeout.

Validation uses `nice -n 10`, two mutation workers and two Cargo build jobs to
obey the repository CPU limit, replacing the packet's four-worker setting.

The four new integration tests passed in 0.00 seconds total. A direct host
integration run with `--no-default-features` cannot build the configured
staticlib/cdylib without a panic handler; no configuration was changed to
bypass this. The focused no_std mutation command uses `-C=--lib` to test the
library harness: its baseline passed and the replacement was unviable.
