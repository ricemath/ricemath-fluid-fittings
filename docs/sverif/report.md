# SVERIF: release 0.1 against docs/sverif/dod.md

## Independent recheck

Rechecked 2027-01-01 against task base
`1a223c52e597581e0e78e076ed126dce76af4869`. Grade **B**: F2 is the
only open finding and has grade B. F1, F3, F4 and F5 remain closed on the
focused evidence below. No implementation, fixture or tolerance was corrected.
The current results in this section supersede historical counts and outcomes.

`nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --nocapture`
reran the original suite: **60 passed, 0 failed, 0 ignored** (0.27 s).
The new `independent_recheck_grade_matches_open_findings` first failed because
this independent record was absent. Final focused results are recorded below.
The default suite does not execute the optional runtime binding matrix unless
`SVERIF_BINDINGS=1` is set; its default pass alone is not binding evidence.

### Current statement table

| Statement | Rechecked result | Evidence and limits |
|---|---|---|
| D1.6 | SKIPPED X; F2 open | `python3 -I -c 'import fluids'` fails with `ModuleNotFoundError: No module named 'fluids'`; no upstream inventory was obtained. |
| D1.13 | yes, structural only | READ `src/float.rs`: private sealing trait implemented only for f32/f64; the historical compile-fail experiment is not claimed to pass. |
| D2.1 | LIMIT L-SOURCE (B) | Both Cv/Kv conversion functions are withdrawn: no free primary source for Kv was found. No numerical test was run for them. |
| D2.2 | partial O; SKIPPED X; L-SOURCE (B) | Active `k_to_cv` and `cv_to_k` pass fresh O replays. `k_to_kv` and `kv_to_k` are withdrawn for the Kv source limit. No upstream difference was measured. |
| D2.3 to D2.15, D2.16, D2.17 | yes O for active scope; SKIPPED X | `fresh_points_f64`, `fresh_points_f32`, `d2_fresh_point_quotas_and_f64_gaps`: 304 stored active rows plus 12 constant rows across 30 active original functions; three orifice taps only in flow. Eight original functions and nozzle flow paths are withdrawn. No 38-function numerical coverage is claimed. |
| D3.16 | reachability and reason pass; LIMIT L-ITER-COUNT (B) | `d3_16_no_convergence_search`, `d3_16_d3_19_iteration_count_has_no_public_observable`; READ `src/flow.rs` bounded `0..100` loop. The public API gives no iteration count; the test checks the error reason, not an executed update count. |
| D3.19 | LIMIT L-SOURCE (B) | Venturi flow depends on a withdrawn coefficient. The old first-update numerical comparison was not rerun; no executed iteration count or owner acceptance is claimed. |
| D5.11, D5.12, D5.16 | yes, active scope; qualified | `f4_d1_9_all_functions_are_reexported`, `f4_surfaces_are_inventoried_as_complete` pass. All six extra cgo wrappers exist in both types; withdrawn exports are error stubs, not active numerical models. The historical no/missing-wrapper statements are superseded. |
| D5.19, D5.20 | qualified | A C version checks the linked library, not a distinct cgo version API. The matrix does not establish a literal SAFETY comment at every declaration. These qualifications remain in F2. |
| D6.8 | inventory pass; gate examples deferred | `d5_d6_binding_evidence_is_reproducible` passes and enumerates 38/38 base names in each of eight binding documents. Names include withdrawn stubs; presence does not prove an active calculation. The historical no result is superseded for this inventory. |
| D7.5 | yes | No ignore attribute remains in `tests/sverif.rs`; the original 60 tests all ran. |
| D7.8 | SKIPPED: coverage measurement; SKIPPED: mutation rerun | READ `docs/mutants/1-diffuser-entrance.md` and `docs/mutants/2-diffuser.md`: historical scoped sweeps only, not complete current coverage. Long measurements belong to factory verification and were not run. |
| D7.9 | DEFERRED to factory | The full gate was not run, as explicitly required by this session. Historical failures and GATE GREEN records do not certify this head. |
| D7.10 | SKIPPED X | Fresh route-X accounting prints accepted 0, rejected 0 and SKIPPED counts for all 30 active functions (316 total rows). Zero accepted/rejected is absence of data, not measured agreement. Current per-function counts are in the accounting table below. |

**L-SOURCE (grade B)** remains a verification limit: `docs/withdrawn.txt`
closes eight original functions and the dependent nozzle-meter paths. The nozzle
fitted coefficients trace only to a paid standard; the quarter-circle correlation
has a paid-document dependency and a differing constant; the Kv definition lacks
a free primary source. These cannot be validated or reopened by using forbidden
sources. An acceptable independent source and the owner's reopening decision
would be required. Rechecking a stub's error behavior does not close this limit.

Focused integrity commands all exit 0: `python3 -I tools/check_withdrawn.py`
(`withdrawn list ok`), `python3 -I tools/check_fixtures.py` (5 files match
MANIFEST), and `python3 -I tools/check_specs.py` (14 specs, 38 function signatures,
all consistent). Isolated Python imports mpmath 1.3.0, so no fallback interpreter
was needed. No external source was fetched or forbidden source read.
The `mw-test tests/sverif.rs` wrapper failed before running tests because it
appended unsupported `--collect-only` to cargo; the repository's focused cargo
command was used instead.

### Final focused evidence

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: **61 passed, 0 failed, 0 ignored** (0.29 s), including the new grade regression and all closed-finding tests.
- `nice -n 10 cargo test --offline --locked -j 2 --no-default-features --test sverif`: **61 passed, 0 failed, 0 ignored** (0.22 s).
- `SVERIF_BINDINGS=1 XDG_CACHE_HOME="$PWD/target/sverif-cache" TMPDIR="$PWD/target/sverif-tmp" nice -n 10 cargo test --offline --locked -j 2 --test sverif d5_runtime_binding_matrix -- --nocapture`: **1 passed**, 28.10 s. Freshly built C and wasm artifacts were used. The matrix checked 1,146 f64 and 1,104 f32 rows: active numerical results plus boundaries/errors, including withdrawn-stub errors. C/Python inventory, detail fields, bits and three core error kinds passed; wasm names/bits/boundaries/errors passed; pure Go tolerances/errors and cgo exact bits passed with every wrapper present. This supersedes historical D5.11/D5.12 no and D5.16 missing-wrapper findings; it does not reopen any withdrawn calculation.
- `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`: exit 0.
- `cargo fmt --all --check`, `python3 -I tools/parts.py --check`, `python3 -I tools/check_withdrawn.py`, `python3 -I tools/check_fixtures.py`, and `python3 -I tools/check_specs.py`: exit 0.
- Full gate, coverage and long mutation checks: **not run**, reserved for the factory. No full-gate pass is claimed for this head.

## Current repair record

Historical repair context: this repair does not assign a grade. The evidence and limitations for every open
finding and historical SKIPPED or no result are recorded in
`docs/sverif/followups.md`, under Current finding dispositions.
The remainder of this report is a historical verification record. Its counts,
grades, missing-wrapper statements, ignore statements and pending decisions must
be read in their dated context, not as the current API contract.

The current scope is constrained by `docs/withdrawn.txt`. Eight original numerical
functions and nozzle-meter flow paths are withdrawn. Their old numerical checks
must not be regenerated or rerun. The remaining 30 original functions have fresh
route O coverage; route X still has no upstream values because isolated Python
cannot import fluids (`ModuleNotFoundError`). D1.6, D2.1, D2.2, D2.3 to D2.15 and
D7.10 therefore retain their unavailable-source limit, rather than invented counts.

L-ITER-COUNT remains an observation limit for D3.16 and D3.19. The public flow API
returns a value or error, not an iteration count. The bounded loop can be inspected
in `src/flow.rs`; the enabled test checks the public NoConvergence reason. It does
not measure the number of updates. The old venturi identity claim is superseded
by withdrawal, and no owner acceptance of a limit is claimed.

All existing finding tests are enabled (0 ignored). The current repair adds two
regressions for the disposition ledger and withdrawal/tool limits. No numerical
formula, fixture, tolerance, API or lint exception is changed. The historical
D5.11/D5.12 no entries are superseded by the F4 inventory tests and the active
binding matrix, not by the date or grade of an earlier report.

Coverage and mutation measurements remain unclaimed. The full gate is reserved
for the factory by the session instructions; focused results are recorded in the
current follow-up record and worker notes. Historical gate failures do not describe
a new gate run, and historical green results do not certify this head.

## Historical verification record

The Binding verification R2-5 section below supersedes the earlier binding and gate evidence. Earlier recheck results and findings are retained as history.

Base commit: 4092578824ce472742cbbda98140413eb0df9c8a. Grade: C (open F3).
Reconciled 2026-12-06. The merged verification work preserves the arithmetic and public contracts, expands the fresh oracle dataset, completes root exports and Go/cgo wrappers, and corrects rustdoc, unread citation metadata and verification statements.

The merged verification suite retains the core numerical checks and documentation/inventory audits. The unread-citation and root-export regressions are enabled; only the open F3 finding tests remain ignored. Current results are recorded under Gate evidence.

Rechecked 2026-12-06 after both fix rows; contraction contract reconciliation below supersedes the historical contraction results.

`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: **39 passed, 5 ignored**, 0.41 seconds (historical run before contraction reconciliation).
`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: **51 passed, 1 ignored** (final run of this reconciliation).
The two contraction finding tests are now enabled; the remaining ignored finding test is named below.

Core verification update: 400 independent rows generated by `tools/sverif/fresh_points.py` v2,
using isolated Python with mpmath 1.4.1 and numpy 2.3.5. The generated header records versions.
Rows with no precision tag use exact f32 inputs and run in both types; `f64` preserves small gaps.
The generator imports only the approved oracle modules and public fluids APIs, never crate code.
System Python lacks mpmath; the isolated oracle Python lacks fluids. Route X remains SKIPPED.
The new quota regression first failed on the original data (`cv_to_kv: 5 < 6`).

## Historical statement table

A qualified result identifies partial evidence, rather than claiming the entire statement is proved.
CMD audits below used Python standard-library parsing of the named repository files; READ means direct inspection.

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.5 | yes | CMD public declaration/spec comparison: 38 generic functions, including all 32 planned functions; multiline trailing commas are formatting only |
| D1.6 | SKIPPED | isolated import of fluids fails with ModuleNotFoundError; upstream inventory cannot be enumerated |
| D1.7 | yes | CMD public-function inventory contains no tee function |
| D1.8 | yes | `check_specs.py`: 14 specs, 38 functions, 38 implemented; extra-module Rust replays pass in gate |
| D1.9 | yes | six root exports added; `f4_d1_9_all_functions_are_reexported` is enabled and passes, F4 closed |
| D1.10 to D1.12 | yes | READ lib.rs/meter.rs, version unit test, generic declarations and fresh_points in both types; exact constants in d2_5_d4_3_exact_special_values |
| D1.13 | yes (READ) | Float requires private::Sealed; only f32/f64 implement it. Compile-fail retry did not produce the expected sealed-bound diagnostic; this is structural evidence only |
| D1.14 | yes | CMD no todo!, unimplemented!, panic! or lint allow in src; unsafe token is only forbid(unsafe_code) |
| D1.15 | yes | all 14 spec files have status implemented; check_specs passes |
| D1.16 | yes | cargo tree shows libm 0.2.16 only; gate no-default-features tests and embedded build pass; no allocation API in production source (String token is in error unit tests) |
| D1.17 | yes | READ Error: non_exhaustive, InvalidInput {name, reason}, NoValue {reason}, NoConvergence {reason} |
| D2.1 | yes O; SKIPPED X | fresh_points_f64/f32 meet six-point quotas for both unit conversions; public-call X mapping implemented, fluids unavailable |
| D2.2 | yes O; SKIPPED upstream difference | all four exact-definition conversions meet six-point quotas; raw public-call values are retained for difference checks when fluids is available |
| D2.3 to D2.15 | yes O; SKIPPED X | fresh_points_f64/f32 replay 400 generated rows; quota test enforces six shared points per function, six per tap, four per meter code, four on each diffuser branch |
| D2.16 | yes | each shared input is exact in f32, independently checked against its own oracle value and f32 bound |
| D2.17 | yes (new gaps) | quota test requires f64-only 2^-30 and 2^-45 points for nine vanishing-loss functions; fresh_points_f64 checks their relative bounds; existing fixture replay retains G5 points |
| D3.1 | yes, with documented ordering distinction | d3_1_first_error_names_both_types checks every single NaN and every suffix of multiple NaNs for all 36 argument-taking functions; ratio checks validate the small diameter first, which differs from literal signature order |
| D3.2 | yes | d3_2_infinite_inputs_rejected_f64/f32 |
| D3.3, D3.4, D3.10 | yes, qualified | d3_3_d3_4_d3_10_ordering_limits; F1 closed. Diffuser accepts equality with zero loss; reverse ordering reports d1. DOD now agrees with spec/diffuser.yaml and tests/diffuser.rs equal_diameters; F5 closed. |
| D3.5, D3.6 | yes | d3_5_d3_6_angle_and_non_negative_ends |
| D3.7 | yes, qualified | d3_7_contraction_rounded_ratio_range_and_continuity: f64 continuity near 1; independent endpoint rational evidence now added by f3_d4_9_rounded_endpoint_keeps_formula |
| D3.8 | yes | d3_8_diffuser_branch_at_20_degrees |
| D3.9 | yes | d3_9_flow_arguments |
| D3.11, D3.12 | yes | d3_11_d3_12_extreme_inputs_f64/f32 |
| D3.13 | yes | d3_13_f32_overflow_is_no_value |
| D3.14 | yes, qualified | 12 points over six functions compare f32 with crate f64, not an independent oracle |
| D3.15 | yes | d3_15_negative_zero_is_zero |
| D3.16 | yes reachability; LIMIT L-ITER-COUNT | existing search finds public NoConvergence; public API exposes no iteration count, so the 100-step timing claim is not proved |
| D3.17 | yes | d3_17_all_error_variants_are_reachable exercises InvalidInput, NoValue and the existing NoConvergence grid |
| D3.18 | yes | d3_18_display_names_argument_or_reason |
| D3.19 | yes result identity; LIMIT L-ITER-COUNT | d3_19_venturi_equals_independent_first_step compares all four fresh venturi mass-flow points to an independent closed-form first update and oracle; does not prove one executed iteration. LIMIT L-ITER-COUNT: the public API has no iteration count; venturi nozzle C is independent of Re, so one and two updates give identical bits (d3_16_d3_19_iteration_count_has_no_public_observable); the only public trace of the bound is the NoConvergence reason text "100 steps". Owner agreement to record this limit is pending |
| D4.1, D4.2, D4.4 | yes | d4_round_trips |
| D4.3 | yes | d2_5_d4_3_exact_special_values |
| D4.5 | yes | d4_5_pressure_drop_even_in_v_linear_in_rho_and_k |
| D4.6 | yes | d4_6_sudden_expansion_and_contraction_in_beta |
| D4.7 | yes | d4_7_bends plus gate tests/bend.rs miter_at_90 and rounded_frictionless (the missing value checks from fix 2) |
| D4.8 | yes | d4_8_entrances, f3_d4_8_distance_follows_published_correlation, f3_d4_8_rounded_zero_radius_is_the_correlation_endpoint; owner decision, F3 entrance part resolved |
| D4.9 | yes | d4_9_contraction_monotone; enabled f3_d4_9_rounded_endpoint_keeps_formula proves the approved nonzero endpoint with independent exact rational evidence, f64/f32 |
| D4.10 | yes | d4_10_contraction_equal_diameters_give_zero; enabled f3_d4_10_beveled_equal_diameters_are_zero checks exact zero, f64/f32, and invalid bevel arguments |
| D4.11 to D4.14 | yes | corresponding d4_11 through d4_14 tests pass |
| D4.15 | yes | d4_15_flow_monotone checks dp/rho mass-flow and qm pressure monotonicity for all six meter codes (all three orifice taps and all nozzles) |
| D4.16, D4.17 | yes | d4_16_series_expansion_contraction_basis_change; d4_17_orifice_coefficient_from_loss_inverts_loss_coefficient |
| D4.18 | yes | d4_18_orifice_taps_differ_only_by_tap_term isolates the two RHG tap terms against corner taps at six geometries, including both sides of the small-diameter correction |
| D4.19 | yes at tested points | four threads, each checking 100 calls against serial bit baselines in f64 and f32 for every generated function; exact constants checked separately |
| D5.1, D5.2 | yes | CMD header: 79 names; every one of 38 functions has both precisions |
| D5.3, D5.4 | yes, qualified | gate C unit, input, replay, thread and smoke tests exercise details; complete every-argument detail matrix not independently inventoried, F2 |
| D5.5 | yes | CMD capi/src has no thread_local, static mut, Mutex or RwLock |
| D5.6 | yes | gate type checker: 38 members of Functions equal the wasm module |
| D5.7 to D5.9 | yes (see Binding verification R2-5) | d5_runtime_binding_matrix checks mapping in C, wasm, Python and Go; recheck 2: 58 tests pass, 0 ignored |
| D5.10 | yes | go/go.mod has no require; go/go.sum absent; gate standard-library check passes |
| D5.11, D5.12 | yes | go/cgo now wraps all six extras in f64 and F32 forms; `TestExtraWrappers` checks values and InvalidInput mapping, F4 closed |
| D5.13, D5.14 | yes, qualified | all 76 typed numeric declarations found; exact runtime __all__/stub parity still needs enumeration, F2 |
| D5.15 | yes, qualified | gate Rust/C/Go, wasm (6176 equal-bit rows) and Python (6237 passing tests) replays passed; extra functions use tests/data rather than tests/fixtures |
| D5.16 | qualified (see Binding verification R2-5) | 174 fresh rows compare C/wasm/Python bits and Go tolerances; recheck 2 reran them |
| D5.17 to D5.19 | yes, qualified (see Binding verification R2-5) | matrix covers three error kinds and versions; cgo version limit remains |
| D5.20 | yes, qualified | core forbids unsafe; READ C/wasm boundary SAFETY comments; no exhaustive association audit, F2 |
| D6.1 | yes, qualified | All 38 rustdocs retain Usage/domain/unit notes and now name their spec sources with locator missing/read none. documentation_precision_and_sources_cover_all_functions audits precision/source sections; recalled validity limits remain unverified source claims, not enforced ranges. |
| D6.2 | yes | All 38 rustdocs state caller-type computation, coefficient conversion and type-specific libm; no f64-evaluate-and-round-once promise. Tests audit the implemented rule; arithmetic is unchanged. |
| D6.3 | yes | cargo test gate: 40 doctests pass, including examples for all 38 functions |
| D6.4 | yes | Enabled f5_d6_4_unread_citations_have_missing_locators checks all 14 specs; unread route-X citations now have locator missing and retain read:none. |
| D6.5 | yes | all 14 specs have every named field; check_specs passes |
| D6.6 | yes | READ PLAN: C/wasm/Python are listed as completed release rows; tees/book tables are deferred |
| D6.7 | yes | CMD all 64 accuracy table cells equal validation-report.json to displayed precision; gate regenerated JSON matches |
| D6.8 | yes (see D6.8 below) | document inventory finds 38/38 base names in all eight binding documents |
| D6.9 | yes | release checklist states nothing published and publish=false; Cargo.toml agrees |
| D6.10 | yes (generic example corrected) | documentation_contract_and_validation_limits_are_explicit constructs the home prefix from components and checks the DOD/report; this is not an exhaustive scan for every possible machine or branch name. |
| D7.1 | yes | three fixture files only; check_fixtures: 5 files match MANIFEST; generated headers retained |
| D7.2 | yes | READ oracle linkage-token hits are package-name docstrings only; imports do not call the crate |
| D7.3 | yes | documentation_spec_test_and_dataset_inventory checks the 38-function/two-precision inventory below: 32 core functions under tests/fixtures and six under tests/data. |
| D7.4 | yes (reconciled) | Row-bound numerical replay is unchanged. Properties have separate bounds: tests/bend.rs miter_at_90 uses 1e-7 relative for a rounded reference; entrance_orifice limits_and_scale uses 1e-3 relative for the sharp-entrance approximation. Neither weakens replay. |
| D7.5 | yes | Recheck 3: no test in tests/sverif.rs carries an ignore attribute (59 passed, 0 ignored); the F3, F4 root-export and F5 citation tests are enabled. |
| D7.6 | yes, qualified | D7.6 inventory below audits every spec, both replay test names, dataset location, row counts and error-name sets; not a complete argument-name ordering matrix. |
| D7.7 | yes | gate replay_guard: broken results are rejected |
| D7.8 | qualified | Existing docs/mutants reports record scoped sweeps and equivalent survivors; this row does not establish whole-crate mutation coverage. SKIPPED: mutation rerun; SKIPPED: coverage measurement (no coverage tool run). |
| D7.9 | BLOCKED (Wine runtime) | Excel lint and all later Excel checks now pass. Full gate exits 1 at the XLL Wine harness because its server directory is read-only; no GATE GREEN was observed. |
| D7.10 | SKIPPED X | the generated header defines missing X as SKIPPED: fluids unavailable; per-function accounting below; rejected counts cannot be measured without upstream values |

## Findings

### F1 (grade C): CLOSED

Independent evidence, 2027-01-01: `d3_10_orifice_kappa_one_is_accepted` passes in the independent recheck; no formula repair was needed.

The owner corrected D3.10: orifice kappa > 0, nozzle kappa > 1. No production correction was needed. Renamed the enabled misleading test to `d3_10_orifice_kappa_one_is_accepted`; it passes and still rejects zero/negative kappa. The old failure is historical evidence, not an open defect.

### F3 (grade C): CLOSED — entrance and contraction contract conflicts (recheck 2, 2026-12-06)

Independent evidence, 2027-01-01: `f3_d4_8_distance_follows_published_correlation`, `f3_d4_8_rounded_zero_radius_is_the_correlation_endpoint`, `f3_d4_9_rounded_endpoint_keeps_formula`, `f3_d4_10_beveled_equal_diameters_are_zero` and `f3_contraction_contract_evidence_agrees` all pass. All are enabled; older ignore wording below is historical.

Contraction portion CLOSED for core behavior, independent evidence, and Rust replay expectations. Recheck 2: `cargo test --offline --test sverif` passes 58 tests with 0 ignored, and `tools/gate.sh` ends with GATE GREEN, so the earlier native replay block is gone. F3 is closed. Owner decision: Option 3 retains the rounded formula and makes beveled equality return zero (no area change); the owner may revisit. D4.9 and D4.10 now state these contracts, and `f3_contraction_contract_evidence_agrees` checks the DOD/report evidence links.

At `rc/d2 = 1`, the rounded formula has `lambda = 1` and reduces to `0.0696 * 0.431 * (1 - beta) * (1 - beta^5)`. At `beta = 1/2`, exact rational arithmetic gives `(696/10000)(431/1000)(1/2)(31/32) = 9299256/640000000 = 0.0145300875`. The enabled `f3_d4_9_rounded_endpoint_keeps_formula` compares f64 (including scaled lengths) and f32 with this independent calculation using 16 epsilon relative bounds. The rounded implementation is unchanged; no fixture values were added or edited and no book text was read.

The enabled `f3_d4_10_beveled_equal_diameters_are_zero` proves exact zero for valid equal diameters in both types, including extreme finite diameters and lengths. Bevel length and angle checks still precede zero; invalid length, angle, and expanding geometry are covered. Equality is an explicit physical contract, not a claim that the singular beveled formula has a zero limit as beta approaches one. The authorized replay tests now assert zero for the historical `(1, 1, 0, 30)` error row in both types; all other generated rows keep their original expectations and all generated data stays unchanged.

F3 entrance part was resolved by the owner (option 1; see the entrance paragraph above): distance entrance falls, and rounded entrance at zero radius is approximately 0.5699935264 rather than exact 0.57. The D4.8 finding test remains ignored pending its separate owner decision.

### F2 (grade B): OPEN — incomplete independent verification

Independent recheck, 2027-01-01: the active route O and closed-finding regressions
pass, but route X remains SKIPPED because isolated Python cannot import fluids.
D1.6, the active parts of D2.1 to D2.15, and D7.10 are not established by upstream
values. D2.1 and the other withdrawn numerical requirements retain **L-SOURCE
(grade B)** for the reasons above; no forbidden source was used.

**L-ITER-COUNT (grade B)** remains for D3.16: public NoConvergence reachability
and the 100-step reason pass, and the source bounds the loop, but no executed
count is observable. D3.19 is withdrawn; its old numerical identity is not
current evidence. No owner decision accepting this limit is assumed.
D7.8 coverage and long mutation measurements, and D7.9 full-gate verification,
remain deferred to the factory. Binding qualifications about cgo version and
exhaustive SAFETY-comment association remain explicit rather than silently closed.
These are all limits of F2, the only open graded finding; the grade remains B.

### F4 (grade B): CLOSED — public surfaces completed

Independent evidence, 2027-01-01: `f4_d1_9_all_functions_are_reexported` and `f4_surfaces_are_inventoried_as_complete` pass. Runtime binding results are recorded in the independent recheck; the historical missing-wrapper no results are superseded.

The six extra functions are now re-exported at the crate root and `f4_d1_9_all_functions_are_reexported` runs without an ignore. go/cgo/fluidfittingscgo.go has f64 and F32 wrappers for all six through the existing C boundary; `TestExtraWrappers` in go/cgo/fluidfittingscgo_test.go compares both precisions with the pure Go core and checks the InvalidInput mapping. No formula changed.

### F5 (grade B): CLOSED — verification documentation reconciled

Independent evidence, 2027-01-01: `documentation_precision_and_sources_cover_all_functions`, `documentation_contract_and_validation_limits_are_explicit`, `f5_d6_4_unread_citations_have_missing_locators`, `open_findings_have_current_dispositions` and `verification_limits_respect_withdrawals_and_missing_tools` pass. Current scope respects withdrawal and no grade is inferred from a repair label.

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
| `mass_flow` | `flow.yaml` | `tests/flow.rs` | `values.tsv` | 162/31: d, d_o, dp, epsilon, mu, rho | 162/31: d, d_o, dp, epsilon, mu, rho |
| `differential_pressure` | `flow.yaml` | `tests/flow.rs` | `values.tsv` | 72/30: d, d_o, epsilon, mu, qm, rho | 72/30: d, d_o, epsilon, mu, qm, rho |
| `nozzle_expansibility` | `nozzle.yaml` | `tests/nozzle.rs` | `values.tsv` | 63/27: d, d_o, kappa, p1, p2 | 54/27: d, d_o, kappa, p1, p2 |
| `orifice_coefficient` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 540/17: d, d_o, re_d | 540/17: d, d_o, re_d |
| `orifice_expansibility` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 84/26: d, d_o, kappa, p1, p2 | 72/26: d, d_o, kappa, p1, p2 |
| `orifice_pressure_loss` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 60/19: c, d, d_o, dp | 60/19: c, d, d_o, dp |
| `orifice_loss_coefficient` | `orifice.yaml` | `tests/orifice.rs` | `values.tsv` | 20/15: c, d, d_o | 20/15: c, d, d_o |
| `orifice_coefficient_from_loss` | `orifice_more.yaml` | `tests/orifice_more.rs` | `../data/orifice_more.tsv` | 20/3: d_o, k | 20/3: d_o, k |
| `k_to_cv` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 56/10: d, k | 56/10: d, k |
| `cv_to_k` | `valve.yaml` | `tests/valve.rs` | `values.tsv` | 63/10: cv, d | 63/10: cv, d |

SKIPPED: coverage measurement; no llvm-cov or other coverage report was produced by this row. SKIPPED: mutation rerun; existing scoped reports are historical evidence only. `docs/mutants/1-diffuser-entrance.md` records 534 mutations (479 caught, two equivalent misses, 53 unviable); `2-diffuser.md` explains the two diffuser equivalents and initial timeouts. These reports do not establish exhaustive branch or input coverage across all 38 functions.

## Core route X accounting

The 1e-9 relative filter is applied by `d2_route_x_public_values_and_exact_conversion_difference`
to raw upstream values, not silently in the generator. Accepted X values are compared with the crate
using the X acceptance bound plus the type's oracle rounding bound. The four exact-definition
K/unit conversions are checked for the documented rounding difference (relative 0.0002 to 0.001)
rather than required to agree with X. Both directions of Cv/Kv are required to agree at 1e-9.
Current recheck: all 30 active functions below are **SKIPPED: fluids package unavailable**.
No rejection count can be measured without upstream values. The test prints zero
accepted/rejected and the following skipped counts; withdrawn functions have no
rows and were not tested for values. Constant rows are added by the Rust reader.

| Function | O rows | X accepted | X rejected at 1e-9 | X skipped |
|---|---:|---|---|---:|
| `bend_miter` | 9 | SKIPPED | SKIPPED | 9 |
| `bend_rounded` | 9 | SKIPPED | SKIPPED | 9 |
| `change_k_basis` | 9 | SKIPPED | SKIPPED | 9 |
| `contraction_beveled` | 9 | SKIPPED | SKIPPED | 9 |
| `contraction_conical` | 13 | SKIPPED | SKIPPED | 13 |
| `contraction_rounded` | 16 | SKIPPED | SKIPPED | 16 |
| `contraction_sudden` | 11 | SKIPPED | SKIPPED | 11 |
| `cv_to_k` | 9 | SKIPPED | SKIPPED | 9 |
| `differential_pressure` | 12 | SKIPPED | SKIPPED | 12 |
| `diffuser_conical` | 14 | SKIPPED | SKIPPED | 14 |
| `diffuser_curved` | 14 | SKIPPED | SKIPPED | 14 |
| `diffuser_pipe_reducer` | 14 | SKIPPED | SKIPPED | 14 |
| `entrance_angled` | 7 | SKIPPED | SKIPPED | 7 |
| `entrance_beveled` | 8 | SKIPPED | SKIPPED | 8 |
| `entrance_beveled_orifice` | 9 | SKIPPED | SKIPPED | 9 |
| `entrance_distance` | 9 | SKIPPED | SKIPPED | 9 |
| `entrance_rounded` | 9 | SKIPPED | SKIPPED | 9 |
| `entrance_sharp` | 6 | SKIPPED | SKIPPED | 6 |
| `exit_normal` | 6 | SKIPPED | SKIPPED | 6 |
| `expansion_sudden` | 11 | SKIPPED | SKIPPED | 11 |
| `k_from_pressure_drop` | 9 | SKIPPED | SKIPPED | 9 |
| `k_to_cv` | 9 | SKIPPED | SKIPPED | 9 |
| `mass_flow` | 12 | SKIPPED | SKIPPED | 12 |
| `nozzle_expansibility` | 9 | SKIPPED | SKIPPED | 9 |
| `orifice_coefficient` | 18 | SKIPPED | SKIPPED | 18 |
| `orifice_coefficient_from_loss` | 9 | SKIPPED | SKIPPED | 9 |
| `orifice_expansibility` | 9 | SKIPPED | SKIPPED | 9 |
| `orifice_loss_coefficient` | 14 | SKIPPED | SKIPPED | 14 |
| `orifice_pressure_loss` | 14 | SKIPPED | SKIPPED | 14 |
| `pressure_drop` | 9 | SKIPPED | SKIPPED | 9 |

## Gate evidence

Historical recheck: two runs stopped with exit 123 at the Excel lint invocation (awk could not open a quoted filename); Excel manifest, custom-function/build and XLL steps were not reached. Those runs never produced GATE GREEN. This row reproduced exit 123, then replaced the find/xargs filename serialization with shell printf of glob-expanded filenames into the existing xargs/awk checks. `excel_lint_reason_scan_checks_real_input` rejects unnamed directives and missing reasons and accepts a named rule with a reason. No lint was disabled.

Budget recheck: repeated function documentation is condensed to precision and source/spec references; the full citation descriptions remain in the specs. Production Rust differs only in rustdoc. Net task growth is below the 400-line budget.

Historical documentation reconciliation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes **44 tests with four F3/F4 ignores**, 0.42 seconds. The enabled citation test and all three new documentation/inventory audits and the Excel directive-scan regression pass. Focused Clippy with warnings denied and `cargo fmt --all --check` pass. The full gate uses `TMPDIR="$PWD/target/tmp" XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 bash tools/gate.sh`; the latest full run exits **1**, status **BLOCKED (Wine runtime)**, and does not print GATE GREEN. A writable run-local XDG_RUNTIME_DIR did not redirect the Wine server away from its read-only runtime directory. No green gate is claimed. Lint standard v1 reports two counted baseline exceptions; no lint exception was added by this row.

Historical full-gate outcomes before this merge:

- Excel metadata, strict TypeScript, eslint/typescript-eslint and Prettier, manifest, all **39 Node tests**, **3112 f64 replay rows across 38 functions**, and add-in build pass; Excel steps took 13 seconds. The existing Node malformed-directive test continues to extract and exercise the unchanged awk checks.
- XLL Windows static library, DLL/harness cross-build with warnings denied, clang-tidy and cppcheck complete successfully. The UDF harness cannot start under Wine: wineserver cannot create its server directory in read-only runtime storage. A direct retry with a writable run-local runtime directory produces the same failure. XLL runtime replay is **BLOCKED**, not passed or numerically failed.
- Rust/default and host no_std tests, all 40 doctests, embedded builds, C checks, Go lint/race/cross-builds, wasm (6176 equal-bit rows), Python (6237 tests), Perl (746 tests), and MATLAB replay (6176 rows, 942 status-coded rows, zero differences) pass their gate steps. Perl lint emits a filename-list diagnostic despite a successful step; this run does not independently prove exhaustive Perl lint coverage. MATLAB emits its output-location rejection diagnostic before its successful replay.

Budget recheck validation: the default gate stopped at a read-only staticcheck cache. A second full run with `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR` under `target/` passed Go analysis and all later checks through XLL cross-build, clang-tidy and cppcheck, then exited 1 at the Wine harness because wineserver still selected read-only runtime storage. No GATE GREEN was observed.

The full gate must be rerun where Wine can create its runtime server directory before D7.9 can close. Coverage and mutation limitations remain as stated above.

Current contraction reconciliation: the initial focused run reproduced both replay failures for the historical `(1, 1, 0, 30)` error row. The replay now checks the approved exact-zero result for that row only, with 49 value assertions and five error assertions per type. Focused default-mode and no_std host validation pass: `tests/contraction.rs` 11 tests, `tests/contraction_beveled.rs` five tests, and `tests/sverif.rs` 42 tests with three unrelated finding-linked ignores. Each suite completes in under one second. The initial full gate exited **1** at Go staticcheck because its default cache is read-only. Rerunning with checkout-local `XDG_CACHE_HOME` and `TMPDIR` resolves that environment issue.

The cache-adjusted `nice -n 10 tools/gate.sh` exits **1** in the WebAssembly replay step: `contraction_beveled.tsv: row 50 gave a value, wanted InvalidInput:d2`. This failure comes from `wasm/examples/fixture_results.rs`, before Node replay starts. Its native-results generator still enforces the historical equality error column; both generated precision files contain the superseded row. That file is outside this packet's allowed paths. `NEEDS_OWNER.json` requests authorization to align this consumer with the same exact-zero contract while preserving all generated data and other expectations. No gate check was bypassed; GATE GREEN has not been reached.

Before that failure the rerun passes 59 gate prerequisite tests, fixture integrity, specs, rustdoc, formatting, workspace Clippy, all lint steps through shell lint, workspace/default/no_std Rust tests, the validation report comparison, documentation, embedded builds, C checks/examples, Go build/vet/format/staticcheck/golangci-lint/race tests/benchmarks/cross builds, and WebAssembly build/types. Later gate steps remain unverified in this run.

Historical gate evidence before contraction reconciliation follows.

Both required run-local TMPDIR/XDG_CACHE_HOME gate runs exit **123** at `Excel: eslint (typescript-eslint strict) and prettier --check`: awk reports that it cannot open a quoted Excel filename (No such file or directory). Neither run prints GATE GREEN. No lint/gate check was bypassed and no protected tool file was changed.
Before that failure both runs pass Rust/default and no_std tests, Clippy, documentation, embedded builds, C checks, Go checks, wasm types/replay (6176 equal-bit rows), Python (6237 tests), Perl (746 tests), and MATLAB replay (6176 rows, 942 status-coded rows, zero differences). Excel metadata/types pass; Excel lint/tests and the later XLL steps are not fully verified. The earlier report's Wine limitation was not reached in these runs.
The prior focused SVERIF suite passed 39 tests with five finding-linked ignores (0.30 seconds); focused Clippy with warnings denied also passes. The gate must be rerun with working Excel lint tooling before a green gate can be claimed.


Post-check revision: quota assertions share one per-code loop; serial and threaded calls share
bit conversion, subsuming the removed serial-only repeat test. All quota, near-unity, error,
and oracle checks remain. Route X is explicitly
SKIPPED without fluids; actual iteration counts remain unobservable through the public API.

## Binding verification R2-5
`SVERIF_BINDINGS=1 nice -n 10 cargo test --offline --locked -j 2 --test sverif d5_runtime_binding_matrix -- --nocapture` compares core outcomes with C/wasm/Python/cgo bits and pure Go fixture tolerances. Names and argument positions come from checked specs; existing fixture/spec/header helpers are reused. Constants repeat three times because they have no inputs. Missing cgo APIs must each fail compilation. No production code or existing ignore changed.
| Id | Result | Reproducible evidence / limitation |
|---|---|---|
| D5.1 | yes | d5_runtime_binding_matrix: exact 79-name C header set and runtime symbols |
| D5.2 | yes | d5_runtime_binding_matrix: all 38 names in both precisions, including six extras |
| D5.3 | yes | C/Python matrix: success clears every detail byte; null details supported; three core kinds observed |
| D5.4 | yes | Checked specs supply argument positions; Rust supplies core field/reason; C/Python/wasm compare each invalid floating argument in both types |
| D5.5 | yes (READ) | capi/src/lib.rs contains no thread_local, static mut, Mutex or RwLock; existing thread tests remain in gate |
| D5.6 | yes | wasm/tests/sverif.mjs: exact 38 runtime function names and all named members plus call; gate check-types.mjs verifies declarations |
| D5.7 | yes | wasm/tests/sverif.mjs: exact status/code/input/reason for all matrix errors, both precisions |
| D5.8 | yes | fresh rows cover all taps/meters; wasm rejects negative, upper-bound, fractional, NaN and infinite enum numbers |
| D5.9 | yes, qualified | generated Go driver compiles all 38 generic names and checks errors.Is/errors.As for all three kinds; exact per-argument Go error text remains outside this check |
| D5.10 | yes | existing gate standard-library dependency check; go.mod has no require and no go.sum |
| D5.11 | no: F4 | the embedded driver pins six missing functions in each precision and proves each absent name fails to compile; all 32 available wrappers compile and compare core bits/errors |
| D5.12 | no: F4 | MassFlow, DifferentialPressure and OrificeCoefficient exercised; missing: ContractionBeveled, DiffuserCurved, DiffuserPipeReducer, EntranceBeveledOrifice, OrificeCoefficientFromLoss, OrificeQuarterCircleCoefficient (and F32 forms) |
| D5.13 | yes | C/Python matrix asserts exact runtime __all__, uniqueness, 76 calculations, all eight error classes and __version__ |
| D5.14 | qualified | exact 76 numeric stub def names; AST enumeration matches runtime __all__ plus the imported Detail annotation helper, explicitly pinned as an extra stub name |
| D5.15 | yes | d5_d6_binding_evidence_is_reproducible checks generated fixture coverage for all 38 functions in both types; existing gate replays compare surface results |
| D5.16 | qualified: F4 | all 174 fresh rows plus constants compare C/wasm/Python bits and pure Go fixture-derived k*eps*abs(core) tolerances; 32 cgo functions compare exact numeric results, six absent APIs are explicit F4 findings, never fabricated wrappers |
| D5.17 | yes | matrix searches a reachable NoConvergence separately in each precision; InvalidInput/NoValue/NoConvergence mapped in C, wasm, Python, pure Go and cgo |
| D5.18 | yes, qualified | every C output null with/without detail; every Python/wasm wrong length; invalid enums in all applicable C/wasm boundaries; C scalar ABI has no length argument |
| D5.19 | qualified: F4 | C/Python/wasm runtime versions equal crate version; pure Go Version checked; cgo exposes no version API, using the C version is evidence for the linked library only |
| D5.20 | qualified | core forbids unsafe; C and wasm contain boundary-only unsafe. capi/src/lib.rs unsafe(no_mangle) helper exports and unsafe fn run have no literal // SAFETY comment at each declaration; # Safety docs exist for pointer contracts. The literal statement remains unproved; production changes are outside this row |
| D6.8 | no: F2 | d5_d6_binding_evidence_is_reproducible pins the name-by-name document inventory below; missing names are documentation findings. Existing gate document example steps run unchanged |
Document inventory (base calculation names only; precision suffixes and helpers remain unproved): c-api: 38/38; wasm: 38/38; go: 38/38; python: 38/38; perl: 38/38; matlab: 38/38; excel: 38/38; excel-xll: 38/38. No base names are missing.
Focused verification after consolidation: 41 passed, five existing ignores; both precisions compare 1,154 rows in 2.46 seconds. Concurrent d5 tests pass in 4.07 seconds with isolated filename probes. `XDG_CACHE_HOME="$PWD/target/sverif-cache" TMPDIR="$PWD/target/sverif-tmp" nice -n 10 tools/gate.sh` passes through Excel and XLL build/lint, then exits 1 at the Wine UDF harness: its server directory under `/run/user/1000` is read-only. GATE GREEN was not reached; Wine runtime verification requires a writable runtime directory.

Merge validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes **53 tests with two F3 ignores**, 0.71 seconds. Both documentation audit and core numerical verification test groups are retained. `cargo fmt --all --check`, `bash -n tools/gate.sh` and `git diff --check` pass. The retained Excel shell-glob scan avoids external filename-listing truncation and keeps the named-rule/reason check.


Recheck 2: F1, F3, F4 and F5 are CLOSED with the evidence above (58 sverif tests, 0 ignored; GATE GREEN). F2 stays OPEN (grade B): Route X and the exact-definition upstream difference stay SKIPPED because the fluids package is not importable, and iteration counts are not observable through the public API. mpmath was tried again for the oracle modules; no code was found wrong.


Route X recheck (SVERIF-FIX-R3-1): `python3 -I -c "import fluids"` still fails with `ModuleNotFoundError: No module named 'fluids'`. No route X value was written; D1.6, D2.1, D2.3 to D2.15 and every D7.10 row stay SKIPPED, with the reason fluids is not importable. Rejection counts are unmeasured, not zero.

Recheck 3 (after SVERIF-FIX-R3-1 and SVERIF-FIX-R3-2): `cargo test --offline --test sverif` gives **59 passed, 0 failed, 0 ignored** (0.64 seconds). No finding test was ignored, so no ignore was removed. F1, F3, F4 and F5 stay CLOSED. F2 stays OPEN (grade B) for two reasons: (1) system Python now imports mpmath, but fluids is still not importable, so D1.6, D2.1, D2.2 upstream difference, D2.3 to D2.15 X and every D7.10 row stay SKIPPED with that reason; (2) D3.16 and D3.19 carry limit L-ITER-COUNT, and the owner's agreement is still pending. No check showed wrong code. The follow-up consistency test now requires R4 key tails.

SVERIF: B 2027-01-01 1a223c52e597581e0e78e076ed126dce76af4869
