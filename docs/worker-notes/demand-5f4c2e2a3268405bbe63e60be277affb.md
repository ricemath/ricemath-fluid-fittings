Reduce the existing Go bend and contraction implementation to the enforced 400-line budget.
Preserve six public functions, validation order, and fixture coverage by sharing test structure.
Use focused Go tests and the declared project gate to verify the final changes.
Only the four task Go files and this required progress record will change.
Confirmed 543 task lines; empty CodeGraph index required direct reads. Consolidating replay, validation, and property assertions without dropping Rust property ports.
Focused race tests passed all 444/442 main fixture rows and both 54-row beveled tables; retained every Rust property port while trimming duplicate validation checks covered by fixture replay.
Shared main-table replay now proves Rust input_checks via errorMatches (errors.As and argument names); duplicate explicit contraction input table removed. All property ports remain.
Gate passed Rust/C checks but staticcheck could not write its default read-only cache; rerunning unchanged gate with a writable temporary cache.
Finished: unchanged numerical code, 390 Go lines and 399 total added lines including this record; race tests, all fixture replays, lint, cross builds and the full gate passed (GATE GREEN).
