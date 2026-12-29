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

//! The errors a program is refused with, each with where in the program it is.

use qrace_control_error::{Error, ErrorKind, Position};
use qrace_control_qasm::ast::Span;

/// The place of what was built, and not read from a text.
pub(crate) const NOWHERE: Span = Span {
    start_line: 0,
    start_column: 0,
    end_line: 0,
    end_column: 0,
};

/// An error for what a program may not say.
pub(crate) fn get_invalid(span: Span, message: impl Into<String>) -> Error {
    get_error(ErrorKind::InvalidInput, span, message)
}

/// An error for what a program may say and is not evaluated yet.
pub(crate) fn get_unsupported(span: Span, message: impl Into<String>) -> Error {
    get_error(ErrorKind::Unsupported, span, message)
}

fn get_error(kind: ErrorKind, span: Span, message: impl Into<String>) -> Error {
    if span == NOWHERE {
        return Error::new(kind, message);
    }
    let position = Position {
        line: span.start_line,
        column: span.start_column + 1,
    };
    Error::at(kind, position, message)
}
