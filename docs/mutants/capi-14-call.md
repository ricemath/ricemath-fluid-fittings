Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The counts classify the supplied MISSED mutant, separately from the timeout.

| Location | Mutation | Classification and checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Configuration-equivalent with default features because `#[cfg(not(feature = "std"))]` excludes the function; without default features the exact replacement cannot compile because `T` has no `Default` bound. |

The replacement is not equivalent when executed: it would discard the closure's
result and side effects. Tests cannot execute cfg-excluded code. No production
code or generic bound was changed to make the literal mutant compile.

`capi/tests/mutants_14_call.rs` compares exported expansion results with the core
for f32 and f64, including equal diameters, zero diameters, null output and null
detail. It checks result bits, preserved output on errors, exact status codes,
all kind names, zeroed numeric detail fields and nul-terminated field/reason text.
The `mutants_14_call` unit module checks that the helper runs a closure exactly
once, forwards a non-Default value and a core error, and copies text into empty,
one-byte, truncated and exact-length buffers without splitting UTF-8 characters.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutant has no terminating limit for ASCII or empty text because `end.saturating_sub(1)` remains zero and zero is always a character boundary. |

The original loop stops at a UTF-8 boundary, at the latest at zero. The mutation
can instead stop prematurely when the initial offset is inside a character.
The potentially unbounded mutated loop is reported without changing production
code.

## Validation

All commands use `nice -n 10` and two jobs to obey the repository CPU limit.
The full sweep command therefore uses `-j 2` in place of the packet's `-j 4`:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-fittings-capi \
  -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-14
```

The no-default-feature proof uses only unit tests because host static/shared
no_std artifacts require a panic handler:

```sh
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --no-default-features --lib mutants_14_call
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-fittings-capi \
  -f capi/src/lib.rs -F ':64:' --no-default-features --no-shuffle -j 2 \
  -C=--lib -o target/mutants-capi-14-nostd -- mutants_14_call
```

The initial sweep tested 49 mutants: 42 caught, 5 unviable, 1 MISSED (the
cfg-excluded call replacement) and 1 TIMEOUT (the inverted text loop). The
focused no-default-feature sweep classified the single call replacement as
unviable. All five new tests passed in 0.00 seconds per focused run, and
Clippy passed for all C API targets. The repeated full sweep returned the same
totals: 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT out of 49 mutants.
The gate was run with `XDG_CACHE_HOME="$PWD/target/cache"` to keep tool caches
inside the writable checkout. Workspace Rust tests, host and embedded no_std
checks, documentation checks, C smoke tests, Go checks, WebAssembly replay,
Python tests, Perl tests, MATLAB replay, Excel tests, and the XLL cross-build
and lint checks passed.

The gate exited 1 at the XLL UDF harness: `wineserver` could not create its
server directory under read-only `/run/user/1000/wine`. It did not reach
`GATE GREEN`. The Wine harness remains unverified in this environment; no
checks, gate code or production code were changed to bypass the failure.
