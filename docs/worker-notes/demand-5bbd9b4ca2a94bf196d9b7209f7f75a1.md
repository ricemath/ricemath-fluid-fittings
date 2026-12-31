I will resolve the retained Excel parser finding in the existing all-language lint implementation.
I will inspect the repository rules and relevant lint configuration before changing it.
I will verify the change with focused Rust tests and tools/lint.sh --all; the full gate is prohibited in this session.
The Excel ESLint program includes source and tests but omits examples, while the lint script checks the whole Excel folder. I am reproducing that mismatch before expanding program coverage.
Reproduced the exact examples/example.ts parser error. Expanded the existing ESLint program to cover all Excel TypeScript files, retained strict rules, and started all-language lint plus the four script tests.
