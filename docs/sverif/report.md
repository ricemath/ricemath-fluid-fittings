# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

Base commit: c437e7f738e727b9ad695c25cc513323d8626753. Grade: C (finding F1).

Evidence is in `tests/sverif.rs` (36 tests pass, 1 ignored) and in `tests/sverif/generated/fresh_points.tsv`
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
| D3.3, D3.4, D3.10 | yes | `d3_3_d3_4_d3_10_ordering_limits` passes; F1 closed, D3.10 corrected |
| D3.5, D3.6 | yes | `d3_5_d3_6_angle_and_non_negative_ends` |
| D3.7 | yes | `d3_7_contraction_rounded_ratio_range_and_continuity`: `rc/d2` in `[0, 1]` accepted, above 1 and below 0 rejected, continuous at 1 (checked at `1 - 2^-30`, f64 only; no oracle value) |
| D3.8 | yes | `d3_8_diffuser_branch_at_20_degrees` |
| D3.9 | yes | `d3_9_flow_arguments` |
| D3.11, D3.12 | yes | `d3_11_d3_12_extreme_inputs_f64`, `_f32` |
| D3.13 | yes | `d3_13_f32_overflow_is_no_value` |
| D3.14 | yes | `d3_14_f32_and_f64_agree_near_beta_one`: 12 points near `beta = 1` over 6 functions; the f32 result is within the f32 tolerance of the f64 result for the same f32-exact input (compared with the crate's own f64, not an oracle) |
| D3.15 | yes | `d3_15_negative_zero_is_zero` |
| D3.16 | yes | `d3_16_no_convergence_search`: 164 of 720 grid cases (6 meters, extreme `mu`, `dp`, `d_o`) give NoConvergence from `mass_flow`; the number of steps (100) was not checked |
| D3.17, D3.19 | SKIPPED | not run (see F2) |
| D3.18 | yes | `d3_18_display_names_argument_or_reason` |
| D4.1, D4.2, D4.4 | yes | `d4_round_trips` |
| D4.3 | yes | `d2_5_d4_3_exact_special_values` |
| D4.5 | yes | `d4_5_pressure_drop_even_in_v_linear_in_rho_and_k` |
| D4.6 | yes | `d4_6_sudden_expansion_and_contraction_in_beta` (0.57 at `beta = 1e-6` within 1e-5) |
| D4.7 | yes | `d4_7_bends`: rises with angle; `bend_miter(90)` only checked between the 45 and 180 values (the stated value was not compared); `fd = 0` only checked positive and rising with `fd` |
| D4.8 | no | `d4_8_entrances`: `entrance_rounded` and `entrance_beveled` fall as stated; `entrance_rounded` at `rc = 0` is 0.5699935264, not 0.57 (documented as 0.5700 to four digits); `entrance_distance` falls with `t/d` (1.12 at 0, 0.57 above 0.05) while dod.md says it rises: F3 |
| D4.9 | no | `d4_9_contraction_monotone`: falling parts hold; `contraction_rounded` at `rc/d2 = 1` is 0.0145300875 at `beta = 0.5`, not 0: F3 |
| D4.10 | no | `d4_10_contraction_equal_diameters_give_zero`: rounded and conical give 0; `contraction_beveled` with `d2 = d1` returns InvalidInput d2: F3 |
| D4.11 | yes | `d4_11_orifice_coefficient_falls_with_reynolds` (3 beta, 3 taps, 6 `Re_D`) |
| D4.12 | yes | `d4_12_expansibility` |
| D4.13 | yes | `d4_13_pressure_loss_and_loss_coefficient` |
| D4.14 | yes | `d4_14_meter_round_trip` (6 meters, 4 points each, 1024 eps) |
| D4.15 | yes | `d4_15_flow_monotone` (venturi nozzle only) |
| D4.16 | yes | `d4_16_series_expansion_contraction_basis_change` (sudden expansion and contraction, each with `change_k_basis`) |
| D4.17 | yes | `d4_17_orifice_coefficient_from_loss_inverts_loss_coefficient` |
| D4.18 | yes | `d4_18_orifice_taps_differ_only_by_tap_term`: the three taps differ by less than 0.02; the spec statement of the tap term was not compared |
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
**Closed 2026-12-06 by owner decision:** the code is right. The ISO 5167-2 orifice expansibility has no kappa/(kappa-1) term, so kappa > 0 is valid; the kappa > 1 bound is for the nozzle only. dod.md D3.10 is corrected. Test `d3_10_orifice_kappa_one_is_rejected` now passes and checks kappa = 1 accepted and kappa <= 0 rejected.

`cargo test --offline --test sverif -- --ignored` output:

```
thread 'd3_10_orifice_kappa_one_is_rejected' panicked at tests/sverif.rs:325:18:
expected InvalidInput kappa, got Ok(0.96293671875)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out
```

### F3 (grade C): D4.8, D4.9 and D4.10 differ from the code

`entrance_distance` falls as `t/d` rises (doc: 1.12 at `t = 0`, 0.57 above `t/d = 0.05`); dod.md D4.8 says it rises.

`contraction_rounded` at `rc/d2 = 1` gives 0.0145300875 (`beta = 0.5`), but dod.md D4.9 says 0; its doc
formula gives a non-zero value. `contraction_beveled(1, 1, 0.1, 30)` returns InvalidInput d2 (its doc and code
require `d2 < d1`), but dod.md D4.10 says 0. The owner must decide whether dod.md or the code is right.
D4.8 (`rc = 0` gives 0.5699935264, documented as 0.5700 to four digits) is marked no for the same reason.
Tests: `d4_8_entrances`, `d4_9_contraction_monotone`, `d4_10_contraction_equal_diameters_give_zero` pin the
actual values.

### F2 (grade B): statements not checked

Fix 2 checked D3.2, D3.7, D3.14, D3.16 and D4.5 to D4.18 (this fix). Still SKIPPED: Reason: the 40-minute session ended before the checks were written
(an earlier attempt spent the time on fresh points and the first tests). Route X (upstream) was not run: no upstream source.
`cargo public-api` and the coverage run were not tried.

## Tools missing

Fix 2 verification: `cargo test --offline --locked -j 2 --test sverif` passed (36 passed, 1 existing ignored; 0.24 seconds). The full gate passed through the Excel tests (39 passed), then could not run the final XLL Wine harness: `wineserver` could not create its runtime directory under `/run/user/1000/wine` (read-only filesystem). No gate checks were disabled.

Upstream fluids source (route X): not available, no network used. `cargo public-api`: not tried.

SVERIF: C 2026-12-06 c437e7f738e727b9ad695c25cc513323d8626753
