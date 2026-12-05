Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Survivor

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call` | Replace the body with `Ok(Ok(Default::default()))` | The default-feature build enables `std`, excluding this `#[cfg(not(feature = "std"))]` definition and its replacement from the compiled library. |

This is equivalence only for the requested default-feature run, not equivalence
of the two implementations when compiled. Without the C API's `std` feature,
the replacement requires `T: Default`, absent from the generic signature, so
it is unviable. Returning a default value would otherwise lose both the core
result and its errors. No production code or feature configuration is changed.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no iteration limit: ASCII input reaches zero, where `saturating_sub(1)` stays zero and `is_char_boundary(0)` stays true forever. |

The original loop stops at a UTF-8 boundary, including zero, after at most the
initial offset's number of decrements. Its existing unit tests cover zero and
one-byte buffers, exact fits, ASCII truncation and multibyte truncation. The
mutation removes that termination guarantee; this row does not change the loop.

## Regression tests

`capi/tests/mutants_11_call.rs` checks the following observable outcomes:

- Given reused output and dirty detail, when pressure-drop calls use signed zero
  velocity, nonzero velocity, zero density, overflow, NaN or negative velocity,
  then f64 and f32 results match the core bits; failures preserve output and
  return exact codes, kinds, field, reason and zero numeric fields and set bits.
  Tests: `given_f64_boundaries_when_called_then_pressure_matches_core` and
  `given_f32_boundaries_when_called_then_pressure_matches_core`.
- Given null output and invalid density, when those tests call the export, then
  null-pointer code 1028 and kind 4 take priority and detail names `out`;
  given null detail, a subsequent valid call still writes the core result.
- Given packed codes for success, all six error kinds and an unknown kind, when
  the exported decoders run, then the exact numeric kinds and nul-terminated
  names match the API contract.
  Test: `given_all_kinds_when_packed_then_exported_decoders_return_exact_names`.

Each detail check includes the exact buffer contents, zero padding and final
nul in both fixed-size text arrays. The tests run in the default configuration
and with the C API's `std` feature disabled; the latter enables only the core
crate's `std` feature to supply the host runtime.

## Validation

cargo-mutants 27.1.0 runs use two jobs to respect the repository CPU limit.
The first full run tested 49 mutations: 42 caught, 5 unviable, 1 missed and
1 timeout. The missed and timeout entries match the two tables above.

A supplemental run with `--no-default-features`,
`--features ricemath-fluid-fittings/std`, `--re :64:5:` and
`--cargo-arg=--test=mutants_11_call` passed its baseline and classified the
exact replacement as unviable.

All three new tests pass in both feature configurations in 0.00 seconds.
`cargo test --offline --locked --workspace -j 2`, default-feature C API Clippy
with warnings denied, formatting and whitespace checks pass. A supplemental
no_std Clippy check fails on the existing `clippy::unnecessary_wraps` lint
at `capi/src/lib.rs:63`; that production helper is outside this row's scope.
The second full mutation run and project gate results will be recorded below.
