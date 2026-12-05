Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Survivor

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call` | Replace body with `Ok(Ok(Default::default()))` | The default-feature build enables `std`, so `#[cfg(not(feature = "std"))]` excludes this definition and its replacement from compilation. |

This is equivalence within the requested default-feature run only. When the
helper is enabled, the exact replacement requires `T: Default`, which its
signature does not require, and thus cannot compile. A compilable replacement
that returns a default would discard the actual core value and any error.
Production code and feature configuration are unchanged.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` in `while !text.is_char_boundary(end)` | The mutated loop has no iteration bound: for ASCII input it reaches zero, where `saturating_sub(1)` remains zero and `is_char_boundary(0)` remains true forever. |

The original loop terminates within the initial offset's number of decrements
because zero is a UTF-8 boundary. Existing private-helper tests check empty,
one-byte and exact buffers, truncation, complete UTF-8 characters and final nul
in the zero-initialized destination. The production loop is unchanged.

## Observable regression scenarios

Tests are in `capi/tests/mutants_12_call.rs`:

- Given boundary conversion inputs and dirty detail, when the f64 or f32
  `kv_to_k` export runs, then output bits equal the core result; failures
  preserve output and return exact codes and low-byte kinds, core field and
  reason, zero numeric fields and zero set bits. Scenarios:
  `given_f64_boundaries_when_called_then_conversion_matches_core` and
  `given_f32_boundaries_when_called_then_conversion_matches_core`.
- Given invalid inputs and null output, when those scenarios run, then null
  output takes priority with code 772 and kind 4; given null detail and valid
  input, the output still equals the core bits. Both scenarios also verify
  zero padding and final nul in the detail text buffers.
- Given packed codes for success, all six error kinds and an unknown kind,
  when exported decoders run, then each kind and nul-terminated name matches
  the C contract. Scenario:
  `given_packed_codes_when_decoded_then_every_kind_has_its_exact_name`.

## Validation

Mutation scans use cargo-mutants 27.1.0 and two jobs to obey the repository's
CPU limit. Both full scans tested 49 mutants each: 42 caught, 5 unviable,
1 missed and 1 timeout, matching the two tables above.

A supplemental scan with `--no-default-features`,
`--features ricemath-fluid-fittings/std`, `--re :64:5:` and
`--cargo-arg=--test=mutants_12_call` passed its baseline and classified the
exact replacement as unviable.

All three new tests pass in both feature configurations, taking under 0.04
seconds total. Formatting, workspace Clippy with warnings denied, lint checks
and workspace tests pass.

The unchanged gate was run with writable `XDG_CACHE_HOME` and
`XDG_RUNTIME_DIR` under `target/`. It passed all preceding checks, including
Go race tests and cross builds, WebAssembly replay, 6237 Python tests, 746 Perl
tests, MATLAB replay with zero differences, Excel tests, and XLL cross build
and lint. It exited 1 at the final XLL UDF harness because Wine could not
create its server directory under the read-only `/run/user/1000/wine`.
The gate did not print `GATE GREEN`; that harness requires an environment
with a writable Wine server directory. No check was bypassed.
