I will add tests for the surviving C API call mutant within the assigned file set.
I will inspect the copy_text timeout mutation and document whether its loop is bounded.
I will first demonstrate the new test fails without the behavior it checks, then restore the code.
I will run focused Rust tests and the declared project gate without changing production code.
The survivor is the cfg(not(feature = "std")) call body; default tests cannot exercise it. I will verify the new exported-call tests in both feature modes. The copy_text deletion makes index zero an infinite fixed point. Initial mutation command needed target/ created first; retry started.
Added exported expansion tests for both float types and a report explaining configuration equivalence. Existing prior-row evidence confirms the exact no_std replacement lacks a required Default bound; I will independently compile it and link the new tests against the real no_std rlib.
The focused tests initially failed because reversed diameters report the first argument (257), not the second (513); corrected that expectation from the documented core rule. Mutation run reproduced the cfg-excluded survivor and the copy_text timeout. The real no_std rlib compiled successfully.
Both new tests pass in 0.01 seconds under default features and 0.00 seconds when directly linked to the real no_std rlib. An isolated copy with the exact no_std mutation fails compilation with E0277, confirming it is only configuration-equivalent in the requested command.
Initial mutation sweep finished: 49 total, 42 caught, 5 unviable, one cfg-excluded MISSED, one copy_text TIMEOUT. Final sweep started. Focused clippy found only missing backticks around no_std in the test module documentation; corrected it before the gate.
Focused clippy and formatting now pass; production capi/src/lib.rs has no changes. Final mutation sweep baseline passed; waiting for its classification before running tools/gate.sh with its cache inside target/.
- 2026-12-04T12:24:02Z launcher: no commit for 60 s; 336 s elapsed. Files changed so far: capi/tests/mutants_3_call.rs, docs/mutants/capi-3-call.md, docs/worker-notes/demand-e94509bc47c64dec9bfafe7dad88fd5f.md.
Final mutation sweep finished; running the complete declared project gate with XDG_CACHE_HOME inside target/ so tool caches stay in the checkout.
Final mutation sweep matches the initial sweep exactly: 42 caught, 5 unviable, one configuration-equivalent MISSED and one copy_text TIMEOUT. Gate passed formatting and workspace Clippy; remaining gate steps are running.
Gate progressed through C, JavaScript, Python, and shell lint checks and reached workspace tests. No production changes were needed; both new test cases remain well below the five-second limit.
Workspace tests, host no_std tests, doctests, and warning-denied documentation checks passed. Gate is now checking microcontroller builds and downstream bindings.
C99 smoke passed all 100 checks; microcontroller core and C static library builds passed; static/shared C examples matched documentation. Gate is checking Go tooling with caches restricted to target/.
Go static analysis reports zero issues. Gate continues with Go race tests and benchmarks; no changes or failures to resolve.
Go race tests and one-shot benchmarks passed. Gate is performing Go cross builds; task files are complete pending the required final gate result.
Go cross builds passed; WebAssembly replay matched 6176 fixture rows bit for bit; Python binding suite passed 6237 tests. Gate continues with remaining binding checks.
Perl passed 746 tests; MATLAB generated-file and lint checks passed. Gate reached MATLAB/Octave execution checks; waiting for its final exit status.
Completed: tools/gate.sh exited 0 and ended GATE GREEN. Added two fast exported-call tests and the mutant report; no production source changed. The one survivor is configuration-equivalent (enabled replacement is unviable E0277); copy_text:139 mutation introduces an unbounded loop. Optional absent Excel tooling and Windows XLL target were skipped by the gate.
