I will inspect the two reported C API survivors and the copy_text timeout.
I will add focused Rust tests and document equivalent mutations within the authorized paths.
I will validate mutations manually if cargo-mutants is unavailable, then run the repository gate.
The survivors target the no_std call path and VERSION_LEN; cargo-mutants 27.1.0 is available and the initial run uses two jobs to obey the repository CPU limit.
Added f32/f64 C caller tests for success, boundary errors, overflow and null pointers, plus private storage-bound and short-buffer tests; focused validation is running.
Default-feature focused tests pass. A host no_std cargo test cannot build the static/shared C artifacts without a panic handler; next validate the no_std rlib and link the same integration tests directly.
