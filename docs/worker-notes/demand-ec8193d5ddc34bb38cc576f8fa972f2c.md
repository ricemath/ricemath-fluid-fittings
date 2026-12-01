Task FFIT-FN-DOCS-2: add # Usage / # Errors / # Examples / # See also rustdoc to 14 fns in nozzle.rs, orifice.rs, valve.rs.
Docs only; no signature, behaviour or test change. Doctests use crate-root imports; values from existing doctests/code/spec.
- min 1: read the three modules; next: read specs and PLAN.md, then edit.
- min 2: edited all 14 doc blocks; new expansibility and loss doctests compare with the textbook formula (no typed values).
- The three specs state no f32 limits, so no f32 advice was added.
- Done: nice -n 10 tools/gate.sh ended GATE GREEN (36 doctests, cargo doc with -D warnings).
