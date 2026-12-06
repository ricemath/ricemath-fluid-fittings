KEY_TAIL: SVERIF-FIX-1-ORIFICE-KAPPA
TITLE: Fluidfittings SVERIF fix 1: orifice_expansibility kappa lower bound
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. dod.md D3.10 says orifice_expansibility rejects kappa <= 1, as nozzle_expansibility does; the code accepts any kappa > 0. The owner decides first whether dod.md or the code doc is right. If the code changes, turn on the ignored test d3_10_orifice_kappa_one_is_rejected in tests/sverif.rs. Files it may change: src/orifice.rs, spec/orifice.yaml, tests/sverif.rs, and the fixtures only through tools/oracle. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given d=1, d_o=0.5, p1=1e5, p2=9e4 and kappa=1.0, when orifice_expansibility is called, then it returns InvalidInput with name kappa.
2. Given kappa=1.4 and the same other inputs, when orifice_expansibility is called, then the value equals the value before the change.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then d3_10_orifice_kappa_one_is_rejected has no ignore and passes.

KEY_TAIL: SVERIF-FIX-2-UNCHECKED-STATEMENTS
TITLE: Fluidfittings SVERIF fix 2: check the statements skipped in SVERIF 2
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (grade B): the statements marked SKIPPED were not checked. Write tests in tests/sverif.rs for D4.5 to D4.18 and D3.2, D3.7, D3.14, D3.16, and replace the SKIPPED lines of the report with yes or no and evidence. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then a test for each of D4.5 to D4.18 passes.
2. Given infinite inputs, when each function is called, then it returns InvalidInput where the spec says finite (D3.2).
3. Given docs/sverif/report.md, when it is read, then D4.5 to D4.18, D3.2, D3.7, D3.14 and D3.16 have yes or no and not SKIPPED.
