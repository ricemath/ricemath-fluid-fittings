Previously uncaught: 1; killed by this row: 0; configuration-equivalent: 1.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:63–64`, `call` | Replace body with `Ok(Ok(Default::default()))` | Equivalent in the requested default-feature run because `#[cfg(not(feature = "std"))]` excludes the entire function. |

This classification applies only to the requested configuration. When enabled,
the exact replacement is unviable: generic `T` has no `Default` bound, so it
fails compilation with E0277. A test cannot observe an excluded function; no
production bound or feature configuration is changed to enable the mutant.

`capi/tests/mutants_6_call.rs` scenarios `expansion_call_f64` and
`expansion_call_f32` check the exported sudden-expansion functions:

- Given a strict expansion or equal diameters, when called through C, then
  output bits equal the core result and every old detail field clears.
- Given either diameter at its excluded zero bound or reversed diameters,
  when called through C, then the exact code, kind, kind name, field and
  reason match the core error contract and output bits remain untouched.
- Given null output and invalid diameters, when called, then the pointer
  error takes priority; given null detail, the normal result still arrives.

Every call checks zero set bits, all numeric detail fields, and copied texts
including all nul padding. Existing `every_exported_kind_name_and_mask` in
`capi/tests/mutants_4_call.rs` checks every kind and name; existing
`tests::text_copy_zero_short_and_exact_buffers` in `capi/src/lib.rs` checks
zero, short, exact-length and UTF-8 buffers, including final nul storage.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop on ASCII or empty text because zero is a character boundary and `0.saturating_sub(1)` remains zero forever. |

The real loop terminates after at most the initial `end` decrements because
zero is a character boundary. No real-code defect was identified, and no
production code is changed.

Validation uses `nice -n 10` and `-j 2` to follow the repository CPU limit.
The no_std path is tested by building its rlib with `cargo rustc --offline
--locked -j 2 -p ricemath-fluid-fittings-capi --no-default-features --lib
--crate-type rlib --target-dir target/capi-6-nostd`, then linking the new
integration test with `rustc --test` against the resulting C API and core
rlibs. This avoids host static/shared panic-handler requirements.

- Both new tests pass with default features and with the directly linked
  real no_std rlib (0.00 seconds total in each configuration).
- Compiling an isolated source copy with the exact enabled replacement
  fails with E0277 (`T: Default` is not satisfied).
- Focused Clippy with warnings denied and rustfmt checks pass.
- Final cargo-mutants 27.1.0 scan: 49 tested, 42 caught, 5 unviable,
  1 MISSED (the excluded `call`) and 1 TIMEOUT (`copy_text`); exit status 3.
  Every MISSED result is classified in the table above. The initial scan
  overlapped correction of a test expectation and reported 43 caught,
  5 unviable and 1 timeout; the clean final scan is authoritative.
- Full gate: all checks through XLL cross-build and lint pass, including
  offline locked workspace tests and the embedded no_std static library.
  The final XLL harness cannot start: Wine reports
  `wineserver: mkdir /run/user/1000/wine/server-802-1520e59: Read-only file system`.
  The gate exits 1 without `GATE GREEN`. Retrying with `XDG_RUNTIME_DIR`
  under `target/`, and invoking the harness with that variable unset and
  `TMPDIR` under `target/`, both produce the same failure. No gate or
  production code was changed to bypass the unavailable runtime storage.
- Gate command: `XDG_RUNTIME_DIR="$PWD/target/capi-6-runtime"
  XDG_CACHE_HOME="$PWD/target/capi-6-cache" nice -n 10 tools/gate.sh`.
  Excel add-in generation, manifest and build steps are skipped by the
  configured gate because their files are absent; executed preceding checks pass.
