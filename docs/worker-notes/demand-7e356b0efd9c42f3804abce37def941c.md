Plan: the gate fails because .github/workflows/gate-prerequisites.mjs and gate-setup.sh do not know R, Rscript and testthat.
Add them there, then write r/README.md, add it to check_pages and the Languages lines, run R steps and the gate.
- reproduced: node --test gate-prerequisites.mjs fails. Next: edit test + setup.
- 2026-12-17T05:37:35Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .scratch/gen_ada_doc.py, docs/worker-notes/demand-7e356b0efd9c42f3804abce37def941c.md.
- 2026-12-17T05:39:38Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .scratch/gen_ada_doc.py, README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-7e356b0efd9c42f3804abce37def941c.md.
