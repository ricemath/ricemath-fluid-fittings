KEY_TAIL: SVERIF-FIX-R2-1-ENTRANCE-CONTRACT
TITLE: Fluidfittings SVERIF reconcile the entrance contract
SIZE: m
DEPENDS_ON: none
TEXT: F3, D4.8. Obtain the owner's contract decision for the distance-entrance direction and the rounded-entrance zero-radius value before changing formulas. Enable f3_d4_8_distance_rises after aligning its assertion with that decision; preserve an independent numerical check. Tests: tests/sverif.rs.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs, src/entrance.rs, spec/entrance.yaml.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the owner's entrance decision, when tests/sverif.rs tests the distance direction at 0.01 and 0.05, then the enabled criterion test agrees with the approved contract.
2. Given zero radius, when tests/sverif.rs tests entrance_rounded, then it compares the approved exact or rounded value with an independent oracle and records the rounding rule.
3. Given those results, when tests/sverif.rs checks docs/sverif/report.md, then D4.8 and F3's entrance portion cite the enabled tests without an unresolved contradiction.

KEY_TAIL: SVERIF-FIX-R2-2-CONTRACTION-CONTRACT
TITLE: Fluidfittings SVERIF reconcile contraction endpoints
SIZE: m
DEPENDS_ON: none
TEXT: F3, D4.9 and D4.10. Obtain the owner's decisions on the rounded endpoint and beveled equality before changing formulas. Enable f3_d4_9_rounded_endpoint_is_zero and f3_d4_10_beveled_equal_diameters_are_zero, aligning their assertions and names with the approved contracts. Tests: tests/sverif.rs.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs, src/contraction.rs, spec/contraction.yaml, spec/contraction_beveled.yaml.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given rc/d2=1 and beta=0.5, when tests/sverif.rs calls contraction_rounded, then an enabled test proves the owner-approved endpoint with independent numerical evidence.
2. Given equal diameters, when tests/sverif.rs calls contraction_beveled, then an enabled test proves the approved result or named error.
3. Given both decisions, when tests/sverif.rs checks the report and DOD, then D4.9/D4.10 agree with the enabled tests and F3's contraction portion is closed with evidence.

KEY_TAIL: SVERIF-FIX-R2-3-PUBLIC-SURFACES
TITLE: Fluidfittings SVERIF complete root and cgo surfaces
SIZE: m
DEPENDS_ON: none
TEXT: F4, D1.9 and D5.11/D5.12. Add the six missing root re-exports and twelve cgo precision wrappers using the established C boundary. Enable f4_d1_9_all_functions_are_reexported. Add cgo tests for both precisions, errors and all six extras; preserve formulas.
Files it may change: src/lib.rs, tests/sverif.rs, go/cgo/fluidfittingscgo.go, go/cgo/fluidfittingscgo_test.go, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 38 core functions, when f4_d1_9_all_functions_are_reexported runs in tests/sverif.rs, then the six extra names are exported and the test has no ignore.
2. Given each extra cgo wrapper, when go/cgo/fluidfittingscgo_test.go calls its f64 and F32 forms, then results match C/core values and invalid arguments map to the established error kinds.
3. Given the completed surfaces, when tests/sverif.rs inventories them, then D1.9/D5.11/D5.12 are yes and F4 is closed with test evidence.

KEY_TAIL: SVERIF-FIX-R2-4-CORE-VERIFICATION
TITLE: Fluidfittings SVERIF finish independent core checks
SIZE: m
DEPENDS_ON: none
TEXT: F2 core gaps: D2.1/D2.2 upstream distinction, D2.3-D2.17 quotas and f64 near-unity points, D3 argument-name ordering/rounded endpoint/iteration evidence, D4.15/D4.18/D4.19 coverage. Existing point generator has f32-only exact inputs and loses the smallest near-unity gaps. Enable no ignored finding test in this tests-only row. Use only public fluids calls when available, never its source or docstrings; otherwise retain explicit SKIPPED reasons. Split any writing beyond 40 minutes into a dependent continuation.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given independent oracle generation, when tests/sverif.rs replays the required point quotas and f64 gaps 2^-30 and 2^-45, then every value meets its type-specific bound without calling crate code in the generator.
2. Given bad arguments and supported meters, when tests/sverif.rs checks first-error names, rounded endpoint continuity, venturi first-step identity, exact tap differences, monotonicity and repeated/threaded calls, then the report states precisely which D3/D4 claims are proved and which iteration-count claims cannot be observed publicly.
3. Given an available fluids package, when tests/sverif.rs compares the generated public-call route X values and the exact-definition conversion difference, then the report lists per-function rejection counts at 1e-9 relative; an unavailable package leaves explicit SKIPPED entries.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-VERIFICATION
TITLE: Fluidfittings SVERIF verify binding matrices
SIZE: m
DEPENDS_ON: none
TEXT: F2 binding gaps: D5.3/D5.4/D5.6-D5.9/D5.13-D5.20 and binding-document inventory D6.8. No existing ignored test is enabled by this row. Write observable checks for the complete public inventories, every boundary error, versions, fixture coverage and three fresh points per function across surfaces. Record missing APIs as findings, never bypass them; production formulas remain unchanged. Split writing beyond 40 minutes into a dependent continuation.
Files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md, capi/tests/sverif.rs, wasm/tests/sverif.mjs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all public surfaces, when tests/sverif.rs and wasm/tests/sverif.mjs enumerate declarations, versions, null/enum/length errors and all reachable core error kinds, then exact expected names, codes, fields and output preservation are asserted for both precisions.
2. Given three fresh independent points per function, when tests/sverif.rs and wasm/tests/sverif.mjs compare results, then C/wasm/cgo/Python agree with core bits and pure Go meets the stated tolerance, with explicit failures for absent wrappers.
3. Given the complete matrix, when tests/sverif.rs checks docs/sverif/report.md, then each D5 statement and D6.8 has reproducible evidence or a specific unavailable-tool/source reason.

KEY_TAIL: SVERIF-FIX-R2-6-VERIFICATION-DOCS
TITLE: Fluidfittings SVERIF reconcile verification documentation
SIZE: m
DEPENDS_ON: none
TEXT: F5 and F2 documentation gaps. Resolve D3 diffuser equality, D6.1/D6.2 precision documentation, D6.4 unread locators, D6.10 self-matching scan, D7.3 fixture locations and D7.4 property bounds without weakening numerical replay. Enable f5_d6_4_unread_citations_have_missing_locators. Inventory spec/test coverage for D7.6 and document mutation/coverage limitations. No formula changes. Rerun the full gate with working Excel lint tooling and report later Excel/XLL outcomes; retain a blocked status until GATE GREEN is observed.
Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs, spec/*.yaml, src/*.rs, docs/*.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given unread citations, when f5_d6_4_unread_citations_have_missing_locators runs in tests/sverif.rs, then each locator is missing and the test is enabled without claiming unread source text was read.
2. Given the 38 functions and existing property tests, when tests/sverif.rs audits documentation and test inventories, then precision rules, units, ranges, fixture locations and property/replay tolerance distinctions match actual checked behavior.
3. Given the approved diffuser contract and generic path-scan example, when tests/sverif.rs checks the DOD and report, then equality and path claims are precise and F5 closes with evidence; unavailable coverage tooling stays explicitly SKIPPED.
