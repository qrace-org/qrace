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

//! Lengths of time: how a program writes them, `delay`, and how long a gate or a box is played.

use qrace_control::qasm::ast::{Expression, Operand, Span, TimeUnit};
use qrace_control::{ErrorKind, Result};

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
        let seconds = self.get_seconds(duration)?;
        let qubits = self.select_each_once(operands)?;
        self.perform(span, Instruction::Delay { qubits, seconds })
    }

    /// Refuses what is no duration for a gate or a box. One that depends on the device is taken: how
    /// long they are played changes nothing of what they do.
    pub(super) fn check_duration(&mut self, duration: &Expression) -> Result<()> {
        match self.get_seconds(duration) {
            Err(error) if error.kind != ErrorKind::Unsupported => Err(error),
            _ => Ok(()),
        }
    }

    fn get_seconds(&mut self, duration: &Expression) -> Result<f64> {
        let Value::Duration(nanoseconds) = self.get_value(duration)? else {
            let message = "a duration is needed here, as 100ns is";
            return Err(get_invalid(duration.span, message));
        };
        if nanoseconds < 0.0 {
            let message = "nothing lasts less than no time";
            return Err(get_invalid(duration.span, message));
        }
        Ok(nanoseconds / NANOSECONDS_IN_SECOND)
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
