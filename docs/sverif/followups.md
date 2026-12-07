KEY_TAIL: SVERIF-FIX-R3-1-CORE-UPSTREAM-ROUTE-X
TITLE: Fluidfittings SVERIF run route X against fluids
SIZE: m
DEPENDS_ON: none
TEXT: F2, D1.6, D2.1 to D2.15, D7.10. No test is ignored for this finding; it turns on the SKIPPED rows. When the fluids package can be imported by the oracle Python, add route X values for every function to the output of tools/sverif/fresh_points.py, check them in tests/sverif.rs, and replace the SKIPPED rejection counts. If fluids is still missing the rows stay SKIPPED. Do not change code under src/.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fluids is importable, when tools/sverif/fresh_points.py runs, then it writes route X values for all 38 functions.
2. Given those values, when tests/sverif.rs runs, then each function has an accepted and a rejected count and the D7.10 table has no SKIPPED row.
3. Given fluids is not importable, when the report is read, then each affected row says SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R3-2-ITERATION-COUNT
TITLE: Fluidfittings SVERIF prove iteration claims
SIZE: m
DEPENDS_ON: none
TEXT: F2, D3.16 and D3.19. No test is ignored for this finding. The public API shows no iteration count, so the 100-step claim and the single-update claim are not proved. Either find a public observable that tells one update from repeated updates, or record the claim as a documented limit with the owner's agreement. Do not change code under src/.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a venturi point where one and two updates differ in public output, when tests/sverif.rs runs it, then the result matches exactly one update.
2. Given the NoConvergence search, when tests/sverif.rs runs it, then it records the observable bound on steps or states that none exists.
3. Given the result, when the report is read, then D3.16 and D3.19 are yes or carry a named limit.

RESULT (SVERIF-FIX-R3-2-ITERATION-COUNT): no public observable tells one update from repeated ones. Recorded as limit L-ITER-COUNT in report.md D3.16 and D3.19; test d3_16_d3_19_iteration_count_has_no_public_observable. Owner agreement pending.
