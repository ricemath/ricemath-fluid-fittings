Plan: list C header _u funcs, compare with ada/uncertain, implement first half of missing.
- read C header/rust; missing 15, doing first 8: kv_to_k,k_to_cv,cv_to_k,entrance_rounded/angled/beveled/beveled_orifice/distance. Seam fns need seam logic in Ada. Next: edit uncertain.ads/adb
- wrote 8 overloads + Run_Seam in ada/src uncertain; next: build, tests
- tests written in ada/tests/uncertain_tests.adb; building
- all 17 AUnit tests pass; CHANGELOG done. Remaining 7: contraction x4, diffuser x3
