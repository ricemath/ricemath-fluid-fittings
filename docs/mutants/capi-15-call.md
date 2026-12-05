Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

These counts classify the supplied MISSED mutant under the requested default
features, separately from the timeout.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Configuration-equivalent under default features because `#[cfg(not(feature = "std"))]` excludes this definition; enabling it makes the literal replacement unviable because `T` has no `Default` bound. |

The replacement is not semantically equivalent when executed: it discards the
closure and its result. No production signature or feature configuration was
changed to make the mutant compile. The helper regression test runs in both
feature modes and checks one invocation, a nonzero result and an error result.
The integration tests compare exported f32 and f64 valve results with the core,
including zero, invalid inputs, null output and null detail, checking output bits,
exact codes, all kind names, cleared numeric fields and nul-terminated text.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` in `while !text.is_char_boundary(end)` | The mutant has no terminating limit for ASCII or empty text: `end.saturating_sub(1)` stays at zero, and zero is always a character boundary. |

The original loop stops at a UTF-8 boundary, at the latest at zero. The mutant
can also return prematurely when its initial offset splits a character. No
production code was changed for this potentially unbounded mutated loop.

## Validation

All four new tests pass in 0.00 seconds per focused run. The helper test also
passes without default features:

```sh
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --test mutants_15_call
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --no-default-features --lib mutants_15_call
```

The focused mutation check with cargo-mutants 27.1.0 reports one unviable mutant:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-fittings-capi \
  -f capi/src/lib.rs -F ':64:' --no-default-features --no-shuffle -j 2 \
  -C=--lib -o target/mutants-capi-15-nostd -- mutants_15_call
```

The initial full sweep tested 49 mutants: 42 caught, 5 unviable, 1 MISSED
(the cfg-excluded call replacement) and 1 TIMEOUT (the inverted text loop).
Both findings are listed above. Its exit status is 3 because of these findings.
The requested full command is:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-fittings-capi \
  -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-15
```

The repeated full sweep returned the same totals: 49 tested, 42 caught,
5 unviable, 1 MISSED and 1 TIMEOUT. No other MISSED mutant was reported.

The full gate was run with writable cache and runtime directories:

```sh
XDG_CACHE_HOME="$PWD/target/cache" XDG_RUNTIME_DIR="$PWD/target/runtime" \
  nice -n 10 tools/gate.sh
```

Workspace tests, Clippy, formatting, fixture/spec checks, host and embedded
no_std checks, documentation, C smoke tests, Go checks, WebAssembly replay,
Python binding tests, Perl tests, MATLAB/Octave replay, Excel tests and XLL
build/lint checks passed.

The gate exited 1 at the XLL UDF harness: `wineserver` tried to create
`/run/user/1000/wine` on a read-only filesystem despite the
writable runtime directory supplied to the process. It did not reach
`GATE GREEN`. The XLL Wine harness remains unverified in this environment.
No gate check or production implementation was changed to bypass the failure.
