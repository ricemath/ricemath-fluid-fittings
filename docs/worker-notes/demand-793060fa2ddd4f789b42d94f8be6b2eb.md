Implement the C header generator and smoke program from the existing Rust C exports.
Read the plan, provenance, C boundary, and gate before editing the four task files.
Verify generated-header freshness, all exported calls, deliberate mismatch detection, and the full gate.
Only task paths and this required worker record will change; no git writes or publishing.
Read all C exports and existing tests; smoke test first fails because the generated header is absent. Added typed taps pointers to detect declaration-width mutations.
Implemented generator, documented header, paired f64/f32 smoke checks and append-only gate steps. Initial ruff found four cosmetic issues, auto-fixed without exceptions; release build started offline with two jobs.
Focused C99 smoke passed 82 checks. Full gate is running; task implementation totals 389 lines before required notes. Next verify mutation failures and exact export coverage.
First gate reached C lint: GCC/header/sanitizers passed, clang-tidy rejected macro parentheses and complexity. Refactored paired tests into separate static functions with a shared status checker; 82 checks still pass.
Clang-tidy now passes without exceptions. Mutations rejected: edited header exits 1 with stale filename; generated int64_t taps fails C pointer-type compilation; unknown shape and missing final detail name source lines. All 67 symbols match unique declarations.
Corrected the manual missing-detail probe: its first mutation hit non-exported finish; the export-specific mutation is rejected at line 217. Symbol comparison independently passed all 67 names. Preserved fixed-function Rust documentation in the header.
Added gate steps take 12.01 s including the first embedded-target build; absent-cc and absent-target branches both print required SKIPPED lines and end GATE GREEN.
The embedded no_std static library builds successfully. Implementation is 398 lines; only the mandatory worker record takes total additions over 400. No existing gate step or protected source was changed.
