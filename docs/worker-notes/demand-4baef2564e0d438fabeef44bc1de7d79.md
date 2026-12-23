This attempt fixes the reported static analysis findings in the uncertainty scope generator.
Read repository scope and provenance rules before editing; preserve generated results and library behavior.
Use the existing generator and Rust acceptance tests, then run the declared project gate.
Reproduced all reported findings; fixed collection syntax and scoped precision. Direct mpmath type exports are dynamic, so a small arithmetic protocol describes the operations without a lint suppression. Focused Rust acceptance tests passed (3 tests, 0.31 s); checking regeneration and static analysis next.
Replaced the extra protocol with SupportsFloat inputs normalized by mpmath, avoiding new functions and private type imports. Static checks and byte-for-byte regeneration are being rerun before the full gate.
All reported analyzers now pass with no new functions; regenerated scope documentation is byte-for-byte unchanged. The full declared gate is running, and the page check is being verified explicitly.
