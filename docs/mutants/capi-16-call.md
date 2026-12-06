Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The counts classify the supplied MISSED mutant under default features; the
configuration equivalence below does not claim equivalence in an executed body.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Default features exclude this definition through `#[cfg(not(feature = "std"))]`, so the mutation cannot affect that build; enabling the definition makes the replacement unviable because `T` has no `Default` bound. |

If executed for a defaultable type, the replacement would skip the closure and
return a fabricated value. It is not semantically equivalent in that context.
Production signatures and feature selection were not changed to make it compile.

`capi/tests/mutants_16_call.rs` checks what C callers observe with default
features: f64 and f32 pressure-drop result bits against the core, zero boundaries,
invalid density and velocity, overflow, null output precedence, optional detail,
exact status and kind, all kind names, cleared numeric detail and set bits, and
zero-terminated field and reason text. Existing private helper tests already
cover closure invocation, non-Default results and exact-size UTF-8 truncation.
No production code was changed.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating limit for ASCII or empty text because `end.saturating_sub(1)` remains zero and zero is always a character boundary. |

The original loop terminates at a UTF-8 boundary, at the latest at zero. The
mutant can also stop prematurely if the initial offset splits a character.
This unbounded mutated loop was left unchanged as required.

Validation with cargo-mutants 27.1.0:

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs \
  --no-shuffle -j 2 -o target/mutants-capi-16
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs -F ':64:' \
  --no-default-features --no-shuffle -j 2 -C=--lib \
  -o target/mutants-capi-16-nostd -- mutants_16_call
```

Two workers respect the repository CPU limit. The first full sweep tested 49
mutants in four minutes: 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT, with
exit status 3. Its only MISSED and TIMEOUT entries are in the tables above.
The focused no_std sweep reports the supplied replacement as unviable.

The three new integration tests passed in 0.04 seconds total; focused Clippy
passed. All 79 existing C library unit tests passed without default features in
0.02 seconds. A host no_std integration-test attempt failed to build the static
library because that configuration lacks a panic handler; the supported no_std
library unit-test command succeeds:

```sh
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --test mutants_16_call
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --no-default-features --lib
```

The repeated full sweep tested the same 49 mutants in six minutes and returned
the same totals and exit status: 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT.
No additional MISSED mutant was reported.

The project gate is running with writable cache/runtime directories:

```sh
XDG_CACHE_HOME="$PWD/target/cache" XDG_RUNTIME_DIR="$PWD/target/runtime" \
  nice -n 10 tools/gate.sh
```

The gate exited 1 at its final XLL UDF harness: `wineserver` could not create
`/run/user/1000/wine/server-fc02-138d0c0f` because that filesystem is read-only.
It did not reach `GATE GREEN`. Workspace tests, no_std checks, formatting, Clippy,
fixture/spec checks, C smoke/examples, Go race and cross-platform checks,
WebAssembly replay, Python tests, Perl tests, Octave replay, Excel checks and
XLL build/lint checks all passed before this environmental failure.
The XLL Wine runtime harness remains unverified; no gate check was bypassed.
