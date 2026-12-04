Previously uncaught: 1; killed by this row: 0; configuration-equivalent: 1.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:63–64`, `call` | Replace body with `Ok(Ok(Default::default()))` | Configuration-equivalent in the requested default-feature run because `#[cfg(not(feature = "std"))]` excludes the entire function. |

This is equivalence only in that configuration. When the function is enabled,
the exact replacement is unviable: generic `T` has no `Default` bound, causing
E0277. Adding a bound to make the mutation compile would change production
code and is outside this row.

`capi/tests/mutants_4_call.rs` checks pressure-drop exports for f64 and f32:
nonzero results and exact zero boundaries match the core result bits; invalid
zero density preserves the core field and reason and leaves output untouched;
null output takes precedence over invalid density; null detail permits normal
computation. Every call checks exact numeric status, low-byte kind, exported
kind name, every detail field, zero set bits, and nul padding where applicable.
A separate test checks every exported kind name with and without position bits.
Existing `tests::text_copy_zero_short_and_exact_buffers` covers zero, short,
exact-length and UTF-8 text buffers, including final nul storage.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop for ASCII or empty text: zero is a character boundary and `0.saturating_sub(1)` stays zero forever. |

The real loop stops after at most the initial `end` decrements because zero is
a character boundary. Production code is unchanged. No real-code defect was
identified.

Validation:

- Three focused tests pass under default features (0.05 seconds total) and
  against the directly linked real `no_std` rlib (0.00 seconds total).
- Build the latter with `cargo rustc --offline --locked -j 2
  -p ricemath-fluid-fittings-capi --no-default-features --lib --crate-type rlib
  --target-dir target/capi-4-nostd`, then compile the test with `rustc --test`,
  passing the C API and core rlibs via `--extern` and their artifact directories
  via `-L dependency=...`. This avoids host static/shared library panic-handler
  requirements without changing the crate.
- An isolated copy with the exact enabled replacement fails compilation with
  E0277 (`T: Default` is not satisfied); production source remains untouched.
- Focused Clippy with warnings denied passes.
- Mutation runs use `nice -n 10` and `-j 2` to obey the repository CPU limit.
- Initial cargo-mutants 27.1.0 run: 49 tested, 42 caught, 5 unviable,
  1 MISSED (`call`) and 1 TIMEOUT (`copy_text`); exit status 3 reflects the
  documented classifications. The repeat run checks the final test file.
- Final cargo-mutants 27.1.0 run: 49 tested, 42 caught, 5 unviable,
  1 MISSED (the configuration-equivalent `call`) and 1 TIMEOUT (`copy_text`),
  exit status 3. No additional MISSED mutant requires classification.
- Full gate: `XDG_CACHE_HOME="$PWD/target/capi-4-cache" nice -n 10
  tools/gate.sh` exits 0 and ends with `GATE GREEN`, including offline locked
  workspace tests. The cache override keeps tool caches within the checkout.
  Unavailable embedded, WebAssembly and Windows GNU targets and absent Excel
  add-in tooling are skipped by the configured gate.
