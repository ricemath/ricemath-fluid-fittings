I will pin the existing plain API signatures and result bits without changing library code.
I will inventory public functions and uncertainty seams from the permitted repository sources.
I will add a dependency-free scalar benchmark and record its method and measurements.
Focused Rust tests and the declared project gate will verify the change.
- 2026-12-23T09:50:43Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4baef2564e0d438fabeef44bc1de7d79.md.
Read the plan and provenance; found 38 scalar functions and the existing C header spelling. Compatibility data will be generated from test stdout, independently of accuracy fixtures.
Added the failing compatibility and inventory tests first; generating data now. Tests mutate each observed signature/bit pin in memory to prove changed and missing entries fail with the function name.
- 2026-12-23T09:53:18Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: benches/plain_calls.rs, docs/worker-notes/demand-4baef2564e0d438fabeef44bc1de7d79.md, tests/plain_api_unchanged.rs, tools/oracle/gen_plain_api.py.
The scope generator now documents numeric domains and calculates entrance, diffuser, orifice and endpoint seams at 50 digits. Found an equal-diameter boundary jump in contraction_beveled; it is documented without changing behavior.
Generated 50-digit seam probes and recorded release benchmark medians. Focused tests now run against generated data; lint fixes and full gate execution are next.
Focused Rust tests pass in 0.27 seconds; clippy passes. First full gate reached Python lint and found missing annotations in the new generator; fixed those without lint exceptions and will rerun.
The full gate now passes Rust, Python and C lint and is running workspace tests. Added explicit numeric flow/pressure seam probes for all tap choices, with implicit derivatives for mass_flow.
Workspace tests and all 45 doctests passed in the gate. It has advanced to no_std tests. Added Float helper observations so the compatibility baseline covers those public scalar methods too.
Added a coverage assertion requiring three normal observations per precision for every pinned scalar signature, including Float helpers. Existing accuracy fixtures remain untouched and their manifest check passes.
Reviewed checked domains against the source helpers and corrected the documented expansibility upper limit for flow inputs. No_std and benchmark-document checks passed; gate is progressing through SIMD checks.
Regeneration is byte-for-byte reproducible. The final baseline contains 441 pins: 56 Rust signatures, 79 C declarations and 306 result observations. Focused tests and clippy pass; ARM64 gate checks are running.
The gate passed C tests but Go staticcheck could not write its default cache outside the sandbox. Rerunning the unchanged gate with XDG_CACHE_HOME under target/cache; no checks are disabled.
- 2026-12-23T10:00:33Z launcher: no commit for 60 s; 679 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, benches/plain_calls.rs, docs/benchmarks.md, docs/uncertainty-scope.md, docs/worker-notes/demand-4baef2564e0d438fabeef44bc1de7d79.md, tests/data/plain_api.txt, tests/plain_api_unchanged.rs, tools/gate.sh, tools/oracle/gen_plain_api.py, tools/oracle/gen_uncertainty_scope.py.
The gate rerun uses a writable local cache and is progressing through the existing checks. No further implementation changes are pending.
The final-tree gate rerun has passed workspace/no_std tests and continues through cross-platform and binding checks. The 441-pin compatibility baseline and generated inventory remain unchanged.
Writable-cache rerun passed Go staticcheck and golangci-lint with zero issues. The gate is now running race and binding checks.
Go race tests and all cross builds passed; Java confirms coverage of all 79 header functions. Continuing the gate through the remaining bindings.
Python binding package tests pin the root manifest and rejected the optional repository-test package exclusion. Removed that unnecessary Cargo.toml edit; no dependencies or manifest changes remain. Rerunning the gate with the writable cache.
- 2026-12-23T10:06:08Z launcher: no commit for 60 s; 1015 s elapsed. Files changed so far: CHANGELOG.md, benches/plain_calls.rs, docs/benchmarks.md, docs/uncertainty-scope.md, docs/worker-notes/demand-4baef2564e0d438fabeef44bc1de7d79.md, tests/data/plain_api.txt, tests/plain_api_unchanged.rs, tools/gate.sh, tools/oracle/gen_plain_api.py, tools/oracle/gen_uncertainty_scope.py.
- 2026-12-23T10:07:09Z launcher: no commit for 60 s; 1076 s elapsed. Files changed so far: CHANGELOG.md, benches/plain_calls.rs, docs/benchmarks.md, docs/uncertainty-scope.md, docs/worker-notes/demand-4baef2564e0d438fabeef44bc1de7d79.md, tests/data/plain_api.txt, tests/plain_api_unchanged.rs, tools/gate.sh, tools/oracle/gen_plain_api.py, tools/oracle/gen_uncertainty_scope.py.
The optional manifest edit is removed. The full gate rerun has passed lint and Rust/no_std checks and is advancing to binding verification.
The gate rerun passed Go and Java and advanced through Ada/SPARK. No additional change-related failures have appeared.
Python package tests passed after restoring the manifest; the gate built the wheel and is checking fresh installation and result replay. Implementation and generated outputs remain stable.
Python wheel/install checks completed and Perl passed 1178 tests. The gate is continuing through the remaining language wrappers.
Excel passed all 41 tests and 3112 f64 replays. The gate has reached the Windows XLL cross build.
Finished: XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh exited 0 and ended with GATE GREEN. Focused compatibility tests passed in 0.32 s; generators reproduce the inventory, and no library source or accuracy fixture changed.
