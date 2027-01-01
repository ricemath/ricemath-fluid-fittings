SVERIF definitions of done, written from the inputs only, 2026-12-06, base fd0c72c

## Current verification scope

The statements below are historical acceptance statements, retained for provenance.
The current source policy and `docs/withdrawn.txt` take precedence over their
38-function numerical requirements. Withdrawn functions and withdrawn meter paths
must not be regenerated or tested for numerical values. Active functions retain
their existing bounds; withdrawal does not relax any active calculation check.

`docs/sverif/followups.md` records each open finding and each SKIPPED or no result
with evidence or the reason it cannot close here. Missing upstream packages are
not numerical evidence. The iteration-count observation limit does not establish
an executed count, and no pending owner decision is assumed. The full gate,
coverage and long mutation measurements belong to factory verification in this
session. This scope note neither changes the original statements nor assigns a grade.

## Input limits

Read: AGENTS.md, PLAN.md, PROVENANCE.md, the `range_note` and `validation` fields of spec/, the `pub use` and `pub mod` lines of src/lib.rs, the `pub fn` lines of the modules, the `Error` enum in src/error.rs, the C header function names, the wasm type file `wasm/js/fluid-fittings.d.ts`, the Go and Go cgo `func` lines, and the Python `__all__`. Not read: function bodies, tests, oracle code, fixtures. Disclosure: one `grep` of `^func [A-Z]` over `go/*.go` also printed the names (not the bodies) of Go test functions.

Not available: the upstream `fluids` package is not installed on this machine (`import fluids` fails), so the list of its public functions in fittings.py and flow_meter.py could not be taken. The upstream names come from PLAN.md and the spec fields; SVERIF-2 must list the upstream public functions (call `dir()` of `fluids.fittings` and `fluids.flow_meter`) and check D1.6. No network was tried. The ISO and book sources are `read: none` in PROVENANCE.md; no locator is stated here that was not read. Where a statement says "spec tolerance", it means the bound `|y - o| <= k eps |o|` of the fixture header and spec `validation` fields (PLAN.md section "Sources and validation routes").

Scope facts used: 32 functions of release 0.1 in 11 modules (PLAN.md lines 14 to 25), types `Error`, `Float`, `Meter`, `Taps`, constant `VERSION`. The base also holds public functions that are not in the PLAN.md scope table: `contraction_beveled`, `diffuser_curved`, `diffuser_pipe_reducer`, `entrance_beveled_orifice`, `orifice_quarter_circle_coefficient`, `orifice_coefficient_from_loss` (named in spec files `contraction_beveled`, `diffuser_more`, `entrance_orifice`, `orifice_more`, and in the C header, wasm, Go and cgo surfaces). They are not in the root `pub use` list of src/lib.rs.

Open binding chains (pyo3, SIMD) are absent from the base: they are not a finding (D5 note).

## Statements

Check key: CMD = a command whose output answers yes or no; ORA = a fresh oracle point (route O, and X where available) not in tests/fixtures/; PROP = a property test or a numeric property; READ = a read of named files.

### D1 Scope complete

| id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | Each of the 32 functions of PLAN.md lines 16 to 25 exists as `pub fn` in its module with the signature of its spec `signatures` field. | PLAN.md:14-25; spec `signatures` | CMD `grep -n 'pub fn' src/<module>.rs` against spec |
| D1.2 | Module `valve` has `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`. | PLAN.md:16 | CMD grep |
| D1.3 | Modules `basis` (`change_k_basis`, `pressure_drop`, `k_from_pressure_drop`) and `expansion` (`expansion_sudden`) are complete. | PLAN.md:17-18 | CMD grep |
| D1.4 | Module `entrance` has `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance`, `exit_normal`; module `contraction` has `contraction_sudden`, `contraction_rounded`, `contraction_conical`; `diffuser` has `diffuser_conical`; `bend` has `bend_rounded`, `bend_miter`. | PLAN.md:19-22 | CMD grep |
| D1.5 | Module `orifice` has `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient`; `nozzle` has `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility`; `flow` has `mass_flow`, `differential_pressure`. | PLAN.md:23-25 | CMD grep |
| D1.6 | Each public function of upstream `fluids.fittings` and `fluids.flow_meter` is in scope, or is in PLAN.md "Scope cuts" (tees, Crane tables, Darby 3-K, Hooper 2-K, venturi tube constants), or is named in a finding as in neither. | PLAN.md:30-41; PROVENANCE.md:9 | READ `dir(fluids.fittings)`, `dir(fluids.flow_meter)` where fluids is installed; else report SKIPPED |
| D1.7 | Tees (converging and diverging, run and branch) are absent from the public API, as scope cut 1 says. | PLAN.md:32 | CMD grep `tee` in src/ finds no `pub fn` |
| D1.8 | The six functions beyond the scope table (`contraction_beveled`, `diffuser_curved`, `diffuser_pipe_reducer`, `entrance_beveled_orifice`, `orifice_quarter_circle_coefficient`, `orifice_coefficient_from_loss`) each have a spec file, a spec `signatures` entry and `status: implemented`; their absence from the PLAN.md scope table is reported as a doc finding. | spec/contraction_beveled.yaml, diffuser_more.yaml, entrance_orifice.yaml, orifice_more.yaml | READ spec; CMD `python3 tools/check_specs.py` |
| D1.9 | Every public function of a function module is also re-exported at the crate root, or the finding names it (the six of D1.8 are not in the `pub use` lines). | src/lib.rs:66-83 | CMD `grep -n 'pub use' src/lib.rs` against `grep -n 'pub fn' src/*.rs` |
| D1.10 | The root exports `Error`, `Float`, `Meter`, `Taps` and `VERSION`; `VERSION` equals the `Cargo.toml` version (0.1.2). | src/lib.rs:61-86; PLAN.md:3 | CMD `grep -n '^version' Cargo.toml`; a test that prints `VERSION` |
| D1.11 | `Taps` has `Corner`, `Flange`, `DAndHalfD`; `Meter` has `Orifice(Taps)`, `Isa1932Nozzle`, `LongRadiusNozzle`, `VenturiNozzle`; both are `#[non_exhaustive]`. | PLAN.md:27-28 | CMD `grep -n 'non_exhaustive\|pub enum' src/meter.rs` |
| D1.12 | Each function with a spec `signatures` entry for both types is generic over `Float` and runs for `f32` and `f64`. | PLAN.md:11; G1 | CMD compile of a call with `f32` and `f64` for each of the 32 functions (SVERIF-2 writes the call list from D1.2 to D1.5) |
| D1.13 | The `Float` trait is sealed: a downstream type cannot implement it. | PLAN.md:45 (G1) | CMD compile-fail snippet implementing `Float` for a local type |
| D1.14 | No `todo!`, `unimplemented!`, `unsafe` (outside `capi/` and `wasm/`) or `#[allow]` is in src/. | AGENTS.md:47 | CMD `grep -rn 'todo!\|unimplemented!\|unsafe\|#\[allow' src/` is empty |
| D1.15 | Every spec file has `status: implemented`; none has `status: planned`. | AGENTS.md:52 | CMD `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.16 | The crate has `libm` as its only dependency and no dev-dependency; `no_std` without feature `std`; no allocation. | AGENTS.md:38, PLAN.md:48 | CMD `cargo tree --offline --prefix none`; `cargo build --offline --no-default-features` |
| D1.17 | `Error` has exactly the variants `InvalidInput { name, reason }`, `NoValue { reason }` and `NoConvergence { reason }`, and is `#[non_exhaustive]`. | PLAN.md:50-52 (G3) | READ src/error.rs enum lines |

### D2 Formula correct

| id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | `cv_to_kv` and `kv_to_cv` use the factor 0.8649776554423018 (exact definitions: Kv m3/h of water at 1 bar, Cv US gal/min at 1 psi) and agree with fluids. | PLAN.md:37-40 | ORA 6 new points per type; route X for these two |
| D2.2 | `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k` agree with route O (exact definitions) within the spec tolerance; they differ from fluids by about 0.07 percent and have no route X check. | PLAN.md:37-40 | ORA 6 new points per function; READ that no X test exists |
| D2.3 | `change_k_basis` gives `K2 = K1 (d2/d1)^4`. | PLAN.md:61 (G6) | ORA 6 new points per type |
| D2.4 | `pressure_drop` gives `dp = K rho v^2 / 2`, and `k_from_pressure_drop` gives its inverse. | PLAN.md:61 | ORA 6 new points each, including negative `v` where the range_note allows it |
| D2.5 | `expansion_sudden` gives the Borda-Carnot loss from the momentum balance for `d1 <= d2`, and exactly 0 for `d1 = d2`. | spec/expansion.yaml range_note | ORA 6 points including `beta = 1 - 2^-30` |
| D2.6 | Each of `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance` agrees with route O and route X (fluids) at new points within the spec tolerance; `entrance_sharp` is 0.57 and `exit_normal` is 1 exactly. | spec/entrance.yaml; PLAN.md:62 (G7) | ORA 6 new points per function; X where available |
| D2.7 | `contraction_sudden`, `contraction_rounded`, `contraction_conical` agree with routes O and X at new points within the spec tolerance. | spec/contraction.yaml | ORA 6 new points per function |
| D2.8 | `diffuser_conical` agrees with routes O and X at new points, on both sides of the branch at 20 degrees. | spec/diffuser.yaml | ORA 4 points below and 4 above 20 degrees |
| D2.9 | `bend_rounded` and `bend_miter` agree with routes O and X at new points within the spec tolerance. | spec/bend.yaml | ORA 6 new points per function |
| D2.10 | `orifice_coefficient` (Reader-Harris/Gallagher) agrees with routes O and X for each of the three `Taps` values at new `(d, d_o, re_d)` points. | spec/orifice.yaml; PLAN.md:65-67 (G8) | ORA 6 points per tap, 18 in all |
| D2.11 | `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient` agree with route O at new points within the spec tolerance. | spec/orifice.yaml | ORA 6 points per function |
| D2.12 | `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility` agree with routes O and X at new points. | spec/nozzle.yaml | ORA 6 points per function |
| D2.13 | `mass_flow` agrees with route O (the fixed point of PLAN.md G9, route S findroot) and route X (`differential_pressure_meter_solver`) for each of the four `Meter` variants at new points. | spec/flow.yaml; PLAN.md:68-69 | ORA 4 points per variant, 16 in all |
| D2.14 | `differential_pressure` agrees with route O at new points for each `Meter` variant, within its stated tolerance (`k = 128` in f64, 64 in f32). | PLAN.md:186-187 | ORA 4 points per variant |
| D2.15 | The six extra functions of D1.8 agree with routes O and X at new points within the tolerance of their spec files. | spec/contraction_beveled.yaml, diffuser_more.yaml, entrance_orifice.yaml, orifice_more.yaml | ORA 6 points per function |
| D2.16 | Each f32 result is within the f32 tolerance of the same route O value (the accuracy table of PLAN.md:105-142 holds at new points: the error is at most the stated `k` times `eps` of f32). | PLAN.md:101-103, 107-142 | ORA 6 points per function, both types; report the largest error in units of the bound |
| D2.17 | Near `beta = 1` the functions that go to 0 (G5) keep full relative accuracy at `1 - beta = 2^-20`, `2^-40` and `2^-50` (new values: `2^-30`, `2^-45`). | PLAN.md:57-60 | ORA with mpmath at 60 digits |

### D3 Edges

| id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Each function returns `InvalidInput` with the name of the first bad argument, in signature order, for NaN in any float input (all 30 functions that take a float). | PLAN.md:50-51 | CMD loop over functions and arguments; compare `name` |
| D3.2 | Each such function returns `InvalidInput` for `+inf` and `-inf` in any float input where the spec says "finite". | spec range_note fields | same loop |
| D3.3 | Each diameter argument (`d`, `d1`, `d2`, `d_o`) rejects 0 and a negative value; `d_o` of the orifice and nozzle functions rejects `d_o >= d` where the spec says strict (`d_o < d`) and accepts `d_o = d` where it says `<=`. | spec/orifice.yaml, flow.yaml, nozzle.yaml, expansion.yaml | CMD loop at `d_o = d`, `d_o = d (1 + eps)`, `d_o = d (1 - eps)` |
| D3.4 | `contraction_*` and `entrance_beveled_orifice` reject `d2 > d1` (`d_o > d`), and `contraction_sudden` accepts `d2 = d1`; `expansion_sudden` rejects `d1 > d2` with name `d1`; `diffuser_conical` rejects `d2 < d1` with name `d1` and accepts `d2 = d1` with exactly zero loss. | spec/contraction.yaml, expansion.yaml, diffuser.yaml | CMD at both sides of the limit |
| D3.5 | Angle ends: `entrance_angled` accepts `(0, 90]`; `entrance_beveled` accepts `[0, 90]`; `contraction_conical` and `diffuser_conical` both accept `(0, 180]` as their specs say; `bend_rounded`, `bend_miter` accept `(0, 180]`; each rejects 0 or the next float above the end where it is open or closed. | spec range_note fields | CMD at `0`, `next_up(0)`, `end`, `next_up(end)` |
| D3.6 | Non-negative arguments (`l`, `rc`, `t`, `fd`, `fd1`, `fd2`) accept 0 and reject negative numbers (including the largest negative subnormal), as each spec says; where a spec says strict (`l > 0` of the pipe reducer) 0 is rejected. | spec/entrance.yaml, bend.yaml, diffuser_more.yaml | CMD |
| D3.7 | `contraction_rounded` accepts `rc/d2` in `[0, 1]` as its spec says and the result is continuous at `rc/d2 = 1`. | spec/contraction.yaml | ORA at `rc/d2 = 1 - 2^-30`, `1` |
| D3.8 | `diffuser_conical` has the branch switch at 20 degrees: the values on both sides differ by about 0.5 percent as the spec says (not an exact join); the function does not panic or return NaN at 20 degrees. | spec/diffuser.yaml range_note | ORA at `20 - 2^-30`, `20`, `20 + 2^-30` |
| D3.9 | Flow functions: `dp`, `qm`, `rho`, `mu` of `mass_flow` and `differential_pressure` reject 0 and negative values; `epsilon` accepts `(0, 1]` only. | spec/flow.yaml range_note | CMD |
| D3.10 | Orifice and nozzle expansibility reject `p2 > p1` and accept `p2 = p1` (result 1). The nozzle rejects `kappa <= 1`; the orifice rejects `kappa <= 0` only (ISO 5167-2 orifice formula has no kappa/(kappa-1) term). | spec/orifice.yaml, nozzle.yaml | CMD |
| D3.11 | Subnormal inputs (smallest positive subnormal, f32 and f64) never panic: each function returns a finite value, `InvalidInput` or `NoValue`. | PLAN.md:51 | CMD loop over all functions |
| D3.12 | The largest finite value (`f64::MAX`, `f32::MAX`) in each float argument never panics: the result is a finite value, `InvalidInput` or `NoValue`, and a non-finite result is never returned as `Ok`. | PLAN.md:51 (`NoValue`) | CMD loop; check `Ok(x)` implies `x.is_finite()` |
| D3.13 | f32 overflow: a call whose result fits `f64` but not `f32` (for example `pressure_drop` with `k rho v^2` above `f32::MAX`) gives `Err(NoValue)` for `f32` and `Ok` for `f64`. | PLAN.md:50-51 | CMD with `K = 1e20, rho = 1e3, v = 1e10` |
| D3.14 | f32 loss: the same input given as `f32` and as `f64` gives results that differ by at most the f32 tolerance, for the inputs near `beta = 1` where G5 forms matter. | PLAN.md:57-60 | ORA both types, 6 points |
| D3.15 | `-0.0` is accepted or rejected as `0.0` for every argument (no sign-of-zero difference). | spec range_note fields | CMD loop |
| D3.16 | `mass_flow` returns `NoConvergence` only after 100 steps; a case that needs more than 100 steps (or the stop rule `|q_n - q| <= 4 eps q_n` never met) is found or constructed, and the error is reachable from a public call. | PLAN.md:51, 68-69; spec/flow.yaml | CMD search with extreme `mu`, `dp` and each `Meter`; if none found, report as a finding (variant not reachable) |
| D3.17 | `Error::NoValue` is reachable from a public call (D3.13) and `Error::InvalidInput` is reachable (D3.1); `NoConvergence` per D3.16. | PLAN.md:50-52 | CMD |
| D3.18 | The Display text of each variant names the argument (`InvalidInput`) or reason. | src/error.rs | CMD `format!("{e}")` for each variant |
| D3.19 | The venturi nozzle needs one step of the flow iteration (its coefficient does not depend on Re). | spec/flow.yaml route P | PROP count the steps through a result that equals the first step |

### D4 Properties

| id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Round trip: `kv_to_cv(cv_to_kv(x)) = x`, `k_to_kv`/`kv_to_k` and `k_to_cv`/`cv_to_k` are inverse pairs, within 4 eps. | spec/valve.yaml | PROP 20 random points |
| D4.2 | Round trip: `k_from_pressure_drop(pressure_drop(K, rho, v), rho, v) = K` and `change_k_basis(change_k_basis(K, d1, d2), d2, d1) = K`. | spec/basis.yaml | PROP |
| D4.3 | `change_k_basis(K, d, d) = K` exactly. | PLAN.md:61 | PROP |
| D4.4 | Cv and Kv scale: `cv_to_kv(a x) = a cv_to_kv(x)`; `K` scales as `d^4` in `k_to_kv`. | PLAN.md:37-40 | PROP |
| D4.5 | `pressure_drop` is even in `v`, linear in `rho` and in `K`. | PLAN.md:61 | PROP |
| D4.6 | `expansion_sudden` and `contraction_sudden` fall to 0 as `beta` goes to 1; `expansion_sudden` rises as `beta` falls; `contraction_sudden` at `beta` near 0 equals the sharp-entrance limit 0.57 as the spec says. | spec/expansion.yaml, contraction.yaml | PROP; ORA at `beta = 1e-6` |
| D4.7 | `bend_rounded` and `bend_miter` rise with the angle; `bend_miter(90)` is the stated 90 degree value; `bend_rounded` with `fd = 0` is the frictionless bend. | spec/bend.yaml | PROP |
| D4.8 | `entrance_rounded` falls as `rc/d` rises, from 0.57 at `rc = 0`; `entrance_beveled` falls as `l/d` rises; `entrance_distance` follows the published correlation (it decreases between `t/d` = 0.01 and 0.05). | spec/entrance.yaml | PROP monotone group |
| D4.9 | `contraction_rounded` falls as `rc/d2` rises; at `rc/d2 = 1` it keeps the formula `K = 0.0696 * 0.431 * (1 - beta) * (1 - beta^5)`, giving 0.0145300875 at `beta = 0.5`; `contraction_conical` and `contraction_beveled` fall as `beta` rises. | spec/contraction.yaml, contraction_beveled.yaml; owner decision Option 3 | PROP `tests/sverif.rs`: `d4_9_contraction_monotone`, `f3_d4_9_rounded_endpoint_keeps_formula` (independent exact rational evidence, f64/f32) |
| D4.10 | `contraction_*` with `d2 = d1` gives exactly 0 for rounded, conical and beveled forms; the beveled form validates all arguments before returning zero, including the historical generated `(1, 1, 0, 30)` replay row in both types. | spec/contraction.yaml, contraction_beveled.yaml; owner decision Option 3 | CMD `tests/sverif.rs`: `d4_10_contraction_equal_diameters_give_zero`, `f3_d4_10_beveled_equal_diameters_are_zero` (f64/f32, invalid geometry) |
| D4.11 | The orifice coefficient `C` falls with `Re_D` at fixed `beta` (the `mono` column). | spec/orifice.yaml route P | PROP at new `beta` |
| D4.12 | `orifice_expansibility` is 1 at `p2 = p1` and falls as `p2` falls; `nozzle_expansibility` likewise. | spec/orifice.yaml, nozzle.yaml | PROP |
| D4.13 | `orifice_pressure_loss` is at most `dp`; `orifice_loss_coefficient` with `C = 1` is 0 at `beta = 1`. | spec/orifice.yaml route P | PROP |
| D4.14 | Round trip of the meter: `differential_pressure(mass_flow(dp)) = dp` within its tolerance, for each `Meter` variant. | spec/flow.yaml route P | PROP 4 points per variant |
| D4.15 | `mass_flow` rises with `dp` and with `rho`; `differential_pressure` rises with `qm`. | spec/flow.yaml | PROP |
| D4.16 | Conservation: the sum `K` of an expansion and a contraction in series obeys `dp = K rho v^2 / 2` with `K` in the basis of the smaller pipe, using `change_k_basis` (basis change keeps `dp`). | PLAN.md:61 | PROP: `pressure_drop` at both bases is equal |
| D4.17 | `orifice_coefficient_from_loss` inverts `orifice_loss_coefficient` within its tolerance. | spec/orifice_more.yaml | PROP round trip |
| D4.18 | `orifice_coefficient` for the three tap types differ from each other only as the spec says (same value where the formula has no tap term). | spec/orifice.yaml | CMD at 6 points |
| D4.19 | All functions are pure: two calls with the same arguments return identical bits; the result does not depend on the thread. | PLAN.md:45 (G1), AGENTS.md:119 | PROP 100 repeated calls |

### D5 Bindings agree

Surfaces present on the base: C library `capi/` (header `capi/include/ricemath_fluidfittings.h`), wasm `wasm/` (`wasm/js/fluid-fittings.js`, `.d.ts`), Go pure `go/`, Go cgo `go/cgo/`, Python ctypes `python/ricemath_fluid_fittings/`. Not on the base (no finding): pyo3, SIMD. Also present, not named in the task list: `perl/`, `matlab/`, `excel/`, `excel-xll/`, `docs/*.md` for them (SVERIF-2 may list them as extra).

| id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C: the header declares each function in f64 and in f32 (`_f32` suffix), 38 functions in each type (32 of D1.1 plus 6 of D1.8), plus `rm_fluidfittings_error_kind`, `_error_kind_name` and `_version`; the header declares 79 names. | capi header; PLAN.md:168 | CMD `grep -o 'rm_fluidfittings_[a-z0-9_]*(' header \| sort -u` against the Rust list |
| D5.2 | C: the six extra functions (D1.8) and the first 32 each have an f64 and an f32 form. | capi header | CMD |
| D5.3 | C: each function that can fail takes `detail` as its last argument; null is allowed; success writes an all-zero struct; the three error kinds map to three distinct codes and names. | AGENTS.md:114-118 | CMD C test calls each function with a bad input and with `detail = NULL` |
| D5.4 | C: the error `field` is the core argument name and the code is the C argument position, for each function and each argument. | AGENTS.md:118 | CMD C program, one bad argument at a time, per function |
| D5.5 | C: no `thread_local`, `static mut` or lock in `capi/src`. | AGENTS.md:119 | CMD grep |
| D5.6 | wasm: the module exports each function of D1.1 and D1.8 (`Functions` interface of `fluid-fittings.d.ts`: 38 camelCase names, f64 and the f32 `Precision`), and `call(name, args)`. | wasm/js/fluid-fittings.d.ts | CMD node script comparing names to the Rust list |
| D5.7 | wasm: an error throws `FluidFittingsError` with `status`, `code`, `input`, `reason`; the status codes equal the C codes (`STATUS`). | wasm d.ts lines 3-30 | CMD node script with one bad input per kind |
| D5.8 | wasm: `Meter` and `Taps` arguments are numbers; the number mapping equals the Rust enum order, and an out-of-range number gives an input error. | wasm d.ts (`taps: number`, `meter: number`) | CMD node script |
| D5.9 | Go pure: each function of D1.1 and D1.8 has an exported generic function `Name[T Float](...) (T, error)` (`EntranceSharp` and `ExitNormal` return `T` only); `go/errors.go` maps each error variant to a Go error value usable with `errors.Is`/`errors.As`. | go/*.go func lines; go/errors.go | CMD `go doc` list against the Rust list |
| D5.10 | Go pure: no `require` in `go/go.mod`, no `go.sum`. | AGENTS.md:88 | CMD `ls`, `grep require` |
| D5.11 | Go cgo: each function exists in an f64 and an `F32` form with the same arguments, and maps errors as Go pure does. | go/cgo/fluidfittingscgo.go | CMD `grep -c '^func [A-Z]'` equals 2 x the C count minus the three helper functions; the error text equals the Go pure text |
| D5.12 | Go cgo exports the `Meter`/`Taps` functions (`MassFlow`, `DifferentialPressure`, `OrificeCoefficient`) and the six extras (the grep of the first 40 cgo lines showed up to `OrificeLossCoefficient` only; the rest must be checked). | go/cgo/fluidfittingscgo.go | CMD list of exported names |
| D5.13 | Python ctypes: `__all__` of `python/ricemath_fluid_fittings/__init__.py` names each function of D1.1 and D1.8 once and the error classes (`_errors.py`) for the three error kinds, and `LibraryNotFoundError`, `__version__`. | python/ricemath_fluid_fittings/__init__.py | CMD `python3 -I -c "import ...; print(sorted(__all__))"` (the package needs the C library built) |
| D5.14 | Python: `__init__.pyi` types each public function; names equal `__all__`. | python/.../__init__.pyi | CMD name comparison |
| D5.15 | Fixture replay: each surface replays tests/fixtures/values.tsv (f64) and values_f32.tsv (f32) and gives results within the route tolerances (equal bits to the Rust core where the docs say so). | AGENTS.md:22; PLAN.md:168-170 | CMD replay run per surface (C, wasm, Go, cgo, Python) |
| D5.16 | The same new input gives the same bits in Rust, C, wasm (f64), Go cgo and Python ctypes for each of the 38 functions; Go pure agrees within the tolerance (Go may use fused operations). | PLAN.md:169-170 | ORA 3 new points per function, run through each surface |
| D5.17 | Every error variant reachable in Rust (D3.17) maps to the same kind name in each surface: `InvalidInput`, `NoValue`, `NoConvergence`. | AGENTS.md:114; D5.3, D5.7, D5.9 | CMD one call per kind per surface |
| D5.18 | A null pointer, a wrong enum value or a bad length at a C, wasm or Python boundary gives an error, never a crash. | AGENTS.md:47; PLAN.md:169 | CMD C test with NULL output |
| D5.19 | Each binding gives the same `VERSION` string as the Rust crate. | capi `_version`; python `__version__` | CMD |
| D5.20 | `unsafe` occurs only in `capi/` and `wasm/`, each time with a `// SAFETY:` comment. | AGENTS.md:47 | CMD `grep -rn 'unsafe' capi wasm` against `SAFETY` count |

### D6 Docs

| id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | The doc of each public function (38) states the units (SI, or the unit in the spec), the valid range, and the citation (source, locator `missing`, `read: none`) as the spec states. | AGENTS.md:61-62; spec `citations` | CMD `cargo doc` then READ each page; script greps the words "Range" and "Source" |
| D6.2 | All 38 functions compute in the caller's `Float` type: f32 operations for f32, f64 for f64, including coefficient conversion with `T::from_f64` and type-specific libm calls. Each function documents this implemented rule; no f64-evaluate-and-round-once behavior is claimed. | PLAN.md G1 and implemented generic methods | READ the doc of each function |
| D6.3 | Each public function has one doc example that compiles and passes. | AGENTS.md; task D6 | CMD `cargo test --doc --offline` shows at least 38 examples (or `tests/doc_examples.rs` names each function) |
| D6.4 | Each citation in a spec has `read` of `none`, `via` or `direct`; a locator is `missing` when `read: none`; no spec states a page, table or equation number. | AGENTS.md:57-62 | CMD python3 over spec/*.yaml |
| D6.5 | Each spec has the fields name, module, status, row, functions, signatures, summary, fixture, formula, range_note, citations, validation, types. | task text (14 spec files) | CMD `python3 tools/check_specs.py` |
| D6.6 | PLAN.md says what is later: sentences that call the C library, wasm, Go or Python later while the surface is on the base are listed as a doc finding, not a fail. | task D5 note | READ PLAN.md |
| D6.7 | The accuracy table in PLAN.md:105-142 equals `docs/validation-report.json` for each function and type. | PLAN.md:107 | CMD compare the two files by script |
| D6.8 | Each binding document (`docs/c-api.md`, `go.md`, `wasm.md`, `python.md`, and the others) names every public function of its surface; its example compiles or runs in the gate. | AGENTS.md:88; docs/ list | CMD gate steps; `grep` of each function name |
| D6.9 | `docs/release-checklist-0.1.md` states that nothing is published and the crate has `publish = false`. | PLAN.md:3-4 | CMD `grep publish Cargo.toml` |
| D6.10 | Code, comments and docs name no build machine, development branch or absolute machine path. | AGENTS.md:17-18 | CMD scan tracked source and documentation for machine-specific paths; a generic path-scan example builds its Unix home prefix from separate components so the example cannot match itself |

### D7 Tests mean what they say

| id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | tests/fixtures/ holds only `values.tsv`, `values_f32.tsv` and `MANIFEST`; the MANIFEST sha256 values match; the header names the generator, versions and date. | task text; AGENTS.md:22-33 | CMD `python3 tools/check_fixtures.py` |
| D7.2 | No fixture or oracle value is produced by a crate function: the oracle imports only mpmath, numpy and fluids and never the crate. | AGENTS.md:29-31 | CMD `grep -rn 'ricemath\|ctypes\|cdylib' tools/oracle` shows no use of the crate |
| D7.3 | The generated reference datasets cover all 38 functions and both types: 32 functions in tests/fixtures/values.tsv and values_f32.tsv, six in tests/data/ and their _f32 twins. The per-function value/error counts and replay test files are listed in the report inventory. | PLAN.md:14-25 | Rust `documentation_spec_test_and_dataset_inventory` in tests/sverif.rs compares every spec to the report and datasets |
| D7.4 | Numerical replay retains each generated row bound `k eps |o|` (exact zero for a zero oracle). Property tests use separate bounds for rounded reference constants, round trips, limits and scaling; they do not replace or widen replay. Shared route-X checks allow the oracle/upstream difference, and mono checks allow twice the larger adjacent row bound. Extra datasets may have larger k, including beveled contraction. | PLAN.md:101-103, 186 | READ `tests/common/` tolerance code and grep for numeric `1e-` in tests/ |
| D7.5 | No test has `#[ignore]` without a reason string. | task D7 | CMD `grep -rn '#\[ignore' tests src capi` |
| D7.6 | Each spec names existing Rust tests replaying its functions in both precisions from its generated dataset; the inventory lists value/error rows and checked error names. This is not proof of an exhaustive every-argument ordering matrix. | spec `validation` fields | CMD list of test names per file against spec `test` fields |
| D7.7 | A broken value fails the replay (the guard test). | PLAN.md:183 | CMD `cargo test --offline --test replay_guard` |
| D7.8 | The mutation run at the bar: `docs`/`mutants` report has no surviving mutant outside the listed equivalents. | task text (mutants at the bar); repo folder `mutants/` | READ the mutants folder summary |
| D7.9 | `tools/gate.sh` ends with `GATE GREEN`, lint standard v1 passes with an empty or counted baseline (`src/float.rs 1`). | AGENTS.md:70-73, 82 | CMD gate run with run-local temporary and cache folders |
| D7.10 | New route-X tests skip a value that differs from route O by more than `1e-9 |o|` and the skip count is listed per function. | PLAN.md:96-98 | READ generator header lines (the `x` column) |

Total: 17 + 17 + 19 + 19 + 20 + 10 + 10 = 112 statements.
