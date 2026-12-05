Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Survivor

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call` | Replace the body with `Ok(Ok(Default::default()))` | The default-feature build enables `std`, so `#[cfg(not(feature = "std"))]` excludes this definition and its replacement from the compiled library. |

This equivalence applies only to the requested default-feature run. It does not
mean returning a default value implements `call` correctly. In a build that
includes this definition, the exact replacement requires `T: Default`, which
the generic signature does not provide; it is therefore unviable.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` in `while !text.is_char_boundary(end)` | The mutated loop has no iteration limit: for ASCII input it reaches offset zero, where `saturating_sub(1)` remains zero and `is_char_boundary(0)` remains true forever. |

The original loop stops at a UTF-8 boundary, including zero. Production code
is unchanged. Existing unit tests already cover empty and one-byte buffers,
exact fits, ASCII truncation, and truncation inside multibyte characters.
Adding another such test cannot make the mutated loop terminate.

## Regression tests

`capi/tests/mutants_10_call.rs` proves these observable outcomes:

- Given a reused output and dirty detail, when f64 or f32 calls alternate between
  valid values, overflow, signed zero, NaN, and infinity, then success matches
  the core result bits and clears every detail field; errors return exact codes
  and kinds, preserve output bits, and report the core field and reason.
  Tests: `given_f64_sequence_when_called_then_results_match_core` and
  `given_f32_sequence_when_called_then_results_match_core`.
- Given an invalid input and null output, when the exported function runs, then
  null-output code 516 and kind 4 take priority and all detail fields are checked.
  Test: `given_null_output_and_invalid_input_when_called_then_null_error_takes_priority`.
- Given packed codes, when the exported decoders run, then every documented kind,
  success, and an unknown kind have the exact numeric kind and C string name.
  Test: `given_packed_codes_when_named_then_all_kinds_have_exact_c_strings`.

## Validation

Validation uses cargo-mutants 27.1.0 and two jobs rather than four to obey the
repository CPU limit. Both full runs tested 49 mutations each: 42 caught,
5 unviable, 1 missed, and 1 timeout. The missed and timeout entries are exactly
the two entries documented above.

A supplemental run with `--no-default-features`,
`--features ricemath-fluid-fittings/std`, `--re :64:5:`, and
`--cargo-arg=--test=mutants_10_call` passed its baseline and classified the
exact replacement as unviable. The dependency feature supplies the host runtime
without enabling the C API's `std` feature.

All four new tests pass in both feature configurations (0.00 seconds with
defaults, 0.07 seconds for the complete test binary without C API `std`).
C API Clippy with warnings denied, formatting, and whitespace checks pass.

The full `tools/gate.sh` run passes workspace tests, no-default-feature tests,
lint, documentation, embedded builds, C smoke tests and examples, Go checks,
WebAssembly replay, Python tests, Perl tests, MATLAB replay, Excel checks,
and XLL cross compilation and lint. It then exits 1 at the final XLL Wine
harness: Wine cannot create its server directory under `/run/user/1001/wine`
because the filesystem is read-only. Writable cache and runtime directories
under `target/` do not redirect that Wine server path. The gate does not print
`GATE GREEN`; the final harness still needs an environment with a writable
Wine runtime directory. No gate checks or production code were changed.
