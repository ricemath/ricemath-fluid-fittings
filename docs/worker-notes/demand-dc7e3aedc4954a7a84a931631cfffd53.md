Implement the C archive release workflow within the assigned file set.
Read the repository plan, provenance, gate, C API, and workflow conventions first.
Start with Rust checks that fail before the workflow exists, including unsafe release and pin mutations.
Document archives and checksum verification, then run focused checks and the full offline gate.
Read gate and existing workflows: gate rejects macos-14, so use macos-15 for both macOS targets; preserve all five requested target triples. Existing workspace tests cover capi integration tests.
Initial Rust contract tests failed as required: absent workflow and missing archive docs. Added workflow with all five targets, offline builds after dependency preparation, staged-library smoke checks, deterministic archive metadata, version validation, and checksums. Added archive documentation; running focused checks next.
Focused checks pass, including mutations that remove action pins or permit manual releases. Clippy found two unwraps in test helpers; replaced them with Result propagation and a default. Corrected Apple clang architecture spelling and set a relocatable macOS library install name. Restarting the complete gate.
Workflow YAML parses successfully. Strengthened Rust checks to require exactly the five build matrix entries, checksum generation, root/C-API/tag version equality, and exactly five expected archives before release. Full gate has passed workflow and documentation checks and Clippy; continuing through language binding checks.
Local staged static/shared C smoke checks each passed 100 checks. Archive execution exposed that Unix may only provide python3; workflow now selects python3 on Unix and python on Windows. Retrying actual tar/ZIP packing and metadata reproducibility checks.
