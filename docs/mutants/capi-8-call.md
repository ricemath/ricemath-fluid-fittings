Previously uncaught: 1; killed by this row: 0; equivalent in the default-feature run: 1.

## Surviving mutation

| Location | Mutation | Reason |
| --- | --- | --- |
| `capi/src/lib.rs:64:5`, `call`, `#[cfg(not(feature = "std"))]` | Replace body with `Ok(Ok(Default::default()))` | The default-feature run enables `std`, so conditional compilation removes this definition from the tested library, and no test can see it. |

With `std` disabled the exact replacement does not compile: `call<T>` has no `T: Default` bound
(error E0277), so it is also unviable there. Production code is unchanged.

## Regression tests

`capi/tests/mutants_8_call.rs` calls exported functions and compares output bits with the core
crate: a valid call (output and zeroed detail), the rejected zero boundary (code 257, output
unchanged) and packed error kinds with their exact names.

## Timeout

| Location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139:11`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop: an ASCII offset is a character boundary, and once `end.saturating_sub(1)` reaches zero it stays zero while the condition holds. |

The original loop ends because it lowers `end` to a UTF-8 boundary, and zero is always a boundary.
Existing tests already reach the mutated loop, so the mutant is detected as a timeout. Production
code is unchanged; the location is reported here for the owner.

## Validation

Two runs with cargo-mutants 27.1.0 and two jobs (the repository CPU limit) each
tested 49 mutations: 42 caught, 5 unviable, 1 missed and 1 timeout. The missed mutation and
the timeout are the two entries above. The exported kind-name regression covers all
six documented error kinds.

The focused regression tests and workspace tests pass, including formatting and
Clippy. The gate passes all stages before the XLL Wine harness, where Wine cannot
create its server directory under read-only `/run/user/1000/wine`. Supplying a
writable `XDG_RUNTIME_DIR` does not change that Wine path. The full gate therefore
requires a writable Wine runtime directory to finish; it has not reported
`GATE GREEN` in this validation environment.
