// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Status codes, and the last failure of each thread.

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use qrace_sdk::{Error, ErrorKind, Result};

/// What the message of a fault of the library starts with, as that of another starts with its
/// kind.
const INTERNAL_LABEL: &str = "internal error";
const PANIC_REASON: &str = "qrace panicked; please report this";
/// What a thread with no last error reads as its message.
const NO_MESSAGE: &CStr = c"";

thread_local! {
    /// Each thread has one of its own, so that a failure is read by the thread that made the
    /// call, whatever other threads do meanwhile.
    ///
    /// It is reached with `try_with`: a thread that is ending may have freed it already, and
    /// `with` would then panic.
    static LAST_ERROR: RefCell<LastError> = RefCell::new(LastError::new());
}

/// What a call came to. Anything but `QRACE_OK` is a failure.
///
/// The numbers are those of qrace-control's `QraceControlStatus`, which has more of them: qrace has no
/// instrument to fail.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceStatus {
    QRACE_OK = 0,
    /// A server could not be reached, or the connection broke.
    QRACE_CONNECTION_ERROR = 1,
    /// A server did not answer in time.
    QRACE_TIMEOUT = 2,
    /// A server or a quantum computer reported a failure of its own, such as a job that failed.
    QRACE_BACKEND_ERROR = 4,
    /// What is asked is not supported: a statement that is not simulated yet, or a circuit of
    /// more qubits than fit in memory.
    QRACE_UNSUPPORTED = 5,
    /// The caller passed a value that cannot be used.
    QRACE_INVALID_INPUT = 6,
    /// A fault in qrace itself.
    QRACE_INTERNAL_ERROR = 7,
}

/// The message of the last failure on the calling thread, or an empty string if it has had
/// none: the kind of the failure, its line and column if it is in a program, and what is wrong.
///
/// The library owns the string: do not free it. It is valid until the next call of the calling
/// thread that fails. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_last_error_message() -> *const c_char {
    let message = LAST_ERROR.try_with(|last| last.borrow().message.as_ptr());
    message.unwrap_or(NO_MESSAGE.as_ptr())
}

/// The line of the program that the last failure on the calling thread is in, from 1, or 0 if
/// the failure is not at a place in a program.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_last_error_line() -> u32 {
    let line = LAST_ERROR.try_with(|last| last.borrow().line);
    line.unwrap_or(0)
}

/// The column of the program that the last failure on the calling thread is at, from 1 and in
/// characters, or 0 as `qrace_last_error_line` is.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_last_error_column() -> u32 {
    let column = LAST_ERROR.try_with(|last| last.borrow().column);
    column.unwrap_or(0)
}

/// Runs what a function of the ABI does, and gives its status. A failure becomes the last
/// error of the thread.
pub(crate) fn run(action: impl FnOnce() -> Result<()>) -> QraceStatus {
    // A panic that went on into C would be undefined behaviour, so it is caught here.
    // `AssertUnwindSafe` accepts that a handle the action was changing may be left half
    // changed: the caller is told so by `QRACE_INTERNAL_ERROR`.
    let (status, failure) = match catch_unwind(AssertUnwindSafe(action)) {
        Ok(Ok(())) => return QraceStatus::QRACE_OK,
        Ok(Err(error)) => (get_status(error.kind), LastError::from_error(&error)),
        Err(_) => (QraceStatus::QRACE_INTERNAL_ERROR, LastError::from_panic()),
    };
    // A thread that is ending keeps no last error: the status is all it is told.
    let _ = LAST_ERROR.try_with(|last| last.replace(failure));
    status
}

/// The last failure of a thread, as C reads it.
struct LastError {
    message: CString,
    /// The line and the column of a program the failure is at, or zeros if it is at none.
    line: u32,
    column: u32,
}

impl LastError {
    /// What a thread reads before a call of its own has failed.
    fn new() -> Self {
        Self {
            message: NO_MESSAGE.to_owned(),
            line: 0,
            column: 0,
        }
    }

    /// An error as C reads it.
    fn from_error(error: &Error) -> Self {
        let (line, column) = match error.position {
            Some(position) => (position.line, position.column),
            None => (0, 0),
        };
        let message = match get_status(error.kind) {
            QraceStatus::QRACE_INTERNAL_ERROR => get_fault_message(&error.message),
            _ => error.to_string(),
        };
        Self {
            message: get_message(&message),
            line,
            column,
        }
    }

    /// What a caught panic is told as.
    fn from_panic() -> Self {
        Self {
            message: get_message(&get_fault_message(PANIC_REASON)),
            line: 0,
            column: 0,
        }
    }
}

/// The error of an argument that is null and may not be.
pub(crate) fn get_null_error(name: &str) -> Error {
    get_invalid(format!("'{name}' is null"))
}

/// The error of a value that cannot be used.
pub(crate) fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

/// A fault of the library, which its caller is told as `QRACE_INTERNAL_ERROR`.
///
/// qrace-control's error has no kind for one, so it is of a kind qrace gives for nothing
/// else.
pub(crate) fn get_internal_error(message: &str) -> Error {
    Error::new(ErrorKind::Protocol, message)
}

/// The status a kind of error is told as.
fn get_status(kind: ErrorKind) -> QraceStatus {
    match kind {
        ErrorKind::Connection => QraceStatus::QRACE_CONNECTION_ERROR,
        ErrorKind::Timeout => QraceStatus::QRACE_TIMEOUT,
        // What qrace-control calls an instrument is a server or a quantum computer here.
        ErrorKind::Instrument => QraceStatus::QRACE_BACKEND_ERROR,
        ErrorKind::Unsupported => QraceStatus::QRACE_UNSUPPORTED,
        ErrorKind::InvalidInput => QraceStatus::QRACE_INVALID_INPUT,
        // The kind `get_internal_error` gives.
        ErrorKind::Protocol => QraceStatus::QRACE_INTERNAL_ERROR,
        // A kind this library does not know is reported as internal too: qrace-control may add one.
        _ => QraceStatus::QRACE_INTERNAL_ERROR,
    }
}

/// The message of a fault of the library.
fn get_fault_message(reason: &str) -> String {
    format!("{INTERNAL_LABEL}: {reason}")
}

/// C reads text up to its first zero byte, so a message is written without any.
fn get_message(message: &str) -> CString {
    CString::new(message.replace('\0', " ")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use qrace_sdk::Position;

    use super::*;

    fn get_last_message() -> String {
        // SAFETY: the message is zero-terminated, and valid until this thread next fails.
        let message = unsafe { CStr::from_ptr(qrace_last_error_message()) };
        message.to_str().unwrap().to_owned()
    }

    #[test]
    fn a_panic_is_an_internal_error_at_no_place() {
        let position = Position { line: 3, column: 4 };
        run(|| Err(Error::at(ErrorKind::InvalidInput, position, "refused")));

        let status = run(|| panic!("a fault of the library"));

        assert_eq!(status, QraceStatus::QRACE_INTERNAL_ERROR);
        let expected = "internal error: qrace panicked; please report this";
        assert_eq!(get_last_message(), expected);
        assert_eq!((qrace_last_error_line(), qrace_last_error_column()), (0, 0));
    }
}
