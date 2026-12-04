I will inspect the two reported C API survivors and the copy_text timeout.
I will add focused Rust tests and document equivalent mutations within the authorized paths.
I will validate mutations manually if cargo-mutants is unavailable, then run the repository gate.
The survivors target the no_std call path and VERSION_LEN; cargo-mutants 27.1.0 is available and the initial run uses two jobs to obey the repository CPU limit.
Added f32/f64 C caller tests for success, boundary errors, overflow and null pointers, plus private storage-bound and short-buffer tests; focused validation is running.
Default-feature focused tests pass. A host no_std cargo test cannot build the static/shared C artifacts without a panic handler; next validate the no_std rlib and link the same integration tests directly.
Initial mutation run: 49 total, 2 missed, 41 caught, 5 unviable, 1 timeout. The copy_text mutant has no iteration limit at end=0. Corrected focused lint findings.
The no_std real rlib passes both caller tests. The exact call mutant cannot compile when active (T lacks Default); under std its cfg removes it, making it configuration-equivalent. The version mutant fails the new storage assertion.
Documented one killed version mutant, the configuration-equivalent/unviable call mutant, and the unbounded timeout mutation. The final full mutation run and repository gate are running.
The gate passed formatting and Clippy; the final default-feature mutation run still reports only the cfg-excluded call body so far. Waiting for the remaining mutation and gate checks.
The gate reached language lint checks after the C build; the final mutation run reproduced the known copy_text timeout. No production changes are present.
- 2026-12-04T05:51:47Z launcher: no commit for 60 s; 410 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_2_call.rs, docs/mutants/capi-2-call.md, docs/worker-notes/demand-71b76dafa58f4751a3bfffdd3060a323.md.
Final mutation run completed: 49 total, 42 caught, 1 cfg-excluded call MISSED, 5 unviable, 1 known copy_text TIMEOUT. Recorded the result; waiting for the full gate.
Workspace tests passed, including all four new tests (0.00 seconds reported). The gate is continuing with validation-report and no_std checks.
The workspace tests and validation-report comparison are green. The no_std gate test build is still running; no further code edits are needed.
The gate no_std tests are passing after compilation. Reviewed the final tests and report: production code is untouched, and the known survivor is explicitly limited to the default-feature configuration.
The gate passed no_std host tests, docs, microcontroller builds, the C smoke test and C examples; it has reached the Go checks.
The gate stopped at Go Staticcheck because its external cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under target/ so generated cache files stay writable.
The cache-adjusted gate rerun passed Rust, no_std, docs and C checks again and has returned to Go Staticcheck with a writable cache.
