I will read the plan, source rules, README guide links, and documented API ranges.
I will write four to six task guides with examples duplicated in Rust integration tests.
I will keep claims tied to repository specs and validation results, then run the project gate.
Selected the first four README guide links; read their specs and the validation report. Next add a failing guide/example parity check, then write pages and matching example tests.
The new parity test failed before pages existed. Wrote four guides and example tests; examples passed, but rustfmt reordered imports. Synchronized page bodies with formatted tests; next run focused tests and gate.
Focused tests now pass: all four guide blocks execute and match the Markdown verbatim. Adjusted parity parsing for rustfmt's multiline function signatures; shortened examples while preserving edge cases. Gate is running.
All eight documentation tests pass in the focused run. Restarted the gate after the parity fix; reviewed units, checked-domain tables, numerical accuracy values, and links for the four pages.
Finished: four README-linked guides and four executable example tests plus exact-body parity checking. The full gate ended GATE GREEN, including default/no_std tests, clippy, rustdoc, fixture/report checks, and the microcontroller build. Final review added a blank line before an input table.
