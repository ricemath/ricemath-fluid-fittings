I will inspect the C API call helper and the repository validation rules.
I will add a focused regression test for the surviving call mutation and document the copy_text timeout.
Production code will stay unchanged; temporary mutations will be restored after verification.
I will run focused tests, workspace tests, and tools/gate.sh, recording results here.
The survivor is cfg-excluded under default features and lacks a Default bound under no_std; added exported valve checks and a helper test, and started the full mutation sweep after creating its missing output parent.
The no_std helper test passed; the first integration compile found a redundant numeric cast, now replaced by a typed sentinel. Focused tests and a no_std mutation proof are running; the full gate uses writable cache/runtime directories for its tools.
All four new tests pass in 0.00 seconds, including the helper in std and no_std modes. Mutation sweeps and the complete project gate are still running; production code remains unchanged.
The focused no_std mutation check reports one unviable mutant, confirming the configuration analysis. The complete gate has passed prerequisites and fixture/spec checks and is checking Clippy; the full mutation sweep continues.
Clippy, formatting and lint-standard checks passed. The gate is now building the release C library; the full mutation sweep is still active, with no additional finding emitted yet.
The full sweep emitted the expected MISSED no_std call replacement and TIMEOUT inverted copy_text loop; both are documented. The gate passed the lint stages and reached workspace Rust tests.
The mutation sweep and workspace test build remain active; no new failures have appeared. Next I will repeat the full sweep and record the gate outcome.
The initial sweep finished: 49 tested, 42 caught, 5 unviable, 1 MISSED, 1 TIMEOUT. Started the required repeated sweep; workspace tests passed, and the gate is checking host no_std mode.
The repeated full sweep and gate remain active. The supplied survivor is documented as configuration-equivalent only; the timeout has no terminating bound in the mutated loop, while the real loop stops at zero.
Host and embedded no_std checks, documentation checks and C smoke tests passed; the gate reached Go checks. The repeated mutation sweep passed its baseline and continues.
Go lint reported zero issues; race tests are running. The repeated mutation sweep remains active and no additional findings have been emitted.
The repeated sweep again emitted only the supplied MISSED call replacement and TIMEOUT copy_text inversion. The gate is still running Go race tests without failure output.
Go race tests passed for the main package and C binding. Waiting for benchmarks/cross-builds and final repeated mutation totals; no code changes are needed.
The repeated sweep finished with identical totals: 49 tested, 42 caught, 5 unviable, 1 MISSED and 1 TIMEOUT. Go benchmarks passed; only the remaining full-gate stages are outstanding.
Go cross-builds, WebAssembly replay and all 6,237 Python binding tests passed. The gate is running Perl checks; no implementation changes or new dependencies were introduced.
Perl tests, MATLAB/Octave replay and Excel tests passed. The gate reached the XLL build and harness stages; writable runtime storage is configured for Wine.
The gate exited 1 at the XLL Wine harness: wineserver tried to create its server directory under read-only /run/user/1000/wine despite the writable XDG_RUNTIME_DIR. All earlier stages passed; recorded this environment limit without changing protected code or weakening the gate.
Finished: four new regression tests pass, both full mutation sweeps agree, the supplied survivor is documented as configuration-equivalent, and the unbounded copy_text mutant is reported. Formatting and whitespace checks pass; only the XLL Wine harness remains unverified because its runtime directory is read-only.
