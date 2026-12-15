Read the repository rules and the existing Ada implementation.
Reduce the prior change to the requested 400-line budget by reusing shared helpers.
Keep fixture data and numerical behavior unchanged.
Run focused Ada checks and the declared project gate.
Measured 673 added lines against the foundation; repeated test setup and replay header construction dominate. The existing libm provenance scope question remains unresolved.
Baseline Ada gate passed all nine tests. Consolidated precision-specific replay tests and header construction; focused rebuild exposed a missing constant qualifier, now fixed. Shared delimiter splitting and indexed group history further reduce code.
Reused one generic replay test for both float types and kept line diagnostics, special-number parsing, oracle bounds and row-count checks. Replaced optional numeric wrappers with explicit dash checks at the replay call sites.
Focused Ada gate passes: five AUnit cases (including both precisions) and all 17 SPARK checks. Restored required private declarations after style diagnostics. The retained diff is now within 400 net added lines.
Full gate is running. Kept argument parsing inside the replay exception boundary so malformed numbers retain line diagnostics; final retained change remains under 400 net added lines.
Full gate reached Go lint, then staticcheck could not write its external cache. Rerun uses a writable cache under target/ without configuration changes.
- 2026-12-15T00:34:38Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: ada/src/ricemath_fluid_fittings.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
About five minutes remain in the stated run window. Go checks passed; the archive stage failed once but a direct archive now validates. One final full gate rerun is in progress; libm still needs the recorded provenance scope decision.
Finished the budget correction at 400 net added lines including these notes. Final focused Ada gate: GATE GREEN, five AUnit cases and 17 SPARK checks; gnatcheck unavailable. Full gate fails reproducibly at the Go git-archive/tar stage. Libm ports remain blocked by the existing NEEDS_OWNER.json provenance scope question.
