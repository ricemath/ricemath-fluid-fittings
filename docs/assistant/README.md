# Assistant function catalog

`functions.json` describes each public scalar function of `pyrmathfluidfittings`, sorted by name.
The package ships an identical `assistant.json`, readable with
`importlib.resources.files("pyrmathfluidfittings").joinpath("assistant.json").read_text()`.
The catalog names only forms that the Python package exports. A form is not a separate entry.
The library name is `ricemath-fluid-fittings`.

Summaries and search names describe the quantity in everyday language. Search names include the
`FLUIDFITTINGS` spreadsheet spelling. `questions.tsv` holds one question for every function, across
all eight groups. The word search and its weights are those supplied with this task.

Input names and meanings come from `docs/pages/functions.md` and the Python signatures.
Lengths are expressed in metres and pressures in pascals, including where a formula accepts any
consistent unit. The unit `1` means a pure number, including integer selector codes. Valve rating
units include their reference pressure. Output meanings state the velocity basis of K where the
page states one. `source` is the existing bibliography work key, `derivation`, or `definition`;
a book key records the existing citation gap and does not assert that the book was read.

`whole_task` is true for direct pressure, flow and valve conversions that answer a complete
question. Fitting K values and meter correction factors normally feed another calculation.
Withdrawn functions have `whole_task: false`.

Eight public exports are withdrawn (see `docs/WITHDRAWN.md`). They remain in the catalog so that
completeness checks still cover every export. Their outputs describe the error instead of a
numerical quantity. Their example results are objects with `error` and `reason`, checked against
the actual documented error. The checker accepts that error only for a name in
`docs/withdrawn.txt`, and rejects an unexpected return value. No withdrawn numerical value is
calculated or tested. Flow examples use the supported corner-tapped orifice meter.
The notice text comes from the README withdrawal notices.

After a documented API change, build the C library and run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfittings --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfittings --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfittings
```

`--write` refreshes example results and the package copy; normal checks never write them.
Examples are documentation examples, not reference fixtures. The fixture files stay unchanged.
The Rust tests in `tests/assistant.rs` run in the assistant gate step, after the Python library
and fresh wheel environment exist. They check the negative cases, all examples and questions,
and the installed wheel resource with an isolated Python process outside the checkout.
