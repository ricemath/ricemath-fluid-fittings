# Worker Notes: FFIT-REFACTORY-16-BASELINE-HARNESS

- Goal: Remove 2 NOLINT exceptions in `excel-xll/tests/harness.c` (lines 107 and 109) without changing behaviour, update `tools/lint/baseline.txt`, and pass `python3 -I tools/lint/check_lints.py` and `tools/gate.sh`.
- Plan:
  1. Inspect `excel-xll/tests/harness.c`, `tools/lint/baseline.txt`, `tools/lint/check_lints.py`, and `tools/gate.sh` C lint / XLL steps.
  2. Remove the NOLINT markers and fix the underlying warnings cleanly.
  3. Update `tools/lint/baseline.txt` to remove/lower the count for `excel-xll/tests/harness.c`.
  4. Run focused C lint & XLL tests, `python3 -I tools/lint/check_lints.py`, and full `tools/gate.sh`.
- Renamed `excel-xll/tests/replay.c` -> `replay.h` and `excel-xll/tests/docs.c` -> `docs.h`, removed both `NOLINT(bugprone-suspicious-include)` markers from `excel-xll/tests/harness.c`, and removed `excel-xll/tests/harness.c 2` from `tools/lint/baseline.txt`.
- Running focused checks (`check_lints.py`, `clang-tidy`, `cppcheck`).
- Focused checks passed: `check_lints.py` (`1 baseline exceptions`), `--self-test`, `clang-tidy`, and `cppcheck` all exited 0.
- Committing changes and running full `nice -n 10 tools/gate.sh`.
