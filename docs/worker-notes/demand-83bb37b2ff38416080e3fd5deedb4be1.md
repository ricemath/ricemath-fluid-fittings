Implement the meter flow row using the stub contract and existing coefficient APIs.
Write replay and property tests first and confirm they fail before implementation.
Keep changes within the three row files plus this required worker record.
Run the focused Rust tests and the declared project gate before handing off.
Confirmed the new flow tests fail with unresolved imports on the base; implemented the documented fixed point, direct inverse, checks and coefficient dispatch, then began focused validation.
All six focused tests pass in 0.05 seconds, including both precisions and exact replay counts; the full declared gate is now running.
Finished: tools/gate.sh exited 0 with GATE GREEN, including clippy, all Rust tests in std/no_std modes, doctests, documentation and the microcontroller build; no fixture changes were needed.
