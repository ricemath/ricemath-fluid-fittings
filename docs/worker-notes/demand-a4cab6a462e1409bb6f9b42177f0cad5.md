Plan: fix MSRV 1.85 breakage (wasm/src/lib.rs:55 first), add gate step running cargo check with RUSTUP_TOOLCHAIN=1.85.0, CHANGELOG note.
Read AGENTS.md, gate.sh, wasm lib.rs line 55; check toolchain availability.
- wasm/src/lib.rs fixed (PhantomData lane arg); 1.85.0 cargo check passes. Next: gate step.
- gate MSRV step added before cargo test
- 2026-12-27T01:09:42Z launcher: no commit for 78 s; 139 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:10:46Z launcher: no commit for 60 s; 203 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:11:47Z launcher: no commit for 60 s; 265 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:12:48Z launcher: no commit for 60 s; 325 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:13:54Z launcher: no commit for 64 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:15:03Z launcher: no commit for 62 s; 460 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:16:07Z launcher: no commit for 62 s; 524 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:17:08Z launcher: no commit for 60 s; 585 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:18:08Z launcher: no commit for 60 s; 646 s elapsed. Files changed so far: docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- CHANGELOG line added; gate running in background (log /tmp/gate-msrv.log)
- 2026-12-27T01:19:40Z launcher: no commit for 60 s; 737 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:20:46Z launcher: no commit for 63 s; 803 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:21:48Z launcher: no commit for 60 s; 866 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:22:49Z launcher: no commit for 60 s; 927 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:23:50Z launcher: no commit for 60 s; 987 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
- 2026-12-27T01:24:59Z launcher: no commit for 67 s; 1056 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-a4cab6a462e1409bb6f9b42177f0cad5.md, tools/gate.sh, wasm/src/lib.rs.
