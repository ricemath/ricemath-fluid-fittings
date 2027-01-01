# Language coverage

Each language package of this library wraps the functions of the C header. A language can lack a
function for a technical reason. This page lists each such function and the reason. A function
that is not here and that a language does not have is in `tools/language_gaps.txt`: it is not
written yet. `tools/check_language_functions.py` compares the header with each language folder
and fails when a function has neither a reason here nor a line in that list.

| language | function | reason |
| --- | --- | --- |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | cv_to_kv_ratio | withdrawn functions cannot receive new forms |
| wasm | cv_to_kv_i64 | withdrawn functions cannot receive new forms |
| wasm | kv_to_cv_ratio | withdrawn functions cannot receive new forms |
| wasm | kv_to_cv_i64 | withdrawn functions cannot receive new forms |
| wasm | k_to_kv_ratio | withdrawn functions cannot receive new forms |
| wasm | k_to_kv_i64 | withdrawn functions cannot receive new forms |
| wasm | kv_to_k_ratio | withdrawn functions cannot receive new forms |
| wasm | kv_to_k_i64 | withdrawn functions cannot receive new forms |
| wasm | isa_1932_nozzle_coefficient_ratio | withdrawn functions cannot receive new forms |
| wasm | isa_1932_nozzle_coefficient_i64 | withdrawn functions cannot receive new forms |
| wasm | long_radius_nozzle_coefficient_ratio | withdrawn functions cannot receive new forms |
| wasm | long_radius_nozzle_coefficient_i64 | withdrawn functions cannot receive new forms |
| wasm | venturi_nozzle_coefficient_ratio | withdrawn functions cannot receive new forms |
| wasm | venturi_nozzle_coefficient_i64 | withdrawn functions cannot receive new forms |
| wasm | orifice_quarter_circle_coefficient_ratio | withdrawn functions cannot receive new forms |
| wasm | orifice_quarter_circle_coefficient_i64 | withdrawn functions cannot receive new forms |
