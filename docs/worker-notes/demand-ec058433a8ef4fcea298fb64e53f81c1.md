# FFIT-ORIFICE-PLATE-ISO-5167-2

Implement the four ISO 5167-2 functions in `src/orifice.rs` from the module-doc method (Reader-Harris/Gallagher in the stated term order, expansibility via `exp_m1`/`ln_1p`, stable pressure-loss and loss-coefficient forms). Input checks use `ratio("d_o", d_o, "d", d)`, then the strict `d_o < d` rule, positive `re_d`/`c`/`kappa`/`p1`/`p2`, `p2 <= p1`, and non-negative `dp`. Prove them with `tests/orifice.rs` replay (routes O, X, P) and the route P properties. Set `spec/orifice.yaml` to `implemented`. Edit no other product file.

- Read AGENTS.md, PLAN.md, the orifice stub and spec, `error`/`float`/`meter`, and the valve/expansion test pattern. The float mirror confirms the operation order the fixture bounds were measured for.
- Next: write `tests/orifice.rs` and the functions, then `cargo test --offline --test orifice` and `tools/gate.sh`.
- Wrote the four functions from the module-doc order and the replay plus route P tests. Running `cargo test --offline --test orifice`.
