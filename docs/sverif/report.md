# SVERIF: release 0.1 against docs/sverif/dod.md

The Binding verification R2-5 section below supersedes the earlier binding and gate evidence. Earlier recheck results and findings are retained as history.

Base commit: 4092578824ce472742cbbda98140413eb0df9c8a. Grade: C (open F3).
Rechecked 2026-12-06 after both fix rows. Production code and the DOD are unchanged.

`nice -n 10 cargo test --offline --locked -j 2 --test sverif`: **39 passed, 5 ignored**, 0.41 seconds.
`-- --ignored`: **0 passed, 5 failed**, 0.00 seconds; each ignore names an open finding below.
The original 37 enabled tests passed before this recheck. F1's test was already enabled.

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
| D3.3, D3.4, D3.10 | yes, qualified | d3_3_d3_4_d3_10_ordering_limits; F1 closed. DOD diffuser strict-equality claim conflicts with accepted equality in that test: F5 |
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
| D6.1 | yes, qualified | rustdoc-section checker and warning-free cargo doc pass; every citation/unit/range not independently compared, F2 |
| D6.2 | no | CMD several entire modules (including valve/basis/orifice) contain no f32 documentation; F5 |
| D6.3 | yes | cargo test gate: 40 doctests pass, including examples for all 38 functions |
| D6.4 | no | f5_d6_4_unread_citations_have_missing_locators fails: route-X locator is prose despite read:none, F5 |
| D6.5 | yes | all 14 specs have every named field; check_specs passes |
| D6.6 | yes | READ PLAN: C/wasm/Python are listed as completed release rows; tees/book tables are deferred |
| D6.7 | yes | CMD all 64 accuracy table cells equal validation-report.json to displayed precision; gate regenerated JSON matches |
| D6.8 | SKIPPED (all names) | gate runs document examples; name-by-name completeness of every binding document remains unproved, F2 |
| D6.9 | yes | release checklist states nothing published and publish=false; Cargo.toml agrees |
| D6.10 | no (literal scan) | CMD tracked-file scan for absolute home paths finds dod.md's own example scan pattern; no machine-specific path added by this row, F5 |
| D7.1 | yes | three fixture files only; check_fixtures: 5 files match MANIFEST; generated headers retained |
| D7.2 | yes | READ oracle linkage-token hits are package-name docstrings only; imports do not call the crate |
| D7.3 | no (literal directory claim) | CMD fixtures contain 32 functions per type; six extras are in tests/data and their replays pass, F5 |
| D7.4 | no (universal tolerance claim) | READ tests/bend.rs miter_at_90 permits 1e-7 relative; properties also use separate tolerances. Fixture replay itself uses its row bounds, F5 |
| D7.5 | yes | five ignore attributes all have reason strings naming open findings |
| D7.6 | yes, qualified | each core module test contains replay and input checks; complete spec-to-error-name matrix not independently inventoried, F2 |
| D7.7 | yes | gate replay_guard: broken results are rejected |
| D7.8 | yes (existing reports) | READ docs/mutants reports enumerate survivors/equivalents and timeout limitations; this recheck did not rerun mutations |
| D7.9 | no (tool invocation blocked) | both gate runs exit 123 at Excel lint; GATE GREEN was not reached; see gate evidence |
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

### F5 (grade B): OPEN — verification statements and documentation disagree

D6.2 lacks the per-function precision rule; D6.4 has non-missing locators for unread route-X sources (the ignored f5 test reproduces this). D7.3 incorrectly assigns all 38 functions to tests/fixtures; extras use tests/data. D7.4's universal tolerance claim includes coarse property tests. D6.10's literal scan matches its own generic example. D3.3/D3.4 claim strict diffuser equality while the enabled test accepts equality. These need precise statement/doc corrections or an owner-approved contract change.

## Gate evidence

Both required run-local TMPDIR/XDG_CACHE_HOME gate runs exit **123** at `Excel: eslint (typescript-eslint strict) and prettier --check`: awk reports that it cannot open a quoted Excel filename (No such file or directory). Neither run prints GATE GREEN. No lint/gate check was bypassed and no protected tool file was changed.
Before that failure both runs pass Rust/default and no_std tests, Clippy, documentation, embedded builds, C checks, Go checks, wasm types/replay (6176 equal-bit rows), Python (6237 tests), Perl (746 tests), and MATLAB replay (6176 rows, 942 status-coded rows, zero differences). Excel metadata/types pass; Excel lint/tests and the later XLL steps are not fully verified. The earlier report's Wine limitation was not reached in these runs.
The final focused SVERIF suite passes 39 tests with five finding-linked ignores (0.30 seconds); focused Clippy with warnings denied also passes. The gate must be rerun with working Excel lint tooling before a green gate can be claimed.

## Binding verification R2-5

`d5_runtime_binding_matrix` is enabled by `SVERIF_BINDINGS=1` after the gate builds the release C and wasm artifacts. The Rust test sends an independent 38-name/argument inventory and core outcomes to Node and Python, then compiles a Go driver. It runs 1160 rows per precision, including every floating argument replaced independently by NaN, both infinities, zero, -1, 2, 90, 180 and 181, plus reachable NoValue and NoConvergence cases. Constant functions have no distinct inputs: three repeated evaluations substitute for three fresh points. The 174 independent oracle rows remain unchanged; mpmath is unavailable in this session. No existing ignored test was enabled.

| Id | Result | Reproducible evidence / limitation |
|---|---|---|
| D5.1 | yes | d5_runtime_binding_matrix: exact 79-name C header set and runtime symbols |
| D5.2 | yes | d5_runtime_binding_matrix: all 38 names in both precisions, including six extras |
| D5.3 | yes | C/Python matrix: success clears every detail byte; null details supported; three core kinds observed |
| D5.4 | yes | Rust supplies independent argument positions and core field/reason; C/Python/wasm compare each invalid floating argument in both types |
| D5.5 | yes (READ) | capi/src/lib.rs contains no thread_local, static mut, Mutex or RwLock; existing thread tests remain in gate |
| D5.6 | yes | wasm/tests/sverif.mjs: exact 38 runtime function names and all named members plus call; gate check-types.mjs verifies declarations |
| D5.7 | yes | wasm/tests/sverif.mjs: exact status/code/input/reason for all matrix errors, both precisions |
| D5.8 | yes | fresh rows cover all taps/meters; wasm rejects negative, upper-bound, fractional, NaN and infinite enum numbers |
| D5.9 | yes, qualified | generated Go driver compiles all 38 generic names and checks errors.Is/errors.As for all three kinds; exact per-argument Go error text remains outside this check |
| D5.10 | yes | existing gate standard-library dependency check; go.mod has no require and no go.sum |
| D5.11 | no: F4 | check_cgo_findings pins six missing functions in each precision; missing_cgo_compile proves each absent name fails to compile; all 32 available wrappers compile and compare core bits/errors |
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

Document inventory counts calculation base names (snake_case, Go PascalCase or wasm camelCase); a base-name match does not prove f32 suffix or helper/class documentation. The table lists every missing base name, so it cannot claim full documentation when names are absent.

| Document | Base names present / 38 | Missing base names |
|---|---|---|
| docs/c-api.md | 38 |  |
| docs/wasm.md | 38 |  |
| docs/go.md | 38 |  |
| docs/python.md | 38 |  |
| docs/perl.md | 38 |  |
| docs/matlab.md | 38 |  |
| docs/excel.md | 38 |  |
| docs/excel-xll.md | 38 |  |

Binding focused run: both precisions passed, 1160 rows each, 1.65 seconds in the full gate, including expected cgo compile failures. Final gate result is recorded below.

Final R2-5 gate command: `XDG_CACHE_HOME="$PWD/target/sverif-cache" TMPDIR="$PWD/target/sverif-tmp" nice -n 10 tools/gate.sh`. The Excel filename-dispatch failure is fixed by emitting Bash glob results as NUL-delimited paths to the unchanged xargs/awk checker; `d5_gate_excel_lint_reads_each_filename_and_rejects_bad_suppressions` reproduces the old failure and verifies valid comments, malformed comments and filenames with spaces. All 39 existing Excel tests pass.

The final gate exits **1** only at **XLL: UDF harness under wine**: `wineserver: mkdir /run/user/1000/wine/server-fc02-141206a4: Read-only file system`. Checkout-local runtime/temp overrides and the installed direct Wine entry point give the same error. No protected runtime directory was changed. All earlier stages pass, including workspace/no_std tests, Clippy, unchanged lint baselines, 6176 wasm rows, both new 1160-row matrices, 6237 Python tests, 746 Perl tests, 6176 MATLAB rows, Excel checks/build and XLL cross build/static analysis. **GATE GREEN was not reached.** The pending machine-dependent check is the existing Wine XLL harness, not unwritten verification code.

SVERIF: C 2026-12-06 4092578824ce472742cbbda98140413eb0df9c8a
