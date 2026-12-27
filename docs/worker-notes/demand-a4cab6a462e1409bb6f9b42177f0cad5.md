Plan: fix MSRV 1.85 breakage (wasm/src/lib.rs:55 first), add gate step running cargo check with RUSTUP_TOOLCHAIN=1.85.0, CHANGELOG note.
Read AGENTS.md, gate.sh, wasm lib.rs line 55; check toolchain availability.
- wasm/src/lib.rs fixed (PhantomData lane arg); 1.85.0 cargo check passes. Next: gate step.
- gate MSRV step added before cargo test
