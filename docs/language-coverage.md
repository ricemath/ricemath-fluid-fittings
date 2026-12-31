# Language coverage

Each language package of this library wraps the functions of the C header. A language can lack a
function for a technical reason. This page lists each such function and the reason. A function
that is not here and that a language does not have is in `tools/language_gaps.txt`: it is not
written yet. `tools/check_language_functions.py` compares the header with each language folder
and fails when a function has neither a reason here nor a line in that list.

| language | function | reason |
| --- | --- | --- |
