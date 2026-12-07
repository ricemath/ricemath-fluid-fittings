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
