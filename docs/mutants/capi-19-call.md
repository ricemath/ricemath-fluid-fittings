Not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64`, no_std `call<T>` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | The body has `#[cfg(not(feature = "std"))]`, and the mutation command builds the default `std` feature, so this body is not compiled into the program under test. |

This is an equivalence for the default-feature build only. If the no_std body
ran, skipping the closure and returning a made-up value would change behavior.
The replacement also needs `T: Default`, and the generic signature of `call`
does not require it. So in a no_std build the mutant does not compile. The
focused no_std command below reports it as `unviable`. No production signature
or feature setting is changed.

`capi/tests/mutants_19_call.rs` checks what a C caller sees when `call` forwards a
result. It tests `rm_fluidfittings_change_k_basis` (f64 and f32) and
`rm_fluidfittings_orifice_coefficient` against the core crate. The inputs are
ordinary values, a zero K, the smallest normal value, negative, zero, NaN and
infinite arguments, and taps codes -1 to 3. For each call it checks the output
bits, that the output is unchanged on error, the exact code and kind, and all
fields and `set` bits of the detail. It also checks a non-zero result, so a
skipped closure that writes the default zero fails. Further tests check that
null output takes precedence over a bad taps code (code 1284), every kind name
for codes with position 0, 1 and 5, and the truncation of detail text at 31,
32 and 32+ bytes (UTF-8) with a nul final byte.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | The mutated loop has no limit for ASCII or empty text: `end.saturating_sub(1)` stays at 0, and 0 is always a UTF-8 boundary, so the condition stays true. |

The real loop stops at a UTF-8 boundary, at the latest at 0, because the
negated condition becomes false there. No production change is made for this
timeout.

Commands (two workers and two build jobs instead of four, to obey the CPU
limit of the repository):

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs \
  --no-shuffle -j 2 -o target/mutants-capi-19
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants \
  -p ricemath-fluid-fittings-capi -f capi/src/lib.rs -F ':64:' \
  --no-default-features --no-shuffle -j 1 -C=--lib \
  -o target/mutants-capi-19-nostd
```

The focused no_std command tested 1 mutant in 15 seconds: 1 unviable.

The first full sweep tested 49 mutants in four minutes: 42 caught, 5
unviable, 1 MISSED and 1 TIMEOUT (exit 3). Its MISSED and TIMEOUT entries are
exactly the two entries above.

The repeated full sweep, run with the new tests in place, gave the same
totals. It found no other MISSED entry. `tools/gate.sh` ended with
`GATE GREEN` (exit 0). The five new integration tests ran in 0.00 seconds in
total.
