The base still has the listed 0.1.1 release markers and root publish guard.
I will apply only the enumerated release edits and the required worker note.
I will first check the new README assertion fails, then run the focused test and repository gate.
Historical version text and other package publish guards will remain as requested.
The added release assertion failed against the base as expected; all enumerated release edits are now applied. The gate has two unlisted v0.1.1 Perl archive paths, left unchanged pending validation because the scope forbids other line edits.
All nine README tests pass. Version and publish-guard assertions pass; comparison to base 725a44b1 confirms only the 27 enumerated files plus this required note changed. Gate prerequisite tests (125), version consistency, fixture integrity, pages, specs and formatting have passed; full gate continues.
C, JavaScript, Python and shell lint checks passed. The gate is compiling the Rust test suite; no further source edits are needed for the enumerated release change.
- 2026-12-20T18:11:23Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/perl.md, docs/python-install.md, docs/sverif/dod.md, docs/worker-notes/demand-5bd2b87145d34dbebff7615d2f272fb0.md, excel/manifest.xml.
The standard Rust suite and 45 doctests passed; the generated validation report matches the committed report. The no_std suite is running next.
The no_std suite and its doctests passed. SIMD checks are running, with version and README tests passing in the completed configurations.
SIMD and ARM64 NEON checks, documentation, microcontroller no_std builds and C smoke tests passed. The gate has reached Go checks; unlisted Perl archive paths remain untouched.
The gate stopped at Go staticcheck because its default cache is on a read-only filesystem. I will rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/, without changing repository configuration.
The rerun uses writable caches under target/ and has passed prerequisites, version checks, lints and the standard Rust suite again; it continues toward Go and binding tests.
Writable cache settings resolved the Go staticcheck failure. Go staticcheck and golangci-lint now pass with zero issues; race-detector tests are running.
Go race-detector tests and benchmark smoke tests passed. The gate is cross-building Go targets before the remaining language bindings.
The rerun passed Go lint, race tests and cross builds, then failed at the standalone Go check: git archive piped to tar is not a valid archive in this checkout. I will verify the archive failure and run the changed Perl distribution test directly; no gate-green claim is justified.
The changed Perl distribution test passed all 16 checks and builds v0.1.2. Independent tar parsing confirms git archive emits a bad-checksum archive here, blocking the full gate at standalone Go. The unchanged Perl smoke gate still names v0.1.1 at tools/gate.sh:593-594; correcting those lines is outside the explicit scope. NEEDS_OWNER.json asks whether to authorize those two substitutions or use a dependent continuation.
Stopping with all enumerated release edits complete, README tests and Perl distribution tests passing, and no GATE GREEN claim. No fixture, dependency, other package publish guard, or unlisted release line was changed.
