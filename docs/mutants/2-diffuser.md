Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/diffuser.rs:138`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where `b4 = 0.0625` exactly in both float types, so the finite correction is positive zero and subtracting it leaves the positive `g` unchanged. |
| `src/diffuser.rs:147`, `diffuser_conical` | `b < half` to `b <= half` | Only `b = 0.5` changes branches, where the first correction is exactly zero and `b6 = 1/64` scales the floating literal `12.8` exactly to the floating literal `0.20`, leaving the same subtraction and result bits in both float types. |

The float trait is sealed to binary32 and binary64. At either comparison,
validated inputs ensure a finite ratio; a NaN cannot reach the boundary.
For the middle-angle branch, `20 < angle <= 60` ensures a finite square
root and positive `g`. For the wide-angle branch, `60 < angle <= 180`
ensures a finite square root. Both mutations leave input validation,
friction handling, the final multiplication and result validation unchanged.
These are equivalent even when division rounds unequal diameters to an
exact ratio of one half: both branches use that same computed `b`.

`tests/mutants_2_diffuser.rs` checks the public boundary results against the
existing generated oracle and fluids fixtures, and verifies that changing
length units preserves result bits at the exact half ratio. Both binary32
and binary64 cover the middle-angle and wide-angle branches, with diameters
ranging from subnormal values to the largest finite value. These regressions
exercise the boundary but cannot distinguish the equivalent mutants.
No production-code defect was found; production code is unchanged.
