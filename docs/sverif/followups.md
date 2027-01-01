The R4 task proposals below are retained as historical input. Their requested all-function numerical coverage and grade assignment do not authorize work on withdrawn functions or a new grade. The current finding dispositions at the end supersede their status descriptions.

KEY_TAIL: SVERIF-FIX-R4-1-ROUTE-X-WITH-FLUIDS
TITLE: Fluidfittings SVERIF route X with an importable fluids
SIZE: m
DEPENDS_ON: none
TEXT: F2, D1.6, D2.1, D2.2, D2.3 to D2.15, D7.10. No test is ignored for this finding. Recheck 3 found that the system oracle Python now imports mpmath, but `import fluids` still fails with ModuleNotFoundError, so route X stays SKIPPED. This row needs an oracle Python in which fluids is importable (an owner action on the boxes, not a code change). Then run tools/sverif/fresh_points.py, write the route X values to tests/sverif/generated/fresh_points.tsv, and replace every SKIPPED X row and rejection count in the report with measured values. Do not change code under src/.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an oracle Python where `import fluids` succeeds, when tools/sverif/fresh_points.py runs, then tests/sverif/generated/fresh_points.tsv has a route X value for each of the 38 functions.
2. Given those values, when `cargo test --offline --test sverif` runs, then d2_route_x_public_values_and_exact_conversion_difference prints an accepted and a rejected count for each function and no SKIPPED count.
3. Given the result, when docs/sverif/report.md is read, then D1.6, D2.1 to D2.15 and the D7.10 table have no SKIPPED row.
4. Given fluids is still not importable, when the report is read, then each affected row says SKIPPED with the reason and F2 stays open.

KEY_TAIL: SVERIF-FIX-R4-2-ITERATION-LIMIT-DECISION
TITLE: Fluidfittings SVERIF owner decision on the iteration count limit
SIZE: m
DEPENDS_ON: none
TEXT: F2, D3.16, D3.19. No test is ignored for this finding. The public API shows no iteration count; test d3_16_d3_19_iteration_count_has_no_public_observable proves that one and repeated venturi updates give the same bits and that the only trace of the 100-step bound is the NoConvergence reason text. Limit L-ITER-COUNT waits for the owner's agreement. Record the owner decision: either accept L-ITER-COUNT as a documented limit (then D3.16 and D3.19 are yes with the named limit), or change the DOD statements through a separate owner-approved row. Do not change code under src/.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the owner decision on L-ITER-COUNT, when docs/sverif/report.md is read, then D3.16 and D3.19 name the decision and no longer say that agreement is pending.
2. Given the head, when `cargo test --offline --test sverif` runs, then d3_16_d3_19_iteration_count_has_no_public_observable passes.
3. Given the decision accepts the limit and route X is done, when the report is read, then F2 is CLOSED and the last line grades A.


## Current finding dispositions

This repair record covers each open finding and each historical SKIPPED or no statement.
`repaired` identifies an evidenced correction; `cannot close here` preserves a limitation,
its reason and the evidence that is still supported. It does not certify the whole library.
The tests are in `tests/sverif.rs`; commands use `--offline --locked -j 2`.

| Finding | Disposition | Evidence | Correction or remaining reason |
|---|---|---|---|
| F1 | repaired | `d3_10_orifice_kappa_one_is_accepted` | The orifice accepts kappa equal to one; the nozzle has a different domain. No formula repair was needed. |
| F2-X | cannot close here | `python3 -I -c 'import fluids'` reports `ModuleNotFoundError`; `d2_route_x_public_values_and_exact_conversion_difference` accounts for absent values | D1.6, D2.1, D2.2, D2.3 to D2.15 and D7.10 retain SKIPPED X for unavailable upstream values. No rejected count is inferred from missing data. The historical request for 38 numerical functions cannot be fulfilled under docs/withdrawn.txt; even an available package would not authorize withdrawn values. |
| F2-ITER | cannot close here | `d3_16_d3_19_iteration_count_has_no_public_observable`; READ `src/flow.rs` | D3.16 and D3.19 have limit L-ITER-COUNT: the public API exposes no iteration count. NoConvergence reachability and its reason are tested. Source inspection shows a loop bounded by 100 updates; a result-only test does not measure executed updates. The historical venturi first-update requirement is superseded by its withdrawal. No owner agreement or new API is inferred. |
| F3 | repaired | `f3_d4_8_report_cites_enabled_entrance_tests`, `f3_d4_9_rounded_endpoint_keeps_formula`, `f3_d4_10_beveled_equal_diameters_are_zero` | Existing enabled tests cover the approved entrance and contraction endpoints. The report's earlier sentence saying the entrance test remains ignored is historical and incorrect for this head. |
| F4 | repaired | `f4_d1_9_all_functions_are_reexported`, `f4_surfaces_are_inventoried_as_complete`, `d5_runtime_binding_matrix` | Historical D5.11 and D5.12 no results and D5.16 missing-wrapper qualifications are superseded by the complete wrapper inventory and runtime checks of active calculations. Withdrawn functions are excluded from numerical verification. |
| F5 | repaired | `documentation_contract_and_validation_limits_are_explicit`, `f5_d6_4_unread_citations_have_missing_locators`, `open_findings_have_current_dispositions`, `verification_limits_respect_withdrawals_and_missing_tools` | The current report and DOD now distinguish historical evidence, current withdrawals and unresolved limitations. No grade is assigned by this repair. |
| D1.13 | repaired | READ `src/float.rs`: private sealing trait and only f32/f64 implementations | This is structural sealing evidence, as the report qualifies it; the historical compile-fail retry is not claimed to have passed. |
| D5 | repaired | `d5_d6_binding_evidence_is_reproducible`, `d5_runtime_binding_matrix` with `SVERIF_BINDINGS=1` | The existing executable matrix supplies binding evidence for the active functions. Its qualifications remain: it does not prove every unsafe block association or every Go error message. Earlier no rows are historical, not missing current wrappers. |
| D7.8 | cannot close here | `docs/mutants/1-diffuser-entrance.md`, `docs/mutants/2-diffuser.md` | SKIPPED: coverage measurement and SKIPPED: mutation rerun. Historical scoped mutation reports do not establish complete coverage. Coverage and long mutation checks are deferred to factory verification under this session's constraints; no new measurement is claimed. |
| D7.9 | cannot close here | Factory must run `tools/gate.sh` and observe exit 0 with final line `GATE GREEN` | The session explicitly prohibits a full gate run. Historical environment failures and green results are retained as history; focused tests do not substitute for the factory gate. |

No ignore attribute remains in `tests/sverif.rs`, so none was removed in this repair.
Numerical route O replays and the binding matrix continue to cover active functions;
they do not fill missing route X values. The historical counts, 38-function claims,
old failures, grades and proposed owner decisions below the historical report heading
are not new measurements or decisions. Reopening a withdrawn function requires the
source and owner decision specified in `docs/WITHDRAWN.md`.


Focused validation of this repair:

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 60 passed, 0 failed, 0 ignored (0.60 s).
- The same target with `--no-default-features`: 60 passed, 0 failed, 0 ignored (0.37 s).
- Both new tests failed before the documentation repair: the current dispositions and scope sections were missing.
- `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -I tools/check_withdrawn.py`, `python3 -I tools/check_fixtures.py`, and `python3 -I tools/check_specs.py` passed.
- The full gate was not run, as required by this session; D7.9 awaits the factory result.
- `SVERIF_BINDINGS=1 XDG_CACHE_HOME="$PWD/target/sverif-cache" TMPDIR="$PWD/target/sverif-tmp" nice -n 10 cargo test --offline --locked -j 2 --test sverif d5_runtime_binding_matrix -- --nocapture`: passed in 62.54 s including initial Go compilation. Both precisions passed C/Python and Go checks; WebAssembly checked 1146 f64 and 1104 f32 rows. This existing runtime matrix is separate from the two new documentation tests, which each complete in under one second.
