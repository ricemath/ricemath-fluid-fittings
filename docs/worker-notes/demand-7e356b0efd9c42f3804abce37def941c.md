Plan: the gate fails because .github/workflows/gate-prerequisites.mjs and gate-setup.sh do not know R, Rscript and testthat.
Add them there, then write r/README.md, add it to check_pages and the Languages lines, run R steps and the gate.
- reproduced: node --test gate-prerequisites.mjs fails. Next: edit test + setup.
