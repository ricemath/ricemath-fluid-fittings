Previously uncaught: 1; killed by this row: 0; configuration-equivalent: 1.

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:63–64`, `call` | Replace body with `Ok(Ok(Default::default()))` | Configuration-equivalent in the requested default-feature run because `#[cfg(not(feature = "std"))]` excludes the entire function. |

This is equivalence only in that configuration. When the function is enabled,
the exact replacement is unviable: generic `T` has no `Default` bound, causing
E0277. Adding a bound to make the mutation compile would change production
code and is outside this row.

`capi/tests/mutants_4_call.rs` checks pressure-drop exports for f64 and f32:
nonzero results and exact zero boundaries match the core result bits; invalid
zero density preserves the core field and reason and leaves output untouched;
null output takes precedence over invalid density; null detail permits normal
computation. Every call checks exact numeric status, low-byte kind, exported
kind name, every detail field, zero set bits, and nul padding where applicable.
A separate test checks every exported kind name with and without position bits.
Existing `tests::text_copy_zero_short_and_exact_buffers` covers zero, short,
exact-length and UTF-8 text buffers, including final nul storage.

| Timeout location | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:139`, `copy_text` | Delete `!` from `while !text.is_char_boundary(end)` | No limit stops the mutated loop for ASCII or empty text: zero is a character boundary and `0.saturating_sub(1)` stays zero forever. |

The real loop stops after at most the initial `end` decrements because zero is
a character boundary. Production code is unchanged. No real-code defect was
identified.

Validation results will be recorded after the runs finish. Mutation runs use
`nice -n 10` and `-j 2` to obey the repository CPU limit.
