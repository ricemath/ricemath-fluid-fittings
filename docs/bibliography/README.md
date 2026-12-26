# Bibliography register

Every public function shows where its method comes from and how it works inside. The statement must be
true, so a gap stays visible until it is closed. `tools/bibliography.py` checks and writes (standard
library only); `tools/gate.sh` runs `--check`.

## Files

- `works.toml`: one table for each work, keyed by first author and year (`[brent1973]`). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the
  publication data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`),
  `refs` (a list of `work`, `locator`, `read`, `via`, `role`) and `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`,
    `_into` or typed form; `of` names the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps of the code, the valid range and errors, and the derivation or
  the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.
- `docs/withdrawn.txt` lists closed functions: kind definition, note "withdrawn", no equation, not in the
  gap list.

A function is complete when it is definition or derived with a full derivation in its section, or has one
ref with a locator and `read` direct or via, or is same-as a complete function. Fitted coefficients cannot
be derived.

## Generated files

`--write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's
rustdoc, a Sources line for each function in `docs/pages/functions.md` and one line of `README.md`.
`--check` fails, with the name and what to write, when an entry is missing, a complete function is in the
gap list, a gap name is not in `first-gaps.txt`, a name is not in `src/`, a ref names no work, `via` or a
heading is missing, a direct or via ref has no locator, a spec citation says more than the register, or a
written file differs from what `--write` gives. Tests are in `tests/bibliography.rs`.
