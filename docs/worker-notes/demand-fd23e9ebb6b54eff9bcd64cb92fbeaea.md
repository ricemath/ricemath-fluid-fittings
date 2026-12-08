# FFIT-MUTANTS-7-FLOAT
- Plan: kill or prove equivalent the 4 `^`->`|` mutants in src/float.rs (f32_from_f64, f64_from_f32); write docs/mutants/7-float.md.
- Why: tests-only row; read the code first, then run cargo-mutants.
- Read float.rs: all 4 operands look bit-disjoint (equivalent). First mutants run failed: target/ missing; made it, rerunning.
