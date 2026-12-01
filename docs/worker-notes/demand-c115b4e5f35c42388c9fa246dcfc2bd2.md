# ENTRANCES-AND-EXIT

Implement the six entrance and exit loss coefficients in `src/entrance.rs` from the module-doc method (design point G7), with replay and route P tests in `tests/entrance.rs`, and set `spec/entrance.yaml` to `implemented`.

The seed already holds the signatures, input rules, fixture rows and the replay helper. No other file changes. Constants go through `T::from_f64`; transcendental calls go through the `Float` trait so the bits match the float mirror.

Next: write `tests/entrance.rs` (replay counts and route P), then the functions, then `tools/gate.sh`.

Wrote the test plan from the module doc and the fixture counts. Implementing the six functions with the stated operation order (`r > 1`, `r > 0.05`, `powf` at `x = 0`).

Functions and `tests/entrance.rs` are on disk. Next: rustfmt, then `cargo test --offline --test entrance`.

`cargo test --offline --test entrance`: 10 passed (replay f64 and f32 and the route P checks). Next: clippy, then `tools/gate.sh`.
- 2026-12-01T06:57:47Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/worker-notes/demand-c115b4e5f35c42388c9fa246dcfc2bd2.md.
- 2026-12-01T06:58:47Z launcher: no commit for 60 s; 480 s elapsed. Files changed so far: docs/worker-notes/demand-c115b4e5f35c42388c9fa246dcfc2bd2.md.
- 2026-12-01T06:59:47Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: docs/worker-notes/demand-c115b4e5f35c42388c9fa246dcfc2bd2.md.
- 2026-12-01T07:03:47Z launcher: no commit for 60 s; 781 s elapsed. Files changed so far: docs/worker-notes/demand-c115b4e5f35c42388c9fa246dcfc2bd2.md, spec/entrance.yaml, src/entrance.rs, tests/entrance.rs.
- 2026-12-01T07:04:48Z launcher: no commit for 60 s; 842 s elapsed. Files changed so far: docs/worker-notes/demand-c115b4e5f35c42388c9fa246dcfc2bd2.md, spec/entrance.yaml, src/entrance.rs, tests/entrance.rs.
