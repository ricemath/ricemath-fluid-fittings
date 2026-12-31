I will resolve the retained Excel parser finding in the existing all-language lint implementation.
I will inspect the repository rules and relevant lint configuration before changing it.
I will verify the change with focused Rust tests and tools/lint.sh --all; the full gate is prohibited in this session.
The Excel ESLint program includes source and tests but omits examples, while the lint script checks the whole Excel folder. I am reproducing that mismatch before expanding program coverage.
Reproduced the exact examples/example.ts parser error. Expanded the existing ESLint program to cover all Excel TypeScript files, retained strict rules, and started all-language lint plus the four script tests.
All four lint-script tests passed, also with an empty HOME and PATH=/usr/bin:/bin. Prettier accepted the configuration; the all-language run is still active, and I am checking Excel separately as well.
The focused script tests finish in under one second and the diff has no whitespace errors. Waiting for the real all-language lint and Excel lint processes to finish before recording final evidence.
The separate Excel lint now exits 0, confirming the retained parser error is resolved. The all-language run has completed C, wasm, Go, Ada and R so far without findings.
Finished: tools/lint.sh --all exited 0 for all 12 languages, including Excel. All four script tests passed normally and with empty HOME/PATH=/usr/bin:/bin; Prettier and git diff --check passed. The full gate remains for the factory, as explicitly required by this session.
