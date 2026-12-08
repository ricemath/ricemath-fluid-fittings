# FFIT-MUTANTS-7-FLOAT
- Plan: kill or prove equivalent the 4 `^`->`|` mutants in src/float.rs (f32_from_f64, f64_from_f32); write docs/mutants/7-float.md.
- Why: tests-only row; read the code first, then run cargo-mutants.
- Read float.rs: all 4 operands look bit-disjoint (equivalent). First mutants run failed: target/ missing; made it, rerunning.
- 2026-12-08T21:14:08Z launcher: no commit for 61 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-fd23e9ebb6b54eff9bcd64cb92fbeaea.md.
- 2026-12-08T21:15:10Z launcher: no commit for 60 s; 185 s elapsed. Files changed so far: docs/worker-notes/demand-fd23e9ebb6b54eff9bcd64cb92fbeaea.md.
- 2026-12-08T21:16:13Z launcher: no commit for 60 s; 247 s elapsed. Files changed so far: docs/worker-notes/demand-fd23e9ebb6b54eff9bcd64cb92fbeaea.md.
- Mutants rerun: 4 MISSED, all equivalent; doc written, no test file. Found src/ mutations leaked by MUTANTS-6 (not fixed: tests-only). Next: gate.
- 2026-12-08T21:17:48Z launcher: no commit for 60 s; 343 s elapsed. Files changed so far: docs/mutants/7-float.md, docs/worker-notes/demand-fd23e9ebb6b54eff9bcd64cb92fbeaea.md.
- 2026-12-08T21:18:50Z launcher: no commit for 60 s; 405 s elapsed. Files changed so far: docs/mutants/7-float.md, docs/worker-notes/demand-fd23e9ebb6b54eff9bcd64cb92fbeaea.md.
