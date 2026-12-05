I will add tests that distinguish the surviving C call helper mutation.
I will inspect the copy_text timeout mutation and document its loop bound.
I will keep production code unchanged and validate focused tests, mutation probes, and the project gate.
The survivor is excluded by the default std feature; the exact replacement lacks T: Default when enabled. Added exported conversion boundary regressions and started the full mutation scan with two jobs per repository CPU limit.
All three new tests pass with default features and with the C API std feature disabled; formatting passes. The default mutation scan reproduces the excluded call survivor; a supplemental no_std mutation probe and the full gate are running.
The no_std exact mutation is unviable as expected. The full scan reproduced the copy_text timeout; the gate passed formatting, Clippy and lint checks and is running workspace tests.
The first full mutation scan finished: 49 tested, 42 caught, 5 unviable, 1 excluded survivor, 1 timeout. A repeat scan is running; workspace tests and embedded C builds passed and the gate has reached Go checks.
The repeat scan again reports the feature-excluded call mutation. The gate is still progressing through Go lint checks; no test or lint failure has appeared.
Go staticcheck and golangci-lint passed. The repeat scan reproduced the nonterminating copy_text mutation; waiting for its final summary and for race tests in the gate.
Both mutation scans agree: 42 caught, 5 unviable, 1 excluded survivor, 1 timeout. Go tests/cross builds, WebAssembly replay, 6237 Python tests and 746 Perl tests passed; MATLAB, Excel and XLL checks remain.
Finished all tests and documentation. The gate passed through XLL cross build/lint but exited at its final Wine harness because /run/user/1000/wine is read-only despite writable XDG directories; GATE GREEN was not reached. Production code is unchanged; both mutation scans and focused tests are complete.
