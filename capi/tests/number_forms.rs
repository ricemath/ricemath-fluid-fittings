//! One call of each `_f32`, `_ratio` and `_i64` form with the example of docs/number-forms.tsv.
//! The tests are in `number_forms/forms.rs`, which `tools/gen_capi.py` writes.
#[rustfmt::skip]
#[path = "number_forms/forms.rs"]
mod forms;
