Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | The default-feature mutation command excludes this body with `#[cfg(not(feature = "std"))]`, so its replacement cannot affect the tested program. |

This is equivalence only for the configured default-feature build. In an
executed no_std body, skipping the closure and fabricating a value would change
behavior. The exact replacement also requires `T: Default`, which the generic
production signature does not require; a no_std mutation check verifies this.
No production signature or feature configuration is changed.

`capi/tests/mutants_18_call.rs` compares f64 and f32 conversion exports with the
core crate for ordinary, smallest-normal, zero, negative, nonfinite and
overflowing inputs. It checks output bits, unchanged output on error, exact
status codes and kinds, all detail fields and set bits, null output precedence,
and null detail. Separate tests check every kind name and exact-capacity and
UTF-8 truncation of detail text. The integration tests run with default features and
do not claim to kill code excluded by the supplied default-feature command.
Existing private tests also check closure invocation and non-Default results.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no terminating bound for ASCII or empty text because `end.saturating_sub(1)` stays at zero and zero is always a UTF-8 boundary. |

The original loop stops at a UTF-8 boundary, at the latest at zero. Deleting
the negation can instead stop at a split character or loop indefinitely. No
production change is made for this timeout.

Validation uses `nice -n 10`, two mutation workers and two Cargo build jobs to
obey the repository CPU limit, replacing the packet's four-worker setting.

The four new integration tests passed in 0.00 seconds total. A direct host
integration run with `--no-default-features` cannot build the configured
staticlib/cdylib without a panic handler; no configuration was changed to
bypass this. The focused no_std mutation command uses `-C=--lib` to test the
library harness: its baseline passed and the replacement was unviable.

The first full cargo-mutants 27.1.0 sweep tested 49 mutants in five minutes:
42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT (exit 3). Its MISSED and TIMEOUT
entries are exactly the two entries documented above. All 79 existing no_std
library tests passed in 0.10 seconds.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs \
  --no-shuffle -j 2 -o target/mutants-capi-18
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs -F ':64:' \
  --no-default-features --no-shuffle -j 2 -C=--lib \
  -o target/mutants-capi-18-nostd -- mutants_18_call
```

The repeated full sweep tested the same 49 mutants in six minutes and returned
the same totals and exit status. There were no additional MISSED entries.

The first gate run passed all checks before the final XLL UDF harness, where
Wine could not create its server directory under read-only
`/run/user/1000/wine` (exit 1). It did not reach `GATE GREEN`. This is an
environment limitation; no gate or production code was changed.

The final gate run, started after the repeated mutation sweep, returned the
same exit 1 at the same Wine server-directory error. All earlier checks passed,
including workspace tests, both no_std targets, C smoke/examples, Go race and
cross builds, WebAssembly replay, Python and Perl tests, MATLAB/Octave replay,
Excel tests, and XLL compilation and lint. The XLL runtime harness remains
unverified; `GATE GREEN` could not be obtained in this filesystem sandbox.

```sh
XDG_CACHE_HOME="$PWD/target/cache" XDG_RUNTIME_DIR="$PWD/target/runtime" \
  nice -n 10 tools/gate.sh
```

Only the new integration test, this report and the required worker note were
authored. Production source, existing tests, dependencies and fixtures were
not changed.
