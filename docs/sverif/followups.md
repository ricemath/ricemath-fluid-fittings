# Open follow-ups after the independent recheck

2027-01-01; base `1a223c52e597581e0e78e076ed126dce76af4869`.
Grade B: only F2 remains open. F1, F3, F4 and F5 pass their enabled
regressions. The rows below describe remaining evidence, not implementation
repairs or authorization to reopen withdrawn functions.

KEY_TAIL: SVERIF-FIX-R4-1-ROUTE-X-WITH-FLUIDS
TITLE: Recheck active route X when the approved upstream package is available
SIZE: m
DEPENDS_ON: none
TEXT: F2-X remains open. Isolated Python imports mpmath 1.3.0 but importing fluids fails with ModuleNotFoundError. All 316 active fresh rows have absent upstream values. This verification recheck is complete with the missing-package limit recorded; no external source was requested or fetched. Do not regenerate or test numerical values for anything in docs/withdrawn.txt. Reopening any withdrawn function requires an acceptable source and the owner's explicit decision; paid standards remain forbidden.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: verification only; generated data changes only through its generator.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an approved importable fluids package, when the active-scope generator and tests/sverif.rs::d2_route_x_public_values_and_exact_conversion_difference run, then each active function has accepted/rejected accounting backed by upstream values; withdrawn functions have no numerical rows.
2. Given fluids remains unavailable, when tests/sverif.rs::d2_route_x_public_values_and_exact_conversion_difference runs, then its missing values remain explicitly SKIPPED in the report and F2-X remains open.

KEY_TAIL: SVERIF-FIX-R4-2-ITERATION-LIMIT-DECISION
TITLE: Record an explicit disposition of the iteration observation limit
SIZE: m
DEPENDS_ON: none
TEXT: F2-ITER remains open at grade B. The public flow API exposes no iteration count. Source inspection bounds the loop to 100; the enabled test observes reachable NoConvergence and the error reason only. No owner acceptance is assumed. D3.19 nozzle-meter paths are withdrawn and must not be numerically tested. L-SOURCE also remains grade B: nozzle coefficients depend on a paid standard, quarter-circle has a paid-document dependency and differing constant, and Kv lacks a free primary source. Forbidden sources cannot close these limits.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: verification only; no public API change or withdrawn numerical test.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an explicit owner disposition, when tests/sverif.rs::verification_limits_respect_withdrawals_and_missing_tools runs, then the report records that disposition and its source without inventing an executed iteration count.
2. Given active orifice flows, when tests/sverif.rs::d3_16_d3_19_iteration_count_has_no_public_observable runs, then NoConvergence is reachable and its reason names 100 steps; withdrawn nozzle values remain untested.
3. Given an open source-policy or other F2 limit, when tests/sverif.rs::independent_recheck_grade_matches_open_findings runs, then the report retains grade B until all open findings have evidenced dispositions.

KEY_TAIL: SVERIF-FIX-R4-3-FACTORY-VERIFICATION
TITLE: Record factory gate and scoped measurement evidence
SIZE: m
DEPENDS_ON: none
TEXT: D7.8 coverage measurement and mutation rerun remain SKIPPED. Existing reports are historical scoped evidence, not full current coverage. D7.9 requires the factory full gate; this session expressly forbids it. Preserve the cgo version API and exhaustive SAFETY-association qualifications until independently proved or explicitly accepted.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: verification only; do not weaken checks or infer a full-gate pass from focused checks.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a factory gate result for this head, when the report is updated and tests/sverif.rs::independent_recheck_grade_matches_open_findings runs, then D7.9 names the observed exit status and final line; it claims GATE GREEN only for exit 0 ending with that line.
2. Given available factory measurements, when tests/sverif.rs::verification_limits_respect_withdrawals_and_missing_tools runs, then D7.8 records measured scope or retains explicit missing coverage and mutation evidence, without testing withdrawn numerical functions.

## Current finding dispositions

This independent recheck covers each open finding and each historical SKIPPED or no statement.
`repaired` identifies an evidenced correction; `cannot close here` preserves a limitation,
its reason and the evidence that is still supported. It does not certify the whole library.
The tests are in `tests/sverif.rs`; commands use `--offline --locked -j 2`.

| Finding | Disposition | Evidence | Correction or remaining reason |
|---|---|---|---|
| F1 | repaired | `d3_10_orifice_kappa_one_is_accepted` | The orifice accepts kappa equal to one; the nozzle has a different domain. No formula repair was needed. |
| F2-X | cannot close here | `python3 -I -c 'import fluids'` reports `ModuleNotFoundError`; `d2_route_x_public_values_and_exact_conversion_difference` accounts for absent values | D1.6, D2.1, D2.2, D2.3 to D2.15 and D7.10 retain SKIPPED X for unavailable upstream values. No rejected count is inferred from missing data. The historical request for 38 numerical functions cannot be fulfilled under docs/withdrawn.txt; even an available package would not authorize withdrawn values. |
| F2-ITER | cannot close here | `d3_16_d3_19_iteration_count_has_no_public_observable`; READ `src/flow.rs` | D3.16 retains L-ITER-COUNT and D3.19 is withdrawn: the public API exposes no iteration count. NoConvergence reachability and its reason are tested. Source inspection shows a loop bounded by 100 updates; a result-only test does not measure executed updates. The historical venturi first-update requirement is superseded by its withdrawal. No owner agreement or new API is inferred. |
| F3 | repaired | `f3_d4_8_report_cites_enabled_entrance_tests`, `f3_d4_9_rounded_endpoint_keeps_formula`, `f3_d4_10_beveled_equal_diameters_are_zero` | Existing enabled tests cover the approved entrance and contraction endpoints. The report's earlier sentence saying the entrance test remains ignored is historical and incorrect for this head. |
| F4 | repaired | `f4_d1_9_all_functions_are_reexported`, `f4_surfaces_are_inventoried_as_complete`, `d5_runtime_binding_matrix` | Historical D5.11 and D5.12 no results and D5.16 missing-wrapper qualifications are superseded by the complete wrapper inventory and runtime checks of active calculations. Withdrawn functions are excluded from numerical verification. |
| F5 | repaired | `documentation_contract_and_validation_limits_are_explicit`, `f5_d6_4_unread_citations_have_missing_locators`, `open_findings_have_current_dispositions`, `verification_limits_respect_withdrawals_and_missing_tools` | The current report and DOD now distinguish historical evidence, current withdrawals and unresolved limitations. No grade is assigned by this repair. |
| D1.13 | repaired | READ `src/float.rs`: private sealing trait and only f32/f64 implementations | This is structural sealing evidence, as the report qualifies it; the historical compile-fail retry is not claimed to have passed. |
| D5 | repaired | `d5_d6_binding_evidence_is_reproducible`, `d5_runtime_binding_matrix` with `SVERIF_BINDINGS=1` | The existing executable matrix supplies binding evidence for the active functions. Its qualifications remain: it does not prove every unsafe block association or every Go error message. Earlier no rows are historical, not missing current wrappers. |
| D7.8 | cannot close here | `docs/mutants/1-diffuser-entrance.md`, `docs/mutants/2-diffuser.md` | SKIPPED: coverage measurement and SKIPPED: mutation rerun. Historical scoped mutation reports do not establish complete coverage. Coverage and long mutation checks are deferred to factory verification under this session's constraints; no new measurement is claimed. |
| D7.9 | cannot close here | Factory must run `tools/gate.sh` and observe exit 0 with final line `GATE GREEN` | The session explicitly prohibits a full gate run. Historical environment failures and green results are retained as history; focused tests do not substitute for the factory gate. |

No ignore attribute remains in `tests/sverif.rs`; the original suite reran with 60 passed, 0 ignored.
Numerical route O replays and the binding matrix continue to cover active functions;
they do not fill missing route X values. Historical counts, 38-function numerical claims, failures, grades and proposed owner decisions are not new measurements or decisions. Reopening a withdrawn function requires the
source and owner decision specified in `docs/WITHDRAWN.md`.

## Independent recheck evidence

`nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes 61 tests
with 0 failed and 0 ignored (0.29 s); no_std also passes 61 (0.22 s).
`SVERIF_BINDINGS=1 XDG_CACHE_HOME="$PWD/target/sverif-cache" TMPDIR="$PWD/target/sverif-tmp" nice -n 10 cargo test --offline --locked -j 2 --test sverif d5_runtime_binding_matrix -- --nocapture`
passes in 28.10 s, checking 1,146 f64 and 1,104 f32 matrix rows against freshly
built C and wasm artifacts. C/Python, wasm, pure Go and cgo inventories, active
values and error mappings pass. Withdrawn stubs contribute errors only.
Focused Clippy with warnings denied, formatting, joined-part consistency,
withdrawal, fixture-integrity and spec checks pass. No ignore was removed.
The report's final grade is checked by
`tests/sverif.rs::independent_recheck_grade_matches_open_findings`.
The full gate, coverage and long mutation runs remain with the factory.
