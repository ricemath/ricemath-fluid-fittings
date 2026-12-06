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

Validation results will be recorded after the running checks finish.
