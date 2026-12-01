# Release checklist 0.1 (owner steps)

This row publishes nothing. The crate has `publish = false` and version 0.1.0.

## Steps for the first publish

1. Remove the line `publish = false` (and its guard comment) from `Cargo.toml`.
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and compare it with the list below.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag the release: `git tag v0.1.0`.

## Package file list

`Cargo.toml` has no `include` and no `exclude`, so the package holds every tracked file except `.git`.
The factory could not run `cargo package --offline --locked --list --allow-dirty` in the session of this
row (the command needed approval). The list below is the tracked files (`git ls-files`) without the
worker notes, plus this file. Compare it with the real output at step 3.

- `.cargo/config.toml`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/basis.yaml`
- `spec/bend.yaml`
- `spec/contraction.yaml`
- `spec/diffuser.yaml`
- `spec/entrance.yaml`
- `spec/expansion.yaml`
- `spec/flow.yaml`
- `spec/nozzle.yaml`
- `spec/orifice.yaml`
- `spec/valve.yaml`
- `src/basis.rs`
- `src/bend.rs`
- `src/contraction.rs`
- `src/diffuser.rs`
- `src/entrance.rs`
- `src/error.rs`
- `src/expansion.rs`
- `src/float.rs`
- `src/flow.rs`
- `src/lib.rs`
- `src/meter.rs`
- `src/nozzle.rs`
- `src/orifice.rs`
- `src/valve.rs`
- `tests/basis.rs`
- `tests/bend.rs`
- `tests/common/mod.rs`
- `tests/contraction.rs`
- `tests/diffuser.rs`
- `tests/entrance.rs`
- `tests/expansion.rs`
- `tests/fixtures.rs`
- `tests/flow.rs`
- `tests/nozzle.rs`
- `tests/orifice.rs`
- `tests/replay_guard.rs`
- `tests/valve.rs`

`tests/fixtures/` is in the package: 3 files (`MANIFEST` 540 B, `values.tsv` 332.5 KB,
`values_f32.tsv` 399.3 KB, about 730 KB in all). `tools/` is in the package (14 files, about 136 KB).
The owner decides if the package holds them. To leave them out, add an `exclude` list to `Cargo.toml`;
then the tests that read the fixtures cannot run from the package.

## Open points (`PLAN.md`, "Not measured or not done in the seed")

- Tees and the Crane tables are deferred (scope cuts 1 and 2). Book data needs a copyright check first.
- Every citation is `read: none` with locator `missing`. A reader of the sources must fill the locators.
- The validity ranges are recalled, not read. A reader of the sources must confirm them (ISO 5167-2 and
  -3 ranges, Rennels and Idelchik correlations). The error rules of the correlations are missing.
- The tolerances use the factor 4 for the difference between numpy and `libm` in the float mirror.
- `differential_pressure` has the widest tolerance (`k = 128` in f64, 64 in f32).
- The MSRV (1.85) is declared; no 1.85 toolchain build was made.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
