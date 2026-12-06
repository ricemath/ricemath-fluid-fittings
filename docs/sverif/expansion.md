# SVERIF 3: expansion plan after release 0.1

Scope plan only. No code is written by this row. Crate: `ricemath-fluid-fittings` (shelf row FLUID-2).
Inputs read: PLAN.md (scope cuts), spec/, `pub use` lines of src/lib.rs, PROVENANCE.md.
No upstream source was read and no download was tried. `SKIPPED: upstream docstrings of modules next to
fluids fittings.py and flow_meter.py (no network use in this row; the names below come from PLAN.md and
the catalog row)`. Licence of fluids 1.3.1: MIT (PROVENANCE.md). No reference value is typed here.

Size unit: one row of size m. "Rust" = function, spec, oracle, fixtures (1 to 2 rows). Each done-bar binding
(C, wasm, Go, ctypes, pyo3) adds work; all six bindings add about 2 rows per function group.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `pressure_drop_from_flow(k, rho, q, d)` | Users hold a flow, not a velocity (frequent use) | Definition of K; none | O, P | 1 Rust + bindings | none |
| 2 | Convenience | `head_loss(k, v, g)` | Hydraulics texts give loss as head (textbook topic) | Definition of K; none | O, P | 1 Rust + bindings | none |
| 3 | Convenience | `equivalent_length(k, d, fd)` | The L/D form is common in piping practice (textbook topic) | Darcy-Weisbach definition; none | O, P | 1 Rust + bindings | none |
| 4 | Convenience | `k_add_basis(k1, d1, k2, d2, d_ref)` | Series fittings of different bores need one K (frequent use) | Definition of K; none | O, P | 1 Rust + bindings | none |
| 5 | Convenience | `valve_flow_kv(kv, dp, rho)` | The flow of a valve from its Kv is the first valve question (frequent use) | Definition of Kv; none | O, P | 1 Rust + bindings | none |
| 6 | Convenience | `valve_dp_kv(kv, q, rho)` inverse of 5 | Sizing checks need dp from a flow (frequent use) | Definition of Kv; none | O, P | 1 Rust + bindings | none |
| 7 | Convenience | `k_from_loss_head(h, v, g)` inverse of 2 | Test data comes as head loss (frequent use) | Definition of K; none | O, P | 1 Rust + bindings | none |
| 8 | Convenience | batch forms `*_into(&[T], &mut [T])` of the valve and basis functions | Tables of many values without a loop in each language (frequent use) | Own code; none | P | 2 Rust; bindings need slice ABI design | owner decision on slice ABI for C and wasm |
| 9 | Sibling | Tees, converging and diverging (`tee_run`, `tee_branch`) | Most common fitting missing from 0.1; PLAN.md cut 1: no book to check each branch case. Does not hold if fluids 1.3.1 gives the references (X route) | `fluids` fittings.py, MIT, and Rennels and Hudson (paper/book method) | X | 3 to 4 | research: which tee method has a free source; owner check |
| 10 | Sibling | Crane TP-410 valve and fitting K tables, `ft` table | PLAN.md cut 2: book data (R4-8). Still holds | Book data with own terms | X | 3+ | owner check of data terms; no table is copied |
| 11 | Sibling | Darby 3-K and Hooper 2-K forms `k_three_k(re, d, k1, ki, kd)` | PLAN.md cut 2: constant tables. The equations are free; only the per-fitting constants are book data. Partly holds | Papers of Darby and Hooper; fluids MIT for the equation | X | 1 to 2 (equation only) | owner check of the constants; equation row can start now |
| 12 | Sibling | Venturi tube (ISO 5167-4) coefficient | PLAN.md cut 2: constants. Still holds | ISO 5167-4 text | O | 2 | research; owner check of ISO text terms |
| 13 | Adjacent | Darcy friction factor (Colebrook, Haaland, Swamee-Jain) | Every fitting use needs `fd`; owner crate: pipe-flow crate (not this one) | Papers; `fluids` friction.py, MIT | O, X | 2 | other crate must exist first |
| 14 | Adjacent | Control valve sizing, IEC 60534 (liquid, gas) | Next step after Cv and Kv; owner crate: valves crate (not this one) | IEC standard text; `fluids` control_valve.py, MIT | X | 4 | research; standard text terms; another crate |
| 15 | Adjacent | Compressible pipe flow (isothermal, Fanno) | Gas lines need it after K; owner crate: compressible-flow crate | Textbook topic; `fluids` compressible.py, MIT | O, X | 3 | other crate |
| 16 | Adjacent | Pitot tube and V-cone / wedge meters | Other differential meters beside ISO 5167; owner crate: this one for pitot, a meters crate later | Textbook topic; `fluids` flow_meter.py, MIT | O, X | 2 to 3 | research: which method has a free source |

## Draft specs

Five drafts are in docs/sverif/proposed/ (candidates 1 to 5). They are not in spec/ and tools/check_specs.py
does not read them. Each ends with route P properties; fixtures need new oracle scripts when accepted.

## Ranked list (best use-to-size first)

1. `pressure_drop_from_flow` (proposed/pressure_drop_from_flow.yaml): decide the unit of `q` (m^3/s) and whether the sign of `q` is kept.
2. `valve_flow_kv` (proposed/valve_flow_kv.yaml): decide the unit of the result (m^3/h as Kv) and the unit of `dp` (Pa).
3. `head_loss` (proposed/head_loss.yaml): decide whether `g` is an argument or the fixed 9.80665.
4. `equivalent_length` (proposed/equivalent_length.yaml): decide whether `fd` is Darcy only (yes, as in 0.1).
5. `k_add_basis` (proposed/k_add_basis.yaml): decide whether to take an array of parts later (needs candidate 8).
6. Candidate 6 (`valve_dp_kv`): same unit decisions as 2; write after 2.
7. Candidate 7 (`k_from_loss_head`): write after 3.
8. Candidate 11 (equation of 3-K and 2-K): decide whether the equation row ships without constants.
9. Candidate 13 (friction factor): decide which crate owns it.
10. Candidate 9 (tees): decide the method and check whether a free source exists.
11. Candidate 8 (batch forms): decide the slice ABI for C and wasm.
12. Candidate 16 (pitot and others): decide which method.
13. Candidate 15 (compressible flow): decide the owner crate.
14. Candidate 14 (IEC 60534): decide the owner crate and the standard text terms.
15. Candidate 12 (venturi tube): owner check of ISO 5167-4 terms.
16. Candidate 10 (Crane tables): owner check of data terms; likely stays cut.
