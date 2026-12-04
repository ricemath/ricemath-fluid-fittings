Previously uncaught: 1; killed by this row: 0; configuration-equivalent: 1.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, `call` | Replace body with `Ok(Ok(Default::default()))` | Equivalent in the requested default-feature run because `#[cfg(not(feature = "std"))]` excludes the function. |

This is equivalence for the requested configuration only. With `std` disabled,
the exact replacement is unviable: generic `T` has no `Default` bound, so the
replacement fails compilation with E0277. A test cannot distinguish code that
is excluded from the build. No production bound or feature setting is changed.

`capi/tests/mutants_5_call.rs`, scenarios `conversion_call_f64` and
`conversion_call_f32`, checks the exported Kv-to-Cv conversion against the core:

- Given positive normal inputs, including the smallest positive normal value,
  when converted through C, then result bits match the core and every old
  detail field clears.
- Given the excluded zero bound or an input whose conversion overflows,
  when converted through C, then the exact status, kind, kind name, field,
  reason and zero set bits match the error contract and output bits stay intact.
- Given null output and invalid input, when called, then the pointer error
  takes precedence; given null detail and valid input, the core result arrives.

All copied detail texts are checked byte for byte, including nul padding.
Existing `tests::text_copy_zero_short_and_exact_buffers` in `capi/src/lib.rs`
covers zero, short, exact-length and UTF-8 buffers. Existing integration tests
check every exported error kind and name; those files are unchanged.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop for ASCII or empty text because zero is a character boundary and `0.saturating_sub(1)` remains zero. |

The real loop terminates after at most the initial `end` decrements because
zero is a character boundary. The mutation introduces the unbounded loop;
no defect in the real implementation was found. Production source is unchanged.

Validation:

- Both new tests pass with default features (0.00 seconds total).
- Build the real no_std rlib with `cargo rustc --offline --locked -j 2
  -p ricemath-fluid-fittings-capi --no-default-features --lib --crate-type rlib
  --target-dir target/capi-5-nostd`, then link the new tests with `rustc --test`,
  using `--extern` for the C API and core rlibs and `-L dependency=...` for
  artifact directories. This avoids host static/shared panic-handler requirements.
- The exact enabled mutation is checked in a source copy under `target/`,
  leaving the original source unchanged.
- Mutation runs use `nice -n 10` and `-j 2` to obey the repository CPU limit.
- Both direct no_std tests pass (0.00 seconds total); the exact enabled
  replacement fails with E0277 (`T: Default` is not satisfied).
- Focused Clippy with warnings denied passes.
- Initial cargo-mutants 27.1.0 run: 49 tested, 42 caught, 5 unviable,
  1 MISSED (the excluded `call`) and 1 TIMEOUT (`copy_text`); exit status 3
  reflects the documented classifications.
- Final cargo-mutants 27.1.0 run: 49 tested, 42 caught, 5 unviable,
  1 MISSED (the excluded `call`) and 1 TIMEOUT (`copy_text`); exit status 3.
  No additional MISSED mutant needs classification.
- Full project gate: `XDG_CACHE_HOME="$PWD/target/capi-5-cache" nice -n 10
  tools/gate.sh` exits 0 and ends with `GATE GREEN`, including offline locked
  workspace tests. Missing Excel add-in files and the Windows GNU Rust target
  are skipped by the configured gate. All executed checks pass.
