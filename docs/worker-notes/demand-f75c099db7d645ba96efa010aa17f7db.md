# Worker notes FFIT-CROSS-1-MUTANTS-3-FLOAT-DIFFUSER

Plan: riscv64 fcvt.s.d canonicalizes NaN (drops payload), so a hardware `as f32` narrowing of a NaN loses payload bits. Find f32 from_f64 in src/float.rs and make the NaN path assemble bits by hand. Add regression test, run gate.
- cause: test widens with hardware f64::from; RISC-V fcvt.d.s returns canonical NaN, so payload lost before the (software) narrowing. Fix: bit-exact NaN widening in Float::to_f64 for f32 + test uses it.
- focused test passes on host and riscv64gc under qemu; running full riscv suite and gate
- 2026-12-08T02:21:48Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:22:49Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:23:49Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:24:50Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:25:50Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:26:51Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:27:51Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:28:51Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:29:52Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:30:52Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:31:52Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- 2026-12-08T02:32:53Z launcher: no commit for 60 s; 785 s elapsed. Files changed so far: docs/worker-notes/demand-f75c099db7d645ba96efa010aa17f7db.md, src/float.rs, tests/mutants_3_float_diffuser.rs.
- full riscv64gc suite: 0 failures; tools/gate.sh: GATE GREEN. Done.
