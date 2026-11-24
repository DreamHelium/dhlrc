/*! C-string ownership helpers shared by the dynamic libraries.
 *
 * `common-rs` is an `rlib` linked into each cdylib, so these are plain Rust
 * functions; the library that owns a C symbol forwards to them. That keeps one
 * implementation of "how a Rust `CString` crosses to C and comes back", while
 * the exported names stay where the ABI lives:
 *
 * - `string_free` in `libregion_rs` (used by the Qt frontend and the terminal);
 * - `dhlrc_string_free` in `libdhlrc_core` (used by the Qt frontend);
 * - the plugin crates free their own strings with [`string_free`] internally.
 *
 * Do not rename or move an exported symbol to match this module: the C headers
 * (`src/region.h`, `include/dhlrc_core.h`) are the contract.
 */

use std::ffi::{CString, c_char};
use std::ptr::null_mut;

/// Releases a Rust `CString` that was handed to C as a raw pointer and is no
/// longer used. A null pointer is a no-op.
///
/// # Safety
/// `string` must be null or come from `CString::into_raw` (or a helper in this
/// module), and must not be used after the call.
pub fn string_free(string: *mut c_char) {
    if string.is_null() {
        return;
    }
    drop(unsafe { CString::from_raw(string) });
}

/// Copies `string` into a freshly allocated C string. Returns null when the
/// input contains an interior NUL, so a caller that cannot report an error
/// still gets a safe value. Free the result with [`string_free`].
#[must_use]
pub fn string_to_ptr_fail_to_null(string: &str) -> *mut c_char {
    match CString::new(string) {
        Ok(real_str) => real_str.into_raw(),
        Err(_err) => null_mut(),
    }
}
