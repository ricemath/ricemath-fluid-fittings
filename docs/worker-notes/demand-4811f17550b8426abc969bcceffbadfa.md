Repair the two reported Pyright errors in the assistant checker.
Preserve checker behavior and the supplied validation requirements.
Run focused assistant checks and relevant Python lint/type checks; the full gate is reserved for the factory.
Changed dynamic record and error attribute access to checked local values; malformed withdrawn errors still raise. Running focused checks next.
Focused Rust assistant suite passed all 3 tests, including installed wheel resource equality. Ruff and Pyright pass with no exceptions. Full gate left to factory as instructed; repair complete.
