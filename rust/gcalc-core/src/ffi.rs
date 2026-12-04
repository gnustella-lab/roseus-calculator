//! Minimal C ABI for embedding the engine from Vala/GTK.
//!
//! The returned strings are heap-allocated with `CString`; the caller must
//! release them with [`gcalc_string_free`]. On error, `gcalc_eval` returns a
//! null pointer and the message is available from [`gcalc_last_error`].

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::parser::Calculator;

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn into_c_string(value: String) -> *mut c_char {
    match CString::new(value) {
        Ok(text) => text.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Evaluate `expression`, returning a newly allocated result string or null.
///
/// # Safety
/// `expression` must be a valid, null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn gcalc_eval(expression: *const c_char) -> *mut c_char {
    LAST_ERROR.with(|slot| *slot.borrow_mut() = None);

    if expression.is_null() {
        return std::ptr::null_mut();
    }

    let input = match CStr::from_ptr(expression).to_str() {
        Ok(text) => text,
        Err(_) => {
            LAST_ERROR.with(|slot| *slot.borrow_mut() = Some("Invalid UTF-8".to_string()));
            return std::ptr::null_mut();
        }
    };

    let mut calculator = Calculator::new();
    match calculator.eval(input) {
        Ok(value) => into_c_string(value.to_string()),
        Err(error) => {
            LAST_ERROR.with(|slot| *slot.borrow_mut() = Some(error.to_string()));
            std::ptr::null_mut()
        }
    }
}

/// Return the last error message for the current thread, or null if none.
#[no_mangle]
pub extern "C" fn gcalc_last_error() -> *mut c_char {
    LAST_ERROR.with(|slot| match slot.borrow().as_ref() {
        Some(message) => into_c_string(message.clone()),
        None => std::ptr::null_mut(),
    })
}

/// Free a string previously returned by this library.
///
/// # Safety
/// `text` must be a pointer returned by `gcalc_eval`/`gcalc_last_error`, or null.
#[no_mangle]
pub unsafe extern "C" fn gcalc_string_free(text: *mut c_char) {
    if !text.is_null() {
        drop(CString::from_raw(text));
    }
}

/// Return the crate version as a static, null-terminated string.
#[no_mangle]
pub extern "C" fn gcalc_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}
