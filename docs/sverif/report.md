# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

Base commit: c437e7f738e727b9ad695c25cc513323d8626753. Grade: C (finding F1).

Evidence is in `tests/sverif.rs` (17 tests pass, 1 ignored) and in `tests/sverif/generated/fresh_points.tsv`
(made by `tools/sverif/fresh_points.py`, mpmath 1.3.0, upstream none: route X was not run).
`grep -rnE 'todo!|unimplemented!|panic!|#\[allow' src/` prints nothing.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 to D1.13 | SKIPPED | API list, signature and re-export checks were not run in this session (see F2) |
| D1.14 | yes | the grep above prints nothing for src/ |
| D1.15 to D1.17 | SKIPPED | not run in this session (see F2) |
| D2.1, D2.2 | SKIPPED | not run (see F2) |
| D2.3 to D2.15 | yes | `fresh_points_f64`, `fresh_points_f32` compare each function of the tsv with the route tolerances of tests/common/mod.rs; route X is SKIPPED (no upstream source) |
| D2.5 | yes | `d2_5_d4_3_exact_special_values` |
| D2.16 | yes | `fresh_points_f32` |
| D2.17 | SKIPPED | not run (see F2) |
| D3.1 | yes | `d3_1_nan_rejected_f64`, `d3_1_nan_rejected_f32` |
| D3.2 | yes | `d3_2_infinite_inputs_rejected_f64`, `_f32`: `+inf` and `-inf` in every float argument of every function give InvalidInput |
| D3.3, D3.4, D3.10 | no | `d3_3_d3_4_d3_10_ordering_limits` passes for D3.3, D3.4 and the nozzle part of D3.10; the orifice part fails: F1 |
| D3.5, D3.6 | yes | `d3_5_d3_6_angle_and_non_negative_ends` |
| D3.7 | yes | `d3_7_contraction_rounded_ratio_range_and_continuity`: `rc/d2` in `[0, 1]` accepted, above 1 and below 0 rejected, continuous at 1 (checked at `1 - 2^-30`, f64 only; no oracle value) |
| D3.8 | yes | `d3_8_diffuser_branch_at_20_degrees` |
| D3.9 | yes | `d3_9_flow_arguments` |
| D3.11, D3.12 | yes | `d3_11_d3_12_extreme_inputs_f64`, `_f32` |
| D3.13 | yes | `d3_13_f32_overflow_is_no_value` |
| D3.14 | yes | `d3_14_f32_and_f64_agree_near_beta_one`: 12 points near `beta = 1` over 6 functions; the f32 result is within the f32 tolerance of the f64 result for the same f32-exact input (compared with the crate's own f64, not an oracle) |
| D3.15 | yes | `d3_15_negative_zero_is_zero` |
| D3.16, D3.17, D3.19 | SKIPPED | not run (see F2) |
| D3.18 | yes | `d3_18_display_names_argument_or_reason` |
| D4.1, D4.2, D4.4 | yes | `d4_round_trips` |
| D4.3 | yes | `d2_5_d4_3_exact_special_values` |
| D4.5 to D4.18 | SKIPPED | property tests not written in this session (see F2) |
| D4.19 | yes | `d4_19_pure_functions_repeat_bits` |
| D5.1 to D5.20 | SKIPPED | binding checks not run in this session (see F2) |
| D6.1 to D6.10 | SKIPPED | doc checks not run in this session (see F2) |
| D7.1 to D7.4, D7.6 to D7.10 | SKIPPED | not run in this session (see F2) |
| D7.5 | SKIPPED | the one ignored test has a reason string; the rest of the grep was not run |

## Findings

### F1 (grade C): orifice_expansibility accepts kappa = 1

Statement D3.10. Input `orifice_expansibility(1.0, 0.5, 1e5, 9e4, 1.0)`. Expected `Err(InvalidInput kappa)`
(dod.md D3.10; `nozzle_expansibility` does reject it). Actual `Ok(0.96293671875)`. The doc of
`src/orifice.rs` says `kappa > 0`, so the code and its doc agree and dod.md differs: the owner must decide which is right.
Test: `d3_10_orifice_kappa_one_is_rejected` (ignored).

`cargo test --offline --test sverif -- --ignored` output:

```
thread 'd3_10_orifice_kappa_one_is_rejected' panicked at tests/sverif.rs:325:18:
expected InvalidInput kappa, got Ok(0.96293671875)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out
```

### F2 (grade B): statements not checked

All statements marked SKIPPED above. Reason: the 40-minute session ended before the checks were written
(an earlier attempt spent the time on fresh points and the first tests). Route X (upstream) was not run: no upstream source.
`cargo public-api` and the coverage run were not tried.

## Tools missing

Upstream fluids source (route X): not available, no network used. `cargo public-api`: not tried.

SVERIF: C 2026-12-06 c437e7f738e727b9ad695c25cc513323d8626753
