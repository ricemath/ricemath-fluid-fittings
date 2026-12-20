The base still has the listed 0.1.1 release markers and root publish guard.
I will apply only the enumerated release edits and the required worker note.
I will first check the new README assertion fails, then run the focused test and repository gate.
Historical version text and other package publish guards will remain as requested.
The added release assertion failed against the base as expected; all enumerated release edits are now applied. The gate has two unlisted v0.1.1 Perl archive paths, left unchanged pending validation because the scope forbids other line edits.
All nine README tests pass. Version and publish-guard assertions pass; comparison to base 725a44b1 confirms only the 27 enumerated files plus this required note changed. Gate prerequisite tests (125), version consistency, fixture integrity, pages, specs and formatting have passed; full gate continues.
C, JavaScript, Python and shell lint checks passed. The gate is compiling the Rust test suite; no further source edits are needed for the enumerated release change.
