# C library

The full page is [docs/c-api.md](../docs/c-api.md). The header is `capi/include/ricemath_fluidfittings.h`; `python3 -I tools/gen_capi.py` writes it, and `capi/src/forms.rs`, from `docs/number-forms.tsv`.

## Number types

- `double` and `float` for every number input and result. The `_f32` functions compute in `float`.
- `int32_t` for the status and for the codes `meter` and `taps`.
- Taps codes: `RM_FLUIDFITTINGS_TAPS_CORNER` 0, `RM_FLUIDFITTINGS_TAPS_FLANGE` 1, `RM_FLUIDFITTINGS_TAPS_D_AND_HALF_D` 2.
- Meter codes: `RM_FLUIDFITTINGS_METER_ORIFICE_CORNER` 0, `_ORIFICE_FLANGE` 1, `_ORIFICE_D_AND_HALF_D` 2, `_ISA_1932_NOZZLE` 3, `_LONG_RADIUS_NOZZLE` 4, `_VENTURI_NOZZLE` 5.
- Memory: the caller owns every pointer. `out` must be aligned, writable and not null. The library has no state, so calls may run at the same time. Each call uses its own `detail`.

Each function with real parameters has four forms. The name of a form is the name of the function plus an ending:

- no ending: `double` in, `double` out.
- `_f32`: `float` in, `float` out.
- `_ratio`: each real parameter is an `rm_ratio` (`struct rm_ratio { int64_t num; int64_t den; }`, the value `num / den`). The result is a `double`, rounded one time, because no function of the list has an exact formula. A ratio with `den` 0 is an error.
- `_i64`: each real parameter is an `int64_t`. The result is the same as for `_ratio`. This form is necessary because C changes an `int64_t` to `double` with no message, and above 2^53 the value can change. `_i64` gives an error for an integer that `double` cannot hold. An `int32_t` goes into `_i64` with no loss.

The codes `meter` and `taps` stay `int32_t` in each form.

```c
float kf; double k;
rm_fluidfittings_expansion_sudden_f32(0.05f, 0.1f, &kf, NULL);   /* kf = 0.5625 */
rm_ratio a = {1, 20}, b = {1, 10};
rm_fluidfittings_expansion_sudden_ratio(a, b, &k, NULL);         /* k = 0.5625 */
rm_fluidfittings_expansion_sudden_i64(1, 2, &k, NULL);           /* k = 0.5625 */
rm_fluidfittings_expansion_sudden_i64(9007199254740993LL, 9007199254740994LL, &k, NULL);
                                                                  /* status 257: invalid_input, argument 0 */
```

These functions have no `_ratio` and no `_i64` form: `entrance_sharp` and `exit_normal` (no real parameter), the batch functions (their results are output slices, so they are in the Rust library only), and the functions with a measured number, a list or a structure (`_u`, `_propagate`), because a form with an `rm_ratio` would need memory that the library allocates. The list is `docs/number-forms.tsv`; the test `capi/tests/number_forms_edge.rs` fails when a form of the list is missing from the header.
