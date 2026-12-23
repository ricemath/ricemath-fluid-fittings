//! The optional uncertainty note interface of the C library.
//!
//! The measured types are plain C structs in
//! `include/ricemath_fluid_fittings_uncertain.h`. Only the text function needs
//! code. It lives here, not in `lib.rs`, so the plain header stays unchanged.

use core::ffi::c_char;

/// The text of a note, as a static C string. Only the kind (`note & 255`) selects the text.
///
/// 0 is no issue, 1 `near_limit`, 2 unavailable; any other kind is unknown.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluid_fittings_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"no issue".as_ptr();
    }
    match note & 255 {
        1 => c"near_limit: an input is near the edge of the validated range",
        2 => c"unavailable: the value and std_dev are NaN",
        _ => c"unknown note",
    }
    .as_ptr()
}
