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

//! Lengths of time: how a program writes them, and `delay`.

use qrace_control::Result;
use qrace_control::qasm::ast::{Expression, Operand, Span, TimeUnit};

use crate::evaluator::errors::get_invalid;
use crate::evaluator::evaluate::{Evaluator, refuse};
use crate::evaluator::evaluation::Instruction;
use crate::evaluator::values::Value;

const NANOSECONDS_IN_SECOND: f64 = 1e9;

impl Evaluator<'_> {
    /// `delay[duration] qubits;`, or `delay[duration];` for every qubit.
    pub(super) fn delay(
        &mut self,
        span: Span,
        duration: &Expression,
        operands: &[Operand],
    ) -> Result<()> {
        self.check_is_outside_gates(span, "a delay is")?;
        let Value::Duration(nanoseconds) = self.get_value(duration)? else {
            let message = "a duration is needed here, as 100ns is";
            return Err(get_invalid(duration.span, message));
        };
        if nanoseconds < 0.0 {
            let message = "a delay lasts no less than no time";
            return Err(get_invalid(duration.span, message));
        }
        let seconds = nanoseconds / NANOSECONDS_IN_SECOND;
        let qubits = self.select_each_once(operands)?;
        self.perform(span, Instruction::Delay { qubits, seconds })
    }
}

/// `100ns`, or a number of another unit of time.
pub(super) fn get_duration_literal(span: Span, value: f64, unit: TimeUnit) -> Result<Value> {
    let nanoseconds_in_unit = match unit {
        TimeUnit::Ns => 1.0,
        TimeUnit::Us => 1e3,
        TimeUnit::Ms => 1e6,
        TimeUnit::S => NANOSECONDS_IN_SECOND,
        // How long a step of a device is depends on the device.
        TimeUnit::Dt => return refuse(span, "a duration in steps of a device, dt,"),
    };
    let nanoseconds = value * nanoseconds_in_unit;
    if !nanoseconds.is_finite() {
        return Err(get_invalid(span, "this duration is too long"));
    }
    Ok(Value::Duration(nanoseconds))
}
