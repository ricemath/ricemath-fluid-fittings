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
