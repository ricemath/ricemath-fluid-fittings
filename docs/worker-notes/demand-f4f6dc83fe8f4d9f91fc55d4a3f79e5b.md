I will inspect the repository rules and the C API call and copy_text helpers.
I will add focused tests for the surviving call mutation without changing production code.
I will document the survivor and timeout analysis, then run the required checks.
The launcher-required notes file records progress alongside the task files.
The listed survivor is excluded by default-feature builds; the copy_text mutation can loop forever at zero. Added pressure-drop boundary and error regression tests; the first mutation run is active with two CPU-limited jobs.
The first default test compile rejected a redundant numeric cast; replaced it with an explicit generic type. The mutation run confirms the cfg-excluded survivor; the report now distinguishes build-specific equivalence from implementation correctness.
All three new tests pass in 0.00 seconds in default and C API no_std configurations. The first mutation run reproduces the sole MISSED entry and copy_text TIMEOUT; a targeted no_std mutation run and Clippy check are running.
The targeted no_std mutation is unviable, consistent with its missing generic Default bound. Clippy flagged a safety comment separated from a wrapped unsafe block; moved the comment into the block and reran Clippy.
First full mutation run completed: 49 tested, 42 caught, 5 unviable, 1 missed and 1 timeout, exactly the supplied entries. Clippy and formatting now pass; workspace tests and the required second mutation run precede the gate.
The second full mutation run passed its baseline. Workspace tests are passing through the suite; no_std Clippy is also checked before the full project gate. No production source file has changed.
Workspace tests passed. Optional no_std Clippy exposes the existing unnecessary_wraps lint in capi/src/lib.rs:63; production code stays untouched. Default Clippy passes, and the second mutation run is still active.
The second mutation run again reports only the cfg-excluded call replacement as MISSED. The regression tests and report are complete; remaining work is mutation-run completion and the project gate.
The second run reproduces the same MISSED call and TIMEOUT copy_text entries. The gate is running, with prerequisite regression checks passing so far.
Gate prerequisite tests, fixture integrity, specs, formatting, workspace Clippy and lint checks passed. C-library validation is in progress; the final mutation-run totals are being awaited.
The gate passed C, JavaScript, Python and shell lint and is progressing through Rust tests. Both supplied mutation findings remain documented; no new failure has required a code change.
Second full mutation run completed with the same totals: 42 caught, 5 unviable, 1 missed, 1 timeout. The gate has passed Rust tests, documentation, embedded core build and C smoke checks, and is continuing through bindings.
C embedded builds and static/shared examples passed; the gate is validating Go and subsequent bindings. The mutation report records both completed runs and the optional pre-existing no_std Clippy failure.
The gate stopped at Go staticcheck because its home cache is read-only. Rerunning the unchanged gate with XDG cache/runtime directories inside target; no source or gate check changes are needed.
The gate rerun uses only writable cache/runtime paths under target. All requested test code and mutation documentation remain complete, with production sources unchanged.
Redirecting XDG_CACHE_HOME resolved the Go staticcheck cache failure; Go lint now reports zero issues. The unchanged gate continues through race tests and binding checks.
Go race tests and one-shot benchmarks passed; cross builds are still running. No additional changes are needed in the completed C API regression tests or report.
Go cross builds passed, WebAssembly replay matched all 6176 fixture rows, and all 6237 Python binding tests passed. The gate is progressing through Perl and the remaining bindings.
Perl passed all 746 tests; MATLAB replay reports 6176 rows and zero differences. The gate is now checking Excel TypeScript and formatting before the XLL stage.
Final: tests and report are complete; both mutation runs agree, all new tests and workspace tests pass. The gate passed through XLL compile/lint but cannot run its final Wine harness because /run/user/1000/wine is read-only; no GATE GREEN was printed. Production code is unchanged, including the documented unbounded copy_text mutant at line 139.
