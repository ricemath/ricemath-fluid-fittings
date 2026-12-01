# CONICAL-DIFFUSER

Implement `diffuser_conical` from the module doc and `spec/diffuser.yaml`, using `Ratio::one_minus_pow` so `K` is 0 at equal diameters and stays accurate near `b = 1`.

Tests in `tests/diffuser.rs` replay fixture counts f64 219/21/198 and f32 197/21/176, plus route P (exact 0, 180 degrees = 1.005 * sudden expansion, K falls with beta, input names). Set spec status to implemented. No other product files.

Next: write the test and the function, then `cargo test --offline --test diffuser`, then `tools/gate.sh`.

Wrote tests/diffuser.rs, the function in src/diffuser.rs (four branches, one_minus_pow, friction only through 60 degrees) and spec status implemented. `-=` is not on Float; rewrote as `g = g - ...`. `cargo test --test diffuser` passed (6 tests, replay f64 and f32). Next: clippy, then tools/gate.sh.

Clippy clean. `tools/gate.sh` exited 0; last line GATE GREEN (replay, route P, doctest, no_std, thumb target). Done.
