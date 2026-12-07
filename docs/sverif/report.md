# SVERIF documentation reconciliation: release 0.1 against docs/sverif/dod.md

Base commit: 4092578824ce472742cbbda98140413eb0df9c8a. Grade: C (open F3).
Reconciled 2026-12-06. Arithmetic, public contracts and generated datasets are unchanged; rustdoc, unread citation metadata and verification statements are corrected.

Previous recheck: 39 passed, 5 ignored. This row enables the unread-citation regression and adds documentation/inventory audits; current results are recorded under Gate evidence. The four remaining ignores name the separate open F3/F4 findings.

The existing 174 fresh oracle rows were regenerated into temporary output using isolated Python, mpmath 1.4.1 and the unchanged `tools/sverif/fresh_points.py`: every numeric row matches exactly. The committed header still accurately records its original mpmath 1.3.0 generation. No generated value was edited. System Python cannot import mpmath; the oracle environment can import mpmath 1.4.1 and numpy 2.5.5, but cannot import fluids. Route X remains SKIPPED, not a numerical pass.

## Statements

A qualified result identifies partial evidence, rather than claiming the entire statement is proved.
CMD audits below used Python standard-library parsing of the named repository files; READ means direct inspection.

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.5 | yes | CMD public declaration/spec comparison: 38 generic functions, including all 32 planned functions; multiline trailing commas are formatting only |
| D1.6 | SKIPPED | isolated import of fluids fails with ModuleNotFoundError; upstream inventory cannot be enumerated |
| D1.7 | yes | CMD public-function inventory contains no tee function |
| D1.8 | yes | `check_specs.py`: 14 specs, 38 functions, 38 implemented; extra-module Rust replays pass in gate |
| D1.9 | no | six root exports missing, F4; `f4_d1_9_all_functions_are_reexported` fails on contraction_beveled |
| D1.10 to D1.12 | yes | READ lib.rs/meter.rs, version unit test, generic declarations and fresh_points in both types; exact constants in d2_5_d4_3_exact_special_values |
| D1.13 | yes (READ) | Float requires private::Sealed; only f32/f64 implement it. Compile-fail retry did not produce the expected sealed-bound diagnostic; this is structural evidence only |
| D1.14 | yes | CMD no todo!, unimplemented!, panic! or lint allow in src; unsafe token is only forbid(unsafe_code) |
| D1.15 | yes | all 14 spec files have status implemented; check_specs passes |
| D1.16 | yes | cargo tree shows libm 0.2.16 only; gate no-default-features tests and embedded build pass; no allocation API in production source (String token is in error unit tests) |
| D1.17 | yes | READ Error: non_exhaustive, InvalidInput {name, reason}, NoValue {reason}, NoConvergence {reason} |
| D2.1 | yes O; SKIPPED X | fresh_points_f64/f32 include both unit conversions; fluids unavailable |
| D2.2 | yes O | fresh_points_f64/f32 include all four exact-definition conversions; their documented upstream difference was not independently recomputed without fluids |
| D2.3 to D2.15 | yes O, qualified | fresh_points_f64/f32 pass all 174 rows; X unavailable. Point counts remain those of the generator, not all requested six/eight-point quotas: F2 |
| D2.16 | yes | fresh_points_f32 passes the same f32-exact input values |
| D2.17 | SKIPPED (full fresh sweep) | generator's 2^-30 candidate rounds to 1 in f32 and is often dropped; no independent fresh 2^-45/2^-50 sweep. Existing fixture replay passes; F2 |
| D3.1 | yes, qualified | d3_1_nan_rejected_f64/f32 check variant for every float argument; first-invalid argument name coverage remains incomplete: F2 |
| D3.2 | yes | d3_2_infinite_inputs_rejected_f64/f32 |
| D3.3, D3.4, D3.10 | yes, qualified | d3_3_d3_4_d3_10_ordering_limits; F1 closed. Diffuser accepts equality with zero loss; reverse ordering reports d1. DOD now agrees with spec/diffuser.yaml and tests/diffuser.rs equal_diameters; F5 closed. |
| D3.5, D3.6 | yes | d3_5_d3_6_angle_and_non_negative_ends |
| D3.7 | yes, qualified | d3_7_contraction_rounded_ratio_range_and_continuity: f64 continuity near 1; independent endpoint oracle not added, F2 |
| D3.8 | yes | d3_8_diffuser_branch_at_20_degrees |
| D3.9 | yes | d3_9_flow_arguments |
| D3.11, D3.12 | yes | d3_11_d3_12_extreme_inputs_f64/f32 |
| D3.13 | yes | d3_13_f32_overflow_is_no_value |
| D3.14 | yes, qualified | 12 points over six functions compare f32 with crate f64, not an independent oracle |
| D3.15 | yes | d3_15_negative_zero_is_zero |
| D3.16 | yes reachability; SKIPPED step count | d3_16_no_convergence_search finds NoConvergence; public API exposes no iteration count, F2 |
| D3.17 | yes | d3_17_all_error_variants_are_reachable exercises InvalidInput, NoValue and the existing NoConvergence grid |
| D3.18 | yes | d3_18_display_names_argument_or_reason |
| D3.19 | SKIPPED | fresh venturi results pass, but public API exposes no iteration count; no independent first-step comparison exists, F2 |
| D4.1, D4.2, D4.4 | yes | d4_round_trips |
| D4.3 | yes | d2_5_d4_3_exact_special_values |
| D4.5 | yes | d4_5_pressure_drop_even_in_v_linear_in_rho_and_k |
| D4.6 | yes | d4_6_sudden_expansion_and_contraction_in_beta |
| D4.7 | yes | d4_7_bends plus gate tests/bend.rs miter_at_90 and rounded_frictionless (the missing value checks from fix 2) |
| D4.8 | no | d4_8_entrances pins actual behavior; f3_d4_8_distance_rises fails; F3 |
| D4.9 | no | d4_9_contraction_monotone pins nonzero endpoint; f3_d4_9_rounded_endpoint_is_zero fails; F3 |
| D4.10 | no | d4_10_contraction_equal_diameters_give_zero pins rejected beveled equality; f3_d4_10_beveled_equal_diameters_are_zero fails; F3 |
| D4.11 to D4.14 | yes | corresponding d4_11 through d4_14 tests pass |
| D4.15 | yes, qualified | d4_15_flow_monotone covers venturi only |
| D4.16, D4.17 | yes | d4_16_series_expansion_contraction_basis_change; d4_17_orifice_coefficient_from_loss_inverts_loss_coefficient |
| D4.18 | SKIPPED (exact tap comparison) | d4_18 only bounds tap differences by 0.02; fresh O points cover taps but do not isolate the tap term, F2 |
| D4.19 | yes, qualified | d4_19_pure_functions_repeat_bits uses 20 repeats; C thread tests pass; full 100-repeat/thread sweep is absent, F2 |
| D5.1, D5.2 | yes | CMD header: 79 names; every one of 38 functions has both precisions |
| D5.3, D5.4 | yes, qualified | gate C unit, input, replay, thread and smoke tests exercise details; complete every-argument detail matrix not independently inventoried, F2 |
| D5.5 | yes | CMD capi/src has no thread_local, static mut, Mutex or RwLock |
| D5.6 | yes | gate type checker: 38 members of Functions equal the wasm module |
| D5.7 to D5.9 | SKIPPED (complete mapping) | gate exercises wrapper errors and Go replay; those passes do not prove every boundary mapping, F2 |
| D5.10 | yes | go/go.mod has no require; go/go.sum absent; gate standard-library check passes |
| D5.11, D5.12 | no | CMD all three go/cgo Go files: six extras lack both precision wrappers; core meter wrappers exist, F4 |
| D5.13, D5.14 | yes, qualified | all 76 typed numeric declarations found; exact runtime __all__/stub parity still needs enumeration, F2 |
| D5.15 | yes, qualified | gate Rust/C/Go, wasm (6176 equal-bit rows) and Python (6237 passing tests) replays passed; extra functions use tests/data rather than tests/fixtures |
| D5.16 | SKIPPED | inspected replays use existing fixtures; no fresh three-point cross-surface 38-function bit comparison exists, F2 |
| D5.17 to D5.19 | SKIPPED (complete matrix) | existing gate boundary/version tests are partial evidence; no independently checked all-surface three-error/version matrix, F2 |
| D5.20 | yes, qualified | core forbids unsafe; READ C/wasm boundary SAFETY comments; no exhaustive association audit, F2 |
| D6.1 | yes, qualified | All 38 rustdocs retain Usage/domain/unit notes and now name their spec sources with locator missing/read none. documentation_precision_and_sources_cover_all_functions audits precision/source sections; recalled validity limits remain unverified source claims, not enforced ranges. |
| D6.2 | yes | All 38 rustdocs state caller-type computation, coefficient conversion and type-specific libm; no f64-evaluate-and-round-once promise. Tests audit the implemented rule; arithmetic is unchanged. |
| D6.3 | yes | cargo test gate: 40 doctests pass, including examples for all 38 functions |
| D6.4 | yes | Enabled f5_d6_4_unread_citations_have_missing_locators checks all 14 specs; unread route-X citations now have locator missing and retain read:none. |
| D6.5 | yes | all 14 specs have every named field; check_specs passes |
| D6.6 | yes | READ PLAN: C/wasm/Python are listed as completed release rows; tees/book tables are deferred |
| D6.7 | yes | CMD all 64 accuracy table cells equal validation-report.json to displayed precision; gate regenerated JSON matches |
| D6.8 | SKIPPED (all names) | gate runs document examples; name-by-name completeness of every binding document remains unproved, F2 |
| D6.9 | yes | release checklist states nothing published and publish=false; Cargo.toml agrees |
| D6.10 | yes (generic example corrected) | documentation_contract_and_validation_limits_are_explicit constructs the home prefix from components and checks the DOD/report; this is not an exhaustive scan for every possible machine or branch name. |
| D7.1 | yes | three fixture files only; check_fixtures: 5 files match MANIFEST; generated headers retained |
| D7.2 | yes | READ oracle linkage-token hits are package-name docstrings only; imports do not call the crate |
| D7.3 | yes | documentation_spec_test_and_dataset_inventory checks the 38-function/two-precision inventory below: 32 core functions under tests/fixtures and six under tests/data. |
| D7.4 | yes (reconciled) | Row-bound numerical replay is unchanged. Properties have separate bounds: tests/bend.rs miter_at_90 uses 1e-7 relative for a rounded reference; entrance_orifice limits_and_scale uses 1e-3 relative for the sharp-entrance approximation. Neither weakens replay. |
| D7.5 | yes | Four ignore attributes retain reason strings naming open F3/F4 findings; the F5 citation test is enabled. |
| D7.6 | yes, qualified | D7.6 inventory below audits every spec, both replay test names, dataset location, row counts and error-name sets; not a complete argument-name ordering matrix. |
| D7.7 | yes | gate replay_guard: broken results are rejected |
| D7.8 | qualified | Existing docs/mutants reports record scoped sweeps and equivalent survivors; this row does not establish whole-crate mutation coverage. SKIPPED: mutation rerun; SKIPPED: coverage measurement (no coverage tool run). |
| D7.9 | BLOCKED (Wine runtime) | Excel lint and all later Excel checks now pass. Full gate exits 1 at the XLL Wine harness because its server directory is read-only; no GATE GREEN was observed. |
| D7.10 | SKIPPED X | fresh generator has no X rows without fluids; no upstream rejection counts can be measured, F2 |

## Findings

### F1 (grade C): CLOSED

The owner corrected D3.10: orifice kappa > 0, nozzle kappa > 1. No production correction was needed. Renamed the enabled misleading test to `d3_10_orifice_kappa_one_is_accepted`; it passes and still rejects zero/negative kappa. The old failure is historical evidence, not an open defect.

### F3 (grade C): OPEN — entrance and contraction contract conflicts

All three discrepancies reproduce. Distance entrance falls, rounded contraction at rc/d2=1 returns 0.014530087500000002, and equal-diameter beveled contraction returns InvalidInput d2. The passing D4.8–D4.10 tests pin these actual behaviors. Three new ignored f3 tests express the disputed criteria and fail explicitly. Rounded entrance at rc=0 remains approximately 0.5699935264, consistent with its four-digit doc but not exact 0.57. Resolve the contract with the owner before changing formulas.

### F2 (grade B): OPEN — incomplete independent verification

Fix 2 and this recheck close several unchecked statements (see table), but partial tests are not full proof. Remaining gaps include fresh point quotas/near-unity sweep, iteration/first-step evidence, argument-name ordering, exact tap isolation, all-surface fresh bits/error matrices and documentation inventories. No ignored numerical test is invented for an absent verification route. Route X needs fluids; public-api is not installed. llvm-cov 0.9.1 exists but llvm-tools-preview is missing; its attempted component setup failed on the read-only toolchain cache, so no coverage percentage is claimed.

### F4 (grade B): OPEN — incomplete public surfaces

The six extra functions lack root re-exports. `f4_d1_9_all_functions_are_reexported` fails on the first. The same six functions lack their f64/F32 wrappers in go/cgo/fluidfittingscgo.go; pure Go has them. These are inventory findings, not numerical failures. Production files remain unchanged.

### F5 (grade B): CLOSED — verification documentation reconciled

The enabled citation regression rejects unread non-missing locators. All 38 rustdocs now state the actual caller-type precision rule and spec sources without claiming any book or standard was read. D3.4/D3.5 match the approved diffuser equality and angle contract. The D6.10 example no longer matches its own prefix. D7.3 identifies both generated dataset directories; D7.4 distinguishes property bounds from strict per-row numerical replay. The new Rust documentation audits and the inventory below provide regression evidence. F2 remains open for the independent verification gaps listed above.

D6.1 units and ranges: fitting and basis diameter ratios allow any common length unit; valve diameters and meter lengths use metres, pressure uses Pa, density kg/m^3, velocity m/s, viscosity Pa s and mass flow kg/s. Cv and Kv retain their named US gal/min and m^3/h definitions. Angles are degrees; K, Darcy factors, beta, Reynolds numbers, expansibility and discharge coefficients are dimensionless. The Usage and Errors sections describe checked domains; recalled Reynolds/beta/diameter validity ranges are documented assumptions, not rejection thresholds. Diffuser equality and its inclusive 180-degree angle are covered by existing Rust edge tests. Source accuracy and measurement uncertainty remain missing where no source was read.

## D7.6 inventory

The Rust test `documentation_spec_test_and_dataset_inventory` checks this table against all 14 specs and the generated data, and confirms named replay tests exist in both precisions (replay_f64/replay_f32, or function-specific replay names in contraction.rs and orifice.rs). Dataset paths are relative to `tests/fixtures/`; `../data/` resolves to `tests/data/`. The f32 dataset has the same stem with `_f32`. Counts are value/error rows followed by the sorted error field names (including NoValue when present). Named-error replays check those fields against `Error::InvalidInput`; NoValue checks its variant. Constants have no error rows. This inventory is not a complete argument-name ordering matrix: it does not prove every bad argument combination or first-invalid ordering. Numerical results remain checked by the actual replay tests, not by counting rows.

| Function | Spec | Rust replay test file | Dataset (f64) | f64 values/errors: fields | f32 values/errors: fields |
|---|---|---|---|---|---|
| `change_k_basis` | `basis.yaml` | `tests/basis.rs` | `values.tsv` | 48/14: d1, d2, k1 | 48/14: d1, d2, k1 |
| `pressure_drop` | `basis.yaml` | `tests/basis.rs` | `values.tsv` | 24/12: k, rho, v | 24/12: k, rho, v |
| `k_from_pressure_drop` | `basis.yaml` | `tests/basis.rs` | `values.tsv` | 18/14: dp, rho, v | 18/14: dp, rho, v |
| `bend_rounded` | `bend.yaml` | `tests/bend.rs` | `values.tsv` | 192/21: angle, d, fd, rc | 192/21: angle, d, fd, rc |
| `bend_miter` | `bend.yaml` | `tests/bend.rs` | `values.tsv` | 10/6: angle | 10/6: angle |
| `contraction_sudden` | `contraction.yaml` | `tests/contraction.rs` | `values.tsv` | 22/11: d1, d2 | 20/11: d1, d2 |
| `contraction_rounded` | `contraction.yaml` | `tests/contraction.rs` | `values.tsv` | 49/16: d1, d2, rc | 49/16: d1, d2, rc |
| `contraction_conical` | `contraction.yaml` | `tests/contraction.rs` | `values.tsv` | 96/21: angle, d1, d2, fd | 96/21: angle, d1, d2, fd |
| `contraction_beveled` | `contraction_beveled.yaml` | `tests/contraction_beveled.rs` | `../data/contraction_beveled.tsv` | 48/6: angle, d1, d2, l | 48/6: angle, d1, d2, l |
| `diffuser_conical` | `diffuser.yaml` | `tests/diffuser.rs` | `values.tsv` | 198/21: angle, d1, d2, fd | 176/21: angle, d1, d2, fd |
| `diffuser_curved` | `diffuser_more.yaml` | `tests/diffuser_more.rs` | `../data/diffuser_more.tsv` | 24/4: d1, d2, l | 24/4: d1, d2, l |
| `diffuser_pipe_reducer` | `diffuser_more.yaml` | `tests/diffuser_more.rs` | `../data/diffuser_more.tsv` | 12/4: d1, fd1, fd2, l | 12/4: d1, fd1, fd2, l |
| `entrance_sharp` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 1/0:  | 1/0:  |
| `entrance_rounded` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 26/9: d, rc | 26/9: d, rc |
| `entrance_angled` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 8/6: angle | 8/6: angle |
| `entrance_beveled` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 112/15: angle, d, l | 112/15: angle, d, l |
| `entrance_distance` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 20/9: d, t | 20/9: d, t |
| `exit_normal` | `entrance.yaml` | `tests/entrance.rs` | `values.tsv` | 1/0:  | 1/0:  |
| `entrance_beveled_orifice` | `entrance_orifice.yaml` | `tests/entrance_orifice.rs` | `../data/entrance_orifice.tsv` | 60/6: angle, d, d_o, l | 60/6: angle, d, d_o, l |
| `expansion_sudden` | `expansion.yaml` | `tests/expansion.rs` | `values.tsv` | 33/11: d1, d2 | 30/11: d1, d2 |
| `mass_flow` | `flow.yaml` | `tests/flow.rs` | `values.tsv` | 324/32: d, d_o, dp, epsilon, mu, rho | 324/32: d, d_o, dp, epsilon, mu, rho |
| `differential_pressure` | `flow.yaml` | `tests/flow.rs` | `values.tsv` | 144/31: d, d_o, epsilon, mu, qm, rho | 144/31: d, d_o, epsilon, mu, qm, rho |
| `isa_1932_nozzle_coefficient` | `nozzle.yaml` | `tests/nozzle.rs` | `values.tsv` | 48/16: d, d_o, re_d | 48/16: d, d_o, re_d |
| `long_radius_nozzle_coefficient` | `nozzle.yaml` | `tests/nozzle.rs` | `values.tsv` | 48/15: d, d_o, re_d | 48/15: d, d_o, re_d |
| `venturi_nozzle_coefficient` | `nozzle.yaml` | `tests/nozzle.rs` | `values.tsv` | 15/11: d, d_o | 15/11: d, d_o |
| `nozzle_expansibility` | `nozzle.yaml` | `tests/nozzle.rs` | `values.tsv` | 63/27: d, d_o, kappa, p1, p2 | 54/27: d, d_o, kappa, p1, p2 |
| `orifice_coefficient` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 540/17: d, d_o, re_d | 540/17: d, d_o, re_d |
| `orifice_expansibility` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 84/26: d, d_o, kappa, p1, p2 | 72/26: d, d_o, kappa, p1, p2 |
| `orifice_pressure_loss` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 60/19: c, d, d_o, dp | 60/19: c, d, d_o, dp |
| `orifice_loss_coefficient` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 20/15: c, d, d_o | 20/15: c, d, d_o |
| `orifice_quarter_circle_coefficient` | `orifice_more.yaml` | `tests/orifice_more.rs` | `../data/orifice_more.tsv` | 17/3: d, d_o | 17/3: d, d_o |
| `orifice_coefficient_from_loss` | `orifice_more.yaml` | `tests/orifice_more.rs` | `../data/orifice_more.tsv` | 20/3: d_o, k | 20/3: d_o, k |
| `cv_to_kv` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 9/5: cv | 9/5: cv |
| `kv_to_cv` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 9/5: kv | 9/5: kv |
| `k_to_kv` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 56/10: d, k | 56/10: d, k |
| `kv_to_k` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 63/10: d, kv | 63/10: d, kv |
| `k_to_cv` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 56/10: d, k | 56/10: d, k |
| `cv_to_k` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 63/10: cv, d | 63/10: cv, d |

SKIPPED: coverage measurement; no llvm-cov or other coverage report was produced by this row. SKIPPED: mutation rerun; existing scoped reports are historical evidence only. `docs/mutants/1-diffuser-entrance.md` records 534 mutations (479 caught, two equivalent misses, 53 unviable); `2-diffuser.md` explains the two diffuser equivalents and initial timeouts. These reports do not establish exhaustive branch or input coverage across all 38 functions.

## Gate evidence

Historical recheck: two runs stopped with exit 123 at the Excel lint invocation (awk could not open a quoted filename); Excel manifest, custom-function/build and XLL steps were not reached. Those runs never produced GATE GREEN. This row reproduced exit 123, then replaced the find/xargs filename serialization with shell printf of glob-expanded filenames into the existing xargs/awk checks. `excel_lint_reason_scan_checks_real_input` rejects unnamed directives and missing reasons and accepts a named rule with a reason. No lint was disabled.

Budget recheck: repeated function documentation is condensed to precision and source/spec references; the full citation descriptions remain in the specs. Production Rust differs only in rustdoc. Net task growth is below the 400-line budget.

Current reconciliation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes **44 tests with four F3/F4 ignores**, 0.42 seconds. The enabled citation test and all three new documentation/inventory audits and the Excel directive-scan regression pass. Focused Clippy with warnings denied and `cargo fmt --all --check` pass. The full gate uses `TMPDIR="$PWD/target/tmp" XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 bash tools/gate.sh`; the latest full run exits **1**, status **BLOCKED (Wine runtime)**, and does not print GATE GREEN. A writable run-local XDG_RUNTIME_DIR did not redirect the Wine server away from its read-only runtime directory. No green gate is claimed. Lint standard v1 reports two counted baseline exceptions; no lint exception was added by this row.

Later outcomes from the latest full run:

- Excel metadata, strict TypeScript, eslint/typescript-eslint and Prettier, manifest, all **39 Node tests**, **3112 f64 replay rows across 38 functions**, and add-in build pass; Excel steps took 13 seconds. The existing Node malformed-directive test continues to extract and exercise the unchanged awk checks.
- XLL Windows static library, DLL/harness cross-build with warnings denied, clang-tidy and cppcheck complete successfully. The UDF harness cannot start under Wine: wineserver cannot create its server directory in read-only runtime storage. A direct retry with a writable run-local runtime directory produces the same failure. XLL runtime replay is **BLOCKED**, not passed or numerically failed.
- Rust/default and host no_std tests, all 40 doctests, embedded builds, C checks, Go lint/race/cross-builds, wasm (6176 equal-bit rows), Python (6237 tests), Perl (746 tests), and MATLAB replay (6176 rows, 942 status-coded rows, zero differences) pass their gate steps. Perl lint emits a filename-list diagnostic despite a successful step; this run does not independently prove exhaustive Perl lint coverage. MATLAB emits its output-location rejection diagnostic before its successful replay.

Budget recheck validation: the default gate stopped at a read-only staticcheck cache. A second full run with `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR` under `target/` passed Go analysis and all later checks through XLL cross-build, clang-tidy and cppcheck, then exited 1 at the Wine harness because wineserver still selected read-only runtime storage. No GATE GREEN was observed.

The full gate must be rerun where Wine can create its runtime server directory before D7.9 can close. Coverage and mutation limitations remain as stated above.

SVERIF: C 2026-12-06 4092578824ce472742cbbda98140413eb0df9c8a
