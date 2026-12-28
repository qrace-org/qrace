// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Schedules inside a schedule: one played as an operation, stepped, looped or played on a
//! condition.

use std::ffi::c_char;

use rfqontrol::schedule::{
    ConditionalOperation, LoopOperation, LoopStrategy, Operation, PulseOperation, TriggerOperator,
};
use rfqontrol::{Error, ErrorKind};

use super::{RfqOperation, get_invalid, get_strings, get_variant, make};
use crate::documents::{RfqSchedule, get};
use crate::error::RfqStatus;

/// Makes a schedule an operation of another, done as one. It is copied.
///
/// # Safety
///
/// `schedule` must be a handle of a schedule, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_schedule(
    schedule: *const RfqSchedule,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(get(schedule, "schedule")?.0.clone().into())
        })
    }
}

/// Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
/// is given in the first pass, and `step` more in each pass after it. The parameter is the
/// amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
/// `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
/// copied.
///
/// # Safety
///
/// `operation` must be a handle of an operation, and `stepped` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_stepped(
    operation: *const RfqOperation,
    step: f64,
    stepped: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(stepped, || {
            let Operation::Pulse(pulse) = &get(operation, "operation")?.0 else {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "a pulse operation steps, not a gate or a schedule",
                ));
            };
            Ok(PulseOperation::SteppedOperation {
                step,
                operation: Box::new(pulse.clone()),
            }
            .into())
        })
    }
}

/// Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
/// an `RfqLoopStrategy`, says. The body is copied.
///
/// # Safety
///
/// `body` must be a handle of an operation, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_loop(
    body: *const RfqOperation,
    repetitions: u32,
    strategy: u32,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    let strategies = [LoopStrategy::Realtime, LoopStrategy::Unrolled];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let body = get(body, "body")?.0.clone();
            Ok(LoopOperation {
                body: Box::new(body),
                repetitions,
                strategy: get_variant(strategy, "strategy", &strategies)?,
            }
            .into())
        })
    }
}

/// Makes an operation that does `body` only if the measurements with the `labels`, one at least,
/// came to 1 as `operator`, an `RfqTriggerOperator`, says: with one label, if its last
/// measurement came to 1. The body is copied.
///
/// # Safety
///
/// `body` must be a handle of an operation, `labels` point to `label_count` zero-terminated
/// strings, and `operation` point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_conditional(
    body: *const RfqOperation,
    labels: *const *const c_char,
    label_count: usize,
    operator: u32,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    use TriggerOperator::*;
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let body = get(body, "body")?.0.clone();
            let labels = get_strings(labels, label_count, "labels")?;
            if labels.is_empty() {
                return Err(get_invalid(
                    "a conditional operation is on one label at least".to_owned(),
                ));
            }
            let operators = [Or, Nor, And, Nand, Xor, Xnor];
            let operator = get_variant(operator, "operator", &operators)?.unwrap_or_default();
            Ok(ConditionalOperation::on(body, &labels, operator).into())
        })
    }
}
