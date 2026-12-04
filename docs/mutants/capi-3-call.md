Previously uncaught: 1; killed by this row: 0; configuration-equivalent: 1.

| Location | Mutation | Code fact |
| --- | --- | --- |
| `capi/src/lib.rs:64`, `call` | Replace body with `Ok(Ok(Default::default()))` | Equivalent in the requested default-feature run because `#[cfg(not(feature = "std"))]` excludes this function entirely. |

This is configuration equivalence, not equivalence when the function is enabled.
With `std` disabled, the exact replacement is unviable: generic `T` has no
`Default` bound, so `Default::default()` fails to compile with E0277.
The requested default-feature mutation command therefore cannot kill this
survivor with a runtime test. No production bound or feature setting is changed.

`capi/tests/mutants_3_call.rs` tests the exported expansion call in f64 and f32:
exact status, low-byte kind and kind name, all detail fields and set bits,
output bits against the core at equal and increasing diameters, errors with
unchanged output at reversed diameters, null output, and optional null detail.
These tests can also be linked directly against the real no_std rlib without
building the host static/shared libraries that require a panic handler.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop for ASCII or empty text: zero is a character boundary and `0.saturating_sub(1)` stays zero forever. |

The real loop terminates after at most the initial `end` decrements because zero
is a character boundary. The unbounded loop is introduced by the mutation;
production code is unchanged. No defect in the real implementation was found.

Validation:

- cargo-mutants 27.1.0 initial run: 49 mutants, 42 caught, 5 unviable,
  1 MISSED (the excluded `call`) and 1 TIMEOUT (`copy_text`).
- Both new tests pass under default features in 0.01 seconds and when linked
  against the real no_std rlib in 0.00 seconds.
- An isolated source copy with the exact enabled `call` replacement fails
  compilation with E0277 (`T: Default` is not satisfied).
- The no_std check builds with `cargo rustc --offline --locked -j 2
  -p ricemath-fluid-fittings-capi --no-default-features --lib --crate-type rlib`,
  then links `rustc --edition=2024 --test capi/tests/mutants_3_call.rs` using
  `--extern` for the C API and core rlibs and `-L dependency=...` for their
  artifact directories. Production source is never edited.

- Final requested mutation run: 49 mutants, 42 caught, 5 unviable,
  1 MISSED (the excluded `call`) and 1 TIMEOUT (`copy_text`); exit status 3
  reflects these documented classifications, not a failing real-code test.
- Focused Clippy with warnings denied and workspace formatting checks pass.
- Full project gate: `XDG_CACHE_HOME="$PWD/target/capi-3-cache" nice -n 10
  tools/gate.sh` exits 0 and ends with `GATE GREEN`; this includes the
  offline locked workspace tests. XLL checks are skipped by the gate because
  the Windows GNU Rust target is not installed; optional absent Excel tooling
  is also skipped. The cache override only keeps tool caches in the checkout.
