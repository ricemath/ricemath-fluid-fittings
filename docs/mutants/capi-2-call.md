Previously uncaught: 2; killed by this row: 1; equivalent in the requested default-feature run: 1.

| Location (original lines) | Mutation | Result and code fact |
| --- | --- | --- |
| `capi/src/lib.rs:63–64`, `call`, `#[cfg(not(feature = "std"))]` | Replace body with `Ok(Ok(Default::default()))` | Configuration-equivalent: the default `std` feature excludes this entire function, so changing its body cannot affect that build. |
| `capi/src/lib.rs:445`, `VERSION_LEN` | Replace `VERSION.len() + 1` with `VERSION.len() * 1` | Killed by `tests::version_storage_includes_the_final_nul`: the array must have one more byte than the core version text to store its final nul. |

The version test also checks that the exported pointer refers to the checked
storage and that its C string has exactly the core version bytes.

The `call` mutation is not equivalent across feature configurations: when enabled,
its exact replacement is unviable because generic `T` has no `Default` bound
(Rust error E0277). No bound or production code was changed to make it compile.
The default-feature mutation run still reports it as MISSED; this is a feature
coverage artifact, not evidence that returning a default value is correct.

`capi/tests/mutants_2_call.rs` checks both f32 and f64 through the exported
functions: exact status, kind and kind name; every detail field and zero set bits;
output bits against the core; zero at the excluded input bound; overflow;
null output; and optional null detail. The existing
`capi/tests/mutants_1_call_error.rs` checks exported names and masks for every kind.
The new private text test covers empty, zero-length, one-byte, exact-length and
truncated buffers, including UTF-8 boundaries and the final nul in zeroed storage
(the same precondition used by `Fault::detail`).

Validation:

- Initial cargo-mutants 27.1.0 run: 49 mutants, 2 MISSED, 41 caught,
  5 unviable, 1 TIMEOUT.
- Final cargo-mutants run: 49 mutants, 1 MISSED (the excluded `call`),
  42 caught, 5 unviable, 1 TIMEOUT (`copy_text`).
- The version mutation was also compiled in an isolated test copy: the new
  storage assertion failed with actual length 5 versus required length 6.
- Both new exported caller tests pass against the real default build and a
  `no_std` rlib, in 0.00 seconds of reported test time.
- Host `cargo test -p ricemath-fluid-fittings-capi --no-default-features
  --test mutants_2_call` cannot build the static/shared artifacts without a
  panic handler. Instead, `cargo rustc --offline --locked -j 2
  -p ricemath-fluid-fittings-capi --no-default-features --lib --crate-type rlib`
  builds the real library, and `rustc --edition=2024 --test
  capi/tests/mutants_2_call.rs` links it and the core rlib with `--extern` and
  their dependency directories with `-L dependency=...`.
- Mutation runs use `nice -n 10` and `-j 2` to obey the repository CPU limit.
- Continuation verification with cargo-mutants 27.1.0: 49 mutants, 1 MISSED
  (the excluded `call`), 41 caught, 5 unviable and 2 TIMEOUTs (`copy_text`
  and `finish`); the automatically selected test timeout was 20 seconds.
- The continuation's default and directly linked `no_std` caller tests both
  pass in 0.00 seconds. The full gate exits 0 and ends with `GATE GREEN` when
  run as `XDG_CACHE_HOME="$PWD/target/capi-2-cache" nice -n 10 tools/gate.sh`;
  the cache override keeps staticcheck writes inside the writable checkout.

Timeout review:

| Location | Mutation | Loop bound |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No iteration limit: with ASCII or empty text the mutated loop reaches zero, `saturating_sub(1)` keeps it there, and zero is always a character boundary, so it never terminates. |
| `capi/src/lib.rs:166`, `finish` | Delete `!` from `if !detail.is_null()` | No loop exists in `finish`; the mutation permits a null-pointer write and skips writes to nonnull detail pointers, so this additional observed timeout does not introduce an unbounded loop. |

The real loop stops at a character boundary, including zero, after at most the
initial `end` decrements. Production code is unchanged; the unbounded loop is
introduced by the mutation. No defect in the real implementation was found.
