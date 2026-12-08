# Worker notes FFIT-CROSS-1-MUTANTS-3-FLOAT-DIFFUSER

Plan: riscv64 fcvt.s.d canonicalizes NaN (drops payload), so a hardware `as f32` narrowing of a NaN loses payload bits. Find f32 from_f64 in src/float.rs and make the NaN path assemble bits by hand. Add regression test, run gate.
- cause: test widens with hardware f64::from; RISC-V fcvt.d.s returns canonical NaN, so payload lost before the (software) narrowing. Fix: bit-exact NaN widening in Float::to_f64 for f32 + test uses it.
- focused test passes on host and riscv64gc under qemu; running full riscv suite and gate
