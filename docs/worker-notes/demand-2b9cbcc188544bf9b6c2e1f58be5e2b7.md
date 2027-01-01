I will inspect the Rust shared uncertainty path, the seam helper, and any independent Go/Ada variance loops.
I will add regression coverage for zero deviation with a huge slope and correlated overflow before editing calculations.
I will preserve the finite-path expression order and verify only focused test targets, as this run forbids the full gate.
The Rust shared routine and seam now use one overflow-safe standard deviation helper; Go received the matching fix and tests.
The focused Rust unit test is compiling now; next I will run the Go uncertainty tests and inspect the resulting diff.
Focused Rust uncertainty tests, Go tests, Ada AUnit, and the unchanged plain API pin pass; cargo fmt and git diff --check pass.
Final check complete; the full tools/gate.sh was not run because this session's packet explicitly forbids it.
