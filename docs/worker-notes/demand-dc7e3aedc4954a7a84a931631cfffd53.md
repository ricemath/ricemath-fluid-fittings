Implement the C archive release workflow within the assigned file set.
Read the repository plan, provenance, gate, C API, and workflow conventions first.
Start with Rust checks that fail before the workflow exists, including unsafe release and pin mutations.
Document archives and checksum verification, then run focused checks and the full offline gate.
Read gate and existing workflows: gate rejects macos-14, so use macos-15 for both macOS targets; preserve all five requested target triples. Existing workspace tests cover capi integration tests.
Initial Rust contract tests failed as required: absent workflow and missing archive docs. Added workflow with all five targets, offline builds after dependency preparation, staged-library smoke checks, deterministic archive metadata, version validation, and checksums. Added archive documentation; running focused checks next.
Focused checks pass, including mutations that remove action pins or permit manual releases. Clippy found two unwraps in test helpers; replaced them with Result propagation and a default. Corrected Apple clang architecture spelling and set a relocatable macOS library install name. Restarting the complete gate.
Workflow YAML parses successfully. Strengthened Rust checks to require exactly the five build matrix entries, checksum generation, root/C-API/tag version equality, and exactly five expected archives before release. Full gate has passed workflow and documentation checks and Clippy; continuing through language binding checks.
Local staged static/shared C smoke checks each passed 100 checks. Archive execution exposed that Unix may only provide python3; workflow now selects python3 on Unix and python on Windows. Retrying actual tar/ZIP packing and metadata reproducibility checks.
Actual tar.gz and ZIP packing now passes: expected header/library/license entries, valid ZIP CRCs, fixed tar timestamps, unchanged archive bytes after input timestamp changes, and SHA256SUMS verification. Unix static/shared staged smoke checks passed. Remaining platform execution is for hosted macOS/MSVC runners; no remote operation performed.
Final workflow pin and runner checks pass. Workspace and no_std tests have passed so far; the full gate continues into documentation and bindings. No fixture, dependency, plan, or gate change was needed.
Full gate passed Rust/C/no_std/docs but stopped at Go staticcheck: its default cache is read-only in this sandbox. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no project code fix is required.
- 2026-12-14T18:36:26Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-dc7e3aedc4954a7a84a931631cfffd53.md.
Gate retry is running with writable caches; all new Rust release-contract tests and Clippy are green. Waiting for the complete offline bindings gate to finish.
Writable-cache rerun passed staticcheck and golangci-lint with zero issues. Remaining gate steps cover binding tests and examples; release workflow and archive contract checks are complete.
Go race tests passed, including cgo. The gate is still running the remaining checks; no additional implementation changes are needed.
Go benchmarks passed; offline gate is now cross-building the existing bindings. All authored files remain ready, with native C smoke, archive layout, metadata, checksums, pins, safety mutations, docs, and Clippy verified.
Gate retry passed Go cross-builds but stopped at the existing standalone Go check: git archive HEAD go piped non-tar data to tar. Investigating sandbox command behavior before deciding whether the full gate can finish here; no code regression is indicated.
Confirmed the Git shim corrupts binary archive output; /usr/bin/git archive produces a readable tar. Retrying the unchanged gate with system Git first in PATH and the same writable caches. Only read-only Git operations are used.
Final gate rerun is in progress using system Git and writable tool caches. No source changes have been needed after the passing focused release-contract checks.
System-Git gate rerun passed the Rust, C, docs, and no_std sections again. Waiting for the remaining repository-wide binding checks; no new failure or code change.
System Git fixed the standalone Go archive check, which now passes. Go cross-builds and WebAssembly fixture replay also pass; gate is running the fresh binding matrix checks.
Fresh C/Python/Go/WebAssembly binding matrices passed for f32 and f64. All 6265 Python ctypes tests passed. The gate continues through pyo3 packaging and later language bindings.
Python native-extension Clippy passed; release compilation and packaging checks are in progress. No change to task files or further failure.
Native Python extension tests passed and the abi3 wheel built. Gate is checking the wheel in a fresh environment before later binding checks. All release-workflow implementation and local archive verification remains complete.
Fresh wheel installation and fixture replay passed. Perl syntax, documentation, lint, and formatting checks passed; runtime tests are in progress.
All 746 Perl tests passed. MATLAB generated-file and lint checks passed; 6176-row replay reported zero differences. Gate is now checking the Excel bindings.
Gate reached Excel after all Python/Perl/MATLAB checks passed, then system Node lacked TypeScript support. The PATH change selected /usr/bin/node as well as Git. Narrowing the environment workaround to a Git-only temporary symlink, preserving the original Node installation.
Original /usr/local/bin/node reports TypeScript stripping support. Final gate is rerunning with only Git overridden through a temporary symlink; writable caches remain in target/. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final offline gate continues with writable caches, system Git, and the original TypeScript-capable Node. No source changes or skipped checks.
Final gate stopped again; inspect the reported tool output before deciding the next step.
Final gate passed Excel and XLL cross-build/lint, then Wine could not create its server directory under read-only /run/user/1000. Moving Wine runtime storage to a writable target/ directory for another unchanged gate run.
Final result: implementation and all new Rust checks are complete; Linux staged static/shared smoke checks and real tar/ZIP layout, reproducibility, and checksum checks passed. The unchanged full gate passed every section through XLL build/lint, but cannot finish its Wine UDF harness: Wine insists on a read-only /run/user/1000/wine server directory despite short writable TMPDIR/XDG_RUNTIME_DIR overrides. No GATE GREEN is claimed. Native macOS/MSVC workflow execution remains for GitHub Actions; no push, tag, release, fixture, dependency, or plan change was made. Stopping with the complete source change and this explicit environment validation limit.
