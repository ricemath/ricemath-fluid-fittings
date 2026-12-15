Will inspect PLAN.md, provenance, and the Ada foundation before edits.
Will add failing AUnit coverage for fixtures and float helper behavior.
Will implement only Ada support code, preserving fixture generators and data.
Will run focused checks and the configured project gate, and record limits.
Ada compiler and AUnit are installed. libm is absent from PROVENANCE.md; reading and porting it needs a provenance edit outside this Ada row. Proceeding with independent reader/replay work first.
Added AUnit tests first; confirmed failure for absent Fixtures and Replay packages. Added test-only TSV parsing and generic O/X/P replay; resolving compiler style diagnostics before the first run.
- 2026-12-15T00:04:39Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
- 2026-12-15T00:05:39Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
- 2026-12-15T00:06:40Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
- 2026-12-15T00:07:40Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
- 2026-12-15T00:08:41Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
- 2026-12-15T00:09:41Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/replay.adb, ada/tests/replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-c5e9e5aba8a541e3a477e7e5ff4b1c57.md.
Reader tests pass: both row counts, CRLF and empty fields, specials and signed zero. Replay currently raises Storage_Error in its result-returning callback path; investigating the unconstrained result record before proceeding.
Found GNAT reserved about 4 GiB on the stack for defaulted unconstrained Result returns. Removed Result discriminant defaults so callbacks use actual bounds; rebuilt successfully. This preserves result fields and error-as-value behavior.
Six AUnit tests now pass. Added successful replay in Float and Long_Float, including route X counts. The full offline project gate is running; libm source remains unread pending provenance scope resolution.
Added positive replay in both precisions and rejection tests for route X NaN, route P reversal, and a wrong column header. Preserved route names and physical line numbers in replay diagnostics.
