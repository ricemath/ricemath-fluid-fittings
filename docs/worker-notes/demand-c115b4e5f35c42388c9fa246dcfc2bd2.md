# ENTRANCES-AND-EXIT

Implement the six entrance and exit loss coefficients in `src/entrance.rs` from the module-doc method (design point G7), with replay and route P tests in `tests/entrance.rs`, and set `spec/entrance.yaml` to `implemented`.

The seed already holds the signatures, input rules, fixture rows and the replay helper. No other file changes. Constants go through `T::from_f64`; transcendental calls go through the `Float` trait so the bits match the float mirror.

Next: write `tests/entrance.rs` (replay counts and route P), then the functions, then `tools/gate.sh`.
