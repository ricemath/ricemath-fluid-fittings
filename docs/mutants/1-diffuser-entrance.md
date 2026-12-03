Previously uncaught: 6; killed by this row: 4; equivalent: 2.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/diffuser.rs:138`, `diffuser_conical` | `b < half` to `b <= half` | At the only changed input, `b = 0.5`, `b4 = 0.0625` exactly in both float types, so the extra subtraction is zero and leaves the positive `g` unchanged. |
| `src/diffuser.rs:147`, `diffuser_conical` | `b < half` to `b <= half` | At `b = 0.5`, the first correction is exactly zero and multiplication of `12.8` by the exact `b6 = 1/64` yields the same floating value as `0.20`, so both branches perform the same remaining subtraction and multiplication. |

The public regression tests are in `tests/mutants_1_diffuser_entrance.rs`:

- `reducer_upstream_friction_is_independent_of_length_units` isolates the upstream
  wall-friction term and rejects the `*` to `/` mutation at `src/diffuser.rs:245:88`.
- `reducer_downstream_friction_is_independent_of_length_units` isolates downstream
  friction and rejects the `/` to `*` mutation at `src/diffuser.rs:246:44`.
  Both tests compare the same geometry in two length units, in binary32 and binary64;
  the expected equality follows from the dimensionless definition of K.
- `entrance_at_gap_limit_retains_polynomial_rounding` rejects `>` to `>=` at
  `src/entrance.rs:354:18`. At the computed binary64 ratio `0.05`, polynomial
  evaluation yields the floating value immediately above the constant `0.57`.
  The next representable gap selects the constant branch instead.
- `orifice_at_diameter_limit_skips_small_pipe_correction` rejects `<` to `<=`
  at `src/orifice.rs:103:10`. The selected binary32 inputs cancel in the final
  tap subtraction, giving exact zero. The mutated comparison adds a nonzero
  small-pipe correction at the diameter threshold. These inputs are outside the
  recalled validity range but inside the checked domain, as the public API permits.

The tests use public results without duplicating the implementation formulas.
No production-code defect was found, and production code is unchanged.

## Validation

With cargo-mutants 27.1.0, a run filtered to the six listed mutations and the
new integration test completed with **4 caught, 2 missed, 0 timeouts**. Both
missed mutations are the equivalent comparisons in the table above. All four
new tests passed together in 0.02 seconds in the focused test run.

The complete three-module sweep examined 534 mutations: **479 caught, 2 missed,
53 unviable, 0 timeouts**. The only missed mutations were the two equivalents
listed above. The initial full run was interrupted because of its build rate;
the completed rerun disabled debug symbols through `CARGO_PROFILE_TEST_DEBUG=0`
and `CARGO_PROFILE_DEV_DEBUG=0` without changing repository configuration.

The project gate passed with final line `GATE GREEN`. Its invocation used
`XDG_CACHE_HOME="$PWD/target/cache"` so Go staticcheck could write its cache
inside the checkout; the default cache location was read-only. Both standard
and no_std Rust tests, lint checks, C checks, and Go checks passed.
