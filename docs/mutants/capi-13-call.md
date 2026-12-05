Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

The counts refer to the single supplied MISSED mutant, not the separate timeout.

| Location | Mutation | Classification and checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Equivalent under the requested default-feature test configuration because `#[cfg(not(feature = "std"))]` excludes this entire function; with `std` disabled the replacement is unviable because unconstrained `T` does not implement `Default`. |

This is configuration equivalence, not equivalence of executing the replacement:
returning a default value instead of calling the closure would discard both its
result and its effects. No test can execute a cfg-excluded function, and the exact
replacement cannot compile when that function is included. No production code
was changed to make the mutation compile.

The new `capi/tests/mutants_13_call.rs` tests exercise exported f32 and f64 calls,
compare output bits with the core result, preserve output on errors, check exact
status codes, every kind/name pair, zeroed detail fields, and null pointers.
The `mutants_13_call` unit module in `capi/src/lib.rs` checks that the closure runs
once and forwards successes and errors, plus zero-length, one-byte, exact-length,
truncated and UTF-8-boundary text copies in zeroed buffers. An explicit test-only
`std` import lets the existing thread test compile with library features disabled.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No terminating limit in the mutant: with ASCII or empty text, `end` reaches zero via `saturating_sub(1)`, zero remains a character boundary, and the mutated condition stays true forever. |

The original loop terminates: `end` starts at or below the text length, decreases
while inside a UTF-8 character, and stops at a character boundary, including zero.
The mutant can also exit early when `end` initially lies inside a character.
Production code is unchanged; the unbounded mutated loop is reported for review.

## Validation

Commands use `nice -n 10` and two jobs, as required by `AGENTS.md`.
The full mutation command is the packet command with `-j 2` instead of `-j 4`.
The initial run tested 49 mutants: 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT.
It reports the cfg-excluded `call` replacement as MISSED and the inverted
`copy_text` loop as TIMEOUT (automatic test timeout: 20 seconds).

The focused no-default-feature mutation check uses:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-fittings-capi \
  -f capi/src/lib.rs -F ':64:' --no-default-features --no-shuffle -j 2 \
  -C=--lib -o target/mutants-capi-13-nostd-proof -- mutants_13_call
```

It reports one unviable mutant (`T: Default` is not satisfied).
Host no-default-feature integration builds additionally require a panic handler
for the C static/shared artifacts, so the focused no_std check uses unit tests:

```sh
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --no-default-features --lib mutants_13_call
cargo test --offline --locked -j 2 -p ricemath-fluid-fittings-capi \
  --test mutants_13_call
```

The new tests pass in 0.00 seconds per focused run.

An additional host no-default-feature Clippy check cannot pass: existing C
artifact panic-handler requirements and `call`'s `unnecessary_wraps` lint are
outside this test-only row; the project gate uses default-feature Clippy.

The repeated full sweep gives the same totals: 49 tested, 42 caught, 5 unviable,
1 MISSED and 1 TIMEOUT. The final gate uses `XDG_CACHE_HOME` under `target/`
because the default Staticcheck cache is read-only in this environment.

The final gate passes every step before the XLL Wine harness, including workspace
Rust tests, Clippy, C smoke tests, the embedded no_std build, and binding tests.
It exits 1 at the Wine harness because `wineserver` cannot create its directory
under read-only `/run/user/1000/wine`. An attempted `XDG_RUNTIME_DIR` override to
a mode-700 directory under `target/` does not change Wine's selected path.
The gate therefore has **not** reached `GATE GREEN`; the XLL Wine harness remains
unverified in this environment. No checks or production code were changed.
