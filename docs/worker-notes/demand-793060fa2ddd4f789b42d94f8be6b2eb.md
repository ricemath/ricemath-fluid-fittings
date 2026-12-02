Implement the C header generator and smoke program from the existing Rust C exports.
Read the plan, provenance, C boundary, and gate before editing the four task files.
Verify generated-header freshness, all exported calls, deliberate mismatch detection, and the full gate.
Only task paths and this required worker record will change; no git writes or publishing.
Read all C exports and existing tests; smoke test first fails because the generated header is absent. Added typed taps pointers to detect declaration-width mutations.
