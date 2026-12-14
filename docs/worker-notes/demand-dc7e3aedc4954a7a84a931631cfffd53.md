I will inspect the release workflow changes and the repository rules.
This attempt addresses the post-check line budget without changing the task plan.
I will preserve the release safeguards and tests, then run the declared gate.
Removed redundant test code and shortened the new documentation and workflow imports; all three focused tests pass in 0.01 seconds, and formatting passes. Next I will run the full gate.
The gate passed workflow checks, formatting, Clippy, and lint checks; workspace tests are passing so far. The release guard and pin mutation tests remain intact.
The gate stopped at Staticcheck because its default cache is read-only. I will rerun with XDG_CACHE_HOME under /tmp; no source fix is needed.
The cache redirect worked: Staticcheck, Go lint, race tests, and benchmarks passed. The gate is now checking the remaining bindings and cross builds.
The gate next stopped when the launcher Git shim returned no tar archive. I will use /usr/bin/git through PATH for the read-only git archive check and keep the cache redirect.
The final gate run is passing Rust and lint checks again with the two environment adjustments. No release, tag, or remote write has been made.
The gate passed 6265 Python binding tests and is building the PyO3 module. The release workflow changes need no further edits.
Python wheel and Perl checks passed. The gate has reached MATLAB and Excel checks; release operations remain unexecuted.
The system PATH selected a Node without TypeScript support, so Excel tests failed. I will select only system Git via a temporary symlink; I also shortened assertion messages to keep notes within the line budget.
The latest run passed the isolated Go archive check with system Git and retained the TypeScript-capable Node. Focused release tests pass after shortening messages.
The rerun passed all 6265 Python tests; wheel checks continue. Workflow and Rust test files are 16 lines shorter, with a further six-line documentation reduction.
Wheel and Perl checks passed again. MATLAB and Excel checks are next; the correct Node executable remains selected.
Excel tests passed; Wine failed on its read-only runtime directory. I will redirect XDG_RUNTIME_DIR to /tmp and rerun; combined license checks retain coverage and save space for these notes.
- 2026-12-14T19:10:00Z launcher: no commit for 60 s; 788 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-dc7e3aedc4954a7a84a931631cfffd53.md.
The run with all environment fixes passed Rust and Go checks. The gate script remains unchanged; only temporary cache, runtime, and Git selection paths differ.
WebAssembly replay and all Python tests passed in the latest run. Wheel validation is in progress before the remaining language checks.
Wheel validation passed; Perl lint and tests are running. I will verify the final line count after the gate finishes.
- 2026-12-14T19:13:35Z launcher: no commit for 61 s; 1003 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-dc7e3aedc4954a7a84a931631cfffd53.md.
MATLAB replay and all 41 Excel tests passed. The gate is at the final XLL checks with Wine runtime redirected to /tmp.
Finished: line-budget correction and focused tests pass. Full gate passed through Excel and XLL lint, but Wine still requires read-only /run/user/1000/wine despite the runtime override; GATE GREEN remains blocked by this sandbox.
