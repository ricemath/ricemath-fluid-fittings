Plan: the Fortran binding exists. Fix the bloat finding (690 > 400 lines): drop this task's two stray
.scratch files and make fortran/README.md shorter without losing required content. Then run the gate.
- 1: read history, gate.sh; earlier gfortran setup-provider fix is in place.
- 2: shortened README, removed .scratch files, committed; check_pages ok; C library release build ok.
- 3: tools/gate.sh, fpm run and fpm test were refused (need approval); not retried. Gate NOT verified here.
