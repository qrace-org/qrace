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

//! Bounds how long converting a program takes, whatever it loops over.

use std::cell::Cell;
use std::rc::Rc;

use qrace_control_error::{Detail, ErrorKind, Result};
use qrace_control_qasm::ast::Span;

use super::get_error;

/// The most steps converting a program takes. A step is a statement or a pass of a loop that
/// is converted, a gate that a definition comes to, or a qubit or a value that one of these
/// is on. A program that needs more is refused, so that the time converting takes is bounded.
pub(super) const MAX_WORK: u64 = 10_000_000;

/// The steps taken so far, which the copies of a converter count together.
// `Rc` gives the copies one counter, and `Cell` lets it be changed through a `&` borrow.
#[derive(Debug, Clone, Default)]
pub(super) struct Work(Rc<Cell<u64>>);

impl Work {
    /// Takes `steps` more, for what is at `span`.
    pub(super) fn spend(&self, steps: u64, span: Span) -> Result<()> {
        let taken = self.0.get().saturating_add(steps);
        self.0.set(taken);
        if taken <= MAX_WORK {
            return Ok(());
        }
        let message = format!(
            "converting the program takes more than {MAX_WORK} steps: its loops, subroutines \
             and gates are run too many times"
        );
        let error = get_error(ErrorKind::Unsupported, span, &message);
        Err(error.with_detail(Detail::TooMuchWork { max: MAX_WORK }))
    }
}
