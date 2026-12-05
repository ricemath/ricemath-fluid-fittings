Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Surviving mutation

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call`, `#[cfg(not(feature = "std"))]` | Replace body with `Ok(Ok(Default::default()))` | The specified default-feature run enables `std`, so conditional compilation removes this entire definition and its mutation from the tested library. |

This is equivalence for the specified feature configuration, not a claim that returning a default
value implements the helper's contract. With `std` disabled, the exact replacement is unviable:
`call<T>` has no `T: Default` bound, so `Default::default()` fails to type-check. Production code
does not need a change. A test cannot observe a definition excluded from its build.

## Regression tests

`capi/tests/mutants_7_call.rs` exercises exported functions and compares their output bits and
invalid-input details with the core crate. It checks f64 and f32 results, a small positive input,
the rejected zero boundary, negative and NaN inputs, unchanged output on failure, null output,
all numeric detail fields and set bits, text padding and final nul, and packed error kinds and
their exact names. Each test name states its Given / When / Then behavior.

The integration tests can also link against a no-default-features rlib. Ordinary host
`cargo test -p ricemath-fluid-fittings-capi --no-default-features` cannot build the configured
static/shared artifacts without a panic handler; the existing unit tests also refer to `std`.
No production configuration or existing test was changed to work around these limitations.

All four new tests pass in both the default build and an independently linked no-default-features
rlib build, each suite finishing in 0.00 seconds. The latter library is built with
`cargo rustc --offline --locked -j 2 -p ricemath-fluid-fittings-capi --no-default-features --lib --crate-type rlib`;
the integration test is compiled with `rustc --test` against that rlib and its core dependency.
Compiling the exact mutated source as a no-default-features rlib separately confirms error E0277
(`T: Default` is not satisfied), without changing the checked-out production source.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating limit: every ASCII offset is a character boundary, and after `end.saturating_sub(1)` reaches zero it stays zero while the condition remains true. |

The original loop terminates because it decreases `end` until a UTF-8 boundary, and zero is always
a boundary. The unchanged `text_copy_zero_short_and_exact_buffers` test already reaches the
mutated infinite loop. Production code is unchanged; this timeout is not an equivalent mutant.

## Validation

Both full mutation runs use cargo-mutants 27.1.0, offline, with `--no-shuffle` and output under
`target/mutants-capi-7`. They use `-j 2` to obey the repository CPU limit. The initial run reports
49 mutants: 42 caught, 5 unviable, 1 missed (the inactive definition above), and 1 timeout
(the loop above). The final run reports the same counts. The automatic test timeout is 20 seconds.

`tools/gate.sh` passes workspace tests (including all four new tests), Clippy, formatting,
core no_std tests, C builds and smoke tests, Go checks, WebAssembly replay, Python and Perl
tests, MATLAB replay, Excel tests, and XLL cross compilation and lint. It then stops at the
Wine harness because wineserver cannot create its socket directory under `/run/user/1001/wine`
on the read-only filesystem. Redirecting cache directories fixes the earlier staticcheck cache
failure; redirecting `XDG_RUNTIME_DIR` does not change Wine's socket path. The full gate does
not reach `GATE GREEN` in this environment. No gate configuration was changed or check skipped.
