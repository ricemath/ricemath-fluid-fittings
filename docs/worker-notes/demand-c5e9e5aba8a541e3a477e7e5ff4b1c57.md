Will inspect PLAN.md, provenance, and the Ada foundation before edits.
Will add failing AUnit coverage for fixtures and float helper behavior.
Will implement only Ada support code, preserving fixture generators and data.
Will run focused checks and the configured project gate, and record limits.
Ada compiler and AUnit are installed. libm is absent from PROVENANCE.md; reading and porting it needs a provenance edit outside this Ada row. Proceeding with independent reader/replay work first.
Added AUnit tests first; confirmed failure for absent Fixtures and Replay packages. Added test-only TSV parsing and generic O/X/P replay; resolving compiler style diagnostics before the first run.
