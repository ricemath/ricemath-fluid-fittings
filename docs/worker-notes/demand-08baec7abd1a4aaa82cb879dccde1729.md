# Worker notes: FFIT-CAPI-MUTANTS-20-CALL

Plan: kill the `call` mutant (capi/src/lib.rs:64, replace with Ok(Ok(Default::default()))) with a test in
capi/tests/mutants_20_call.rs that checks an exported function returns the core result, not a default.
Check the copy_text `!` TIMEOUT for a loop limit and record both in docs/mutants/capi-20-call.md.
Then run the focused tests and tools/gate.sh.

- read capi/src/lib.rs call and copy_text; next write tests.
- line 64 is the no_std body (cfg not std): same as row 19, equivalent in the default build.
- wrote capi/tests/mutants_20_call.rs (6 tests, pass) and docs/mutants/capi-20-call.md.
- cargo mutants and tools/gate.sh were refused by the permission check; ran fmt, clippy -D warnings, workspace tests instead.
- last: committed; the gate and the mutation sweep remain for the factory to run.
