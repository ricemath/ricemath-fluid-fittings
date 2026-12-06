Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The equivalence is limited to the default-feature build used by the supplied
mutation command; it is not semantic equivalence in an executed no_std body.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Default features exclude this function through `#[cfg(not(feature = "std"))]`, so its replacement cannot affect that build; compiling the replacement without default features requires a `T: Default` bound absent from the signature. |

For a defaultable result type, an executed replacement would skip the closure
and fabricate a value. Existing private helper tests already check invocation,
non-default results and errors. The production signature and feature selection
were left unchanged.

`capi/tests/mutants_17_call.rs` tests the exported expansion functions in f64 and
f32 against the core crate, including nonzero results, equal-diameter boundaries,
zero and reversed diameters, NaN, infinity, null output precedence and null
detail. It checks exact codes, kinds, output bits, cleared numeric detail and
set bits, and zero-terminated field and reason text. A separate test checks all
kind names, including unknown kinds and codes with an argument position.
These tests do not claim to kill a definition excluded from the default build.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating limit for ASCII or empty text: `end.saturating_sub(1)` stays at zero, which is always a character boundary. |

The original loop terminates at a UTF-8 boundary, at the latest at zero.
The mutated loop can instead stop at a split character, or run indefinitely.
No production change was made. Existing private tests cover zero and short
buffers, exact capacity, truncation and the final nul.

Validation uses two mutation workers to obey the repository CPU limit.

The first full sweep with cargo-mutants 27.1.0 tested 49 mutants in 81 seconds:
42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT (exit status 3). Its only MISSED
and TIMEOUT entries are the two table entries above.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs \
  --no-shuffle -j 2 -o target/mutants-capi-17
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs -F ':64:' \
  --no-default-features --no-shuffle -j 2 -C=--lib \
  -o target/mutants-capi-17-nostd -- mutants_17_call
```

The focused no_std sweep classified the supplied replacement as unviable.
The baseline compiled successfully. All 79 existing no_std library unit tests
also passed with `cargo test --offline --locked -j 2
-p ricemath-fluid-fittings-capi --no-default-features --lib`.
The three new integration tests passed in 0.00 seconds total.

The repeated full sweep tested the same 49 mutants in two minutes and returned
the same totals and exit status: 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT.
No additional MISSED mutant was reported. Workspace tests passed in the gate.

The gate was invoked as:

```sh
XDG_CACHE_HOME="$PWD/target/cache" XDG_RUNTIME_DIR="$PWD/target/runtime" \
  nice -n 10 tools/gate.sh
```

It exited 1 at the final XLL UDF harness under Wine: `wineserver` could not
create its server directory under `/run/user/1000/wine` because that filesystem
is read-only. It did not reach `GATE GREEN`. All preceding checks passed,
including formatting, Clippy, workspace tests, no_std checks, C smoke/examples,
Go race and cross builds, WebAssembly replay, Python and Perl tests,
MATLAB/Octave replay, Excel tests, and XLL compilation and lint checks.
The XLL runtime harness remains unverified because of this environment limit;
no gate check was bypassed and no production file was changed.
