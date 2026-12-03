# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-fluid-fittings-wasm`, not published) builds a WebAssembly
module with a plain C ABI. It has no import and no wasm-bindgen. It uses the code and detail functions
of the C library `capi/`. Arguments and results are `f64`; the `f32` form rounds each argument to `f32`
and runs the core in `f32`.

## Status

| Part | Content | State |
|---|---|---|
| 1 | The crate `wasm/`: the calls of 38 functions, this document | done | Cv |
| 2 | The JavaScript wrapper | not written | Kv |
| 3 | The gate step: types check and fixture replay | not written | K |
| 4 | The document and the example | not written | Cv |

## Module ABI

All addresses are `u32` offsets into the module memory. The state is one record per thread.

Exports:

| Export | Meaning |
|---|---|
| `rm_fluidfittings_wasm_args(count) -> u32` | Clears results and sets the argument list to `count` zeros; returns its address (0 if `count` is above 16777216). |
| `rm_fluidfittings_wasm_call(function) -> i32` | Calls the function with the `f64` arguments; returns the status. |
| `rm_fluidfittings_wasm_call_f32(function) -> i32` | The same, in `f32`. |
| `rm_fluidfittings_wasm_result_ptr() -> u32` | Address of the result list (`f64`). |
| `rm_fluidfittings_wasm_result_len() -> u32` | Number of result values (0 after an error). |
| `rm_fluidfittings_wasm_error_ptr() -> u32` | Address of the detail record. |
| `rm_fluidfittings_wasm_function_count() -> u32` | 38. |
| `rm_fluidfittings_wasm_function_name(function) -> u32` | Address of the zero-ended name; 0 if unknown. |
| `rm_fluidfittings_wasm_status_name(status) -> u32` | Address of the C kind name (`status & 255`), or `bad_call` for kind 100. |
| `rm_fluidfittings_wasm_version() -> u32` | Address of the zero-ended version text. |

Call order: `args(count)`, write the `count` values at the address (read the address again after any
other call that can grow memory), `call(function)` or `call_f32(function)`, then read the status, and
`result_len` values at `result_ptr`, or the detail record at `error_ptr`. The pointers stay valid until
the next `args` or `call`.

Record layout: the detail record is the C library struct `RmFluidfittingsErrorDetail` (see
`docs/c-api.md`), with this 208-byte layout (all integers little-endian):

| Offset | Field | Type |
|---|---|---|---|
| 0 | code | i32 | Kv |
| 4 | set | u32 | Cv |
| 8, 16, 24 | expected, found, index | u64 each |
| 32, 40 | expected_value, found_value | f64 each |
| 48 | field | 32 UTF-8 bytes, zero-terminated | K |
| 80 | reason | 128 UTF-8 bytes, zero-terminated | K |

Success writes a zero record. Core errors in this version set no numeric detail bits.

Status codes: 0 is success. A core error gives the C code `kind + 256 * (k + 1)`, with `k` the 0-based
position of the named argument (kind 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`). 100
(`RM_FLUIDFITTINGS_WASM_BAD_CALL`, `bad_call`) is a wrong argument count, an unknown function number or
a list above 16777216 values; the result list is then empty. An argument of an enum (`taps`, `meter`) is
its integer code as `f64`; any other value is `invalid_input` for that argument.
An oversized `args` request clears the arguments and results and sets status 100 in the detail
record. Calls keep returning 100 until a valid `args` request replaces the rejected list.

Function numbers 0 to 31 follow the export lines of the C library. Numbers 32 to 37 are core functions
that the C library does not export. Each function gives one result value.

| No | Function | Arguments | Result (one f64) |
|---|---|---|---|
| 0 | `cv_to_kv` | cv | Kv |
| 1 | `kv_to_cv` | kv | Cv |
| 2 | `k_to_kv` | k, d | Kv |
| 3 | `kv_to_k` | kv, d | K |
| 4 | `k_to_cv` | k, d | Cv |
| 5 | `cv_to_k` | cv, d | K |
| 6 | `change_k_basis` | k1, d1, d2 | K |
| 7 | `pressure_drop` | k, rho, v | pressure drop |
| 8 | `k_from_pressure_drop` | dp, rho, v | K |
| 9 | `expansion_sudden` | d1, d2 | K |
| 10 | `entrance_sharp` | none | K |
| 11 | `exit_normal` | none | K |
| 12 | `entrance_rounded` | d, rc | K |
| 13 | `entrance_angled` | angle | K |
| 14 | `entrance_beveled` | d, l, angle | K |
| 15 | `entrance_distance` | d, t | K |
| 16 | `contraction_sudden` | d1, d2 | K |
| 17 | `contraction_rounded` | d1, d2, rc | K |
| 18 | `contraction_conical` | d1, d2, angle, fd | K |
| 19 | `diffuser_conical` | d1, d2, angle, fd | K |
| 20 | `bend_rounded` | d, rc, angle, fd | K |
| 21 | `bend_miter` | angle | K |
| 22 | `orifice_expansibility` | d, d_o, p1, p2, kappa | expansibility |
| 23 | `orifice_pressure_loss` | d, d_o, c, dp | pressure drop |
| 24 | `orifice_loss_coefficient` | d, d_o, c | K |
| 25 | `isa_1932_nozzle_coefficient` | d, d_o, re_d | discharge coefficient |
| 26 | `long_radius_nozzle_coefficient` | d, d_o, re_d | discharge coefficient |
| 27 | `venturi_nozzle_coefficient` | d, d_o | discharge coefficient |
| 28 | `nozzle_expansibility` | d, d_o, p1, p2, kappa | expansibility |
| 29 | `orifice_coefficient` | d, d_o, re_d, taps | discharge coefficient |
| 30 | `mass_flow` | meter, d, d_o, dp, rho, mu, epsilon | mass flow |
| 31 | `differential_pressure` | meter, d, d_o, qm, rho, mu, epsilon | pressure drop |
| 32 | `contraction_beveled` | d1, d2, l, angle | K |
| 33 | `diffuser_curved` | d1, d2, l | K |
| 34 | `diffuser_pipe_reducer` | d1, d2, l, fd1, fd2 | K |
| 35 | `entrance_beveled_orifice` | d, d_o, l, angle | K |
| 36 | `orifice_quarter_circle_coefficient` | d, d_o | discharge coefficient |
| 37 | `orifice_coefficient_from_loss` | d, d_o, k | discharge coefficient |
