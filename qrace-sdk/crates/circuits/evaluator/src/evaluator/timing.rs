// This code is part of alqontrol.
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

//! Lengths of time: durations, and `delay`.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, AssignmentOperator, BinaryOperator, Expression, ExpressionKind, Identifier, Operand,
    Span, TimeUnit, UnaryOperator,
};

use crate::errors::get_invalid;
use crate::evaluation::Instruction;
use crate::evaluator::{Evaluator, refuse};
use crate::scopes::Binding;

const NANOSECOND: f64 = 1e-9;
const MICROSECOND: f64 = 1e-6;
const MILLISECOND: f64 = 1e-3;

impl Evaluator<'_> {
    /// `duration name = value;`, or the same as a constant. A duration starts at no time.
    pub(super) fn declare_duration(
        &mut self,
        name: &Identifier,
        initial: Option<&ast::Value>,
        is_constant: bool,
    ) -> Result<()> {
        self.check_is_outside_gates(name.span, "a duration is declared")?;
        let seconds = match initial {
            None => 0.0,
            Some(ast::Value::Expression(value)) => self.get_duration(value)?,
            Some(ast::Value::Measurement(_)) => {
                return refuse(name.span, "a measurement given to what is no bit");
            }
        };
        let duration = Binding::Duration {
            seconds,
            is_constant,
        };
        self.declare(name, duration)
    }

    /// Whether the target of an assignment is a duration.
    pub(super) fn is_duration_target(&self, target: &Operand) -> bool {
        let Operand::Identifier(name) = target else {
            return false;
        };
        matches!(self.scopes.get(&name.name), Some(Binding::Duration { .. }))
    }

    /// `name = value;` for a duration, or `name += value;` and the like: a duration is added
    /// and taken away, and a number multiplies and divides.
    pub(super) fn assign_duration(
        &mut self,
        target: &Operand,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let Operand::Identifier(name) = target else {
            return Ok(());
        };
        let old = self.get_variable_duration(name)?;
        let new = match op {
            AssignmentOperator::Assign => self.get_duration(value)?,
            AssignmentOperator::Add => old + self.get_duration(value)?,
            AssignmentOperator::Subtract => old - self.get_duration(value)?,
            AssignmentOperator::Multiply => old * self.get_float(value)?,
            AssignmentOperator::Divide => divide(value.span, old, self.get_float(value)?)?,
            _ => {
                return Err(get_invalid(
                    value.span,
                    "this operator is not for durations",
                ));
            }
        };
        if let Some(Binding::Duration { seconds, .. }) = self.scopes.get_mut(&name.name) {
            *seconds = new;
        }
        Ok(())
    }

    /// What a duration that may be changed lasts. A constant one is refused.
    fn get_variable_duration(&self, name: &Identifier) -> Result<f64> {
        match self.scopes.get(&name.name) {
            Some(Binding::Duration {
                is_constant: true, ..
            }) => {
                let message = format!("'{}' is a constant, and keeps its value", name.name);
                Err(get_invalid(name.span, message))
            }
            Some(Binding::Duration { seconds, .. }) => Ok(*seconds),
            _ => Err(get_invalid(
                name.span,
                format!("'{}' is not a duration", name.name),
            )),
        }
    }

    /// `delay[duration] qubits;`, or `delay[duration];` for every qubit.
    pub(super) fn delay(
        &mut self,
        span: Span,
        duration: &Expression,
        operands: &[Operand],
    ) -> Result<()> {
        self.check_is_outside_gates(span, "a delay is")?;
        let seconds = self.get_duration(duration)?;
        if seconds < 0.0 {
            let message = "a delay lasts no less than no time";
            return Err(get_invalid(duration.span, message));
        }
        let qubits = self.select_each_once(operands)?;
        self.perform(span, Instruction::Delay { qubits, seconds })
    }

    /// A length of time, in seconds: `100ns`, a duration by its name, or sums, differences,
    /// multiples and fractions of them.
    pub(super) fn get_duration(&mut self, expression: &Expression) -> Result<f64> {
        let span = expression.span;
        match &expression.kind {
            ExpressionKind::DurationLiteral { value, unit } => get_seconds(span, *value, *unit),
            ExpressionKind::Identifier { name } => self.get_named_duration(span, name),
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => Ok(-self.get_duration(expression)?),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.combine_durations(span, *op, lhs, rhs)
            }
            ExpressionKind::DurationOf { .. } => refuse(span, "durationof"),
            _ => Err(get_invalid(span, "a duration is needed here, as 100ns is")),
        }
    }

    fn get_named_duration(&self, span: Span, name: &str) -> Result<f64> {
        match self.scopes.get(name) {
            Some(Binding::Duration { seconds, .. }) => Ok(*seconds),
            Some(_) => Err(get_invalid(span, format!("'{name}' is not a duration"))),
            None => Err(get_invalid(
                span,
                format!("there is no duration named '{name}'"),
            )),
        }
    }

    fn combine_durations(
        &mut self,
        span: Span,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<f64> {
        match op {
            BinaryOperator::Add => Ok(self.get_duration(lhs)? + self.get_duration(rhs)?),
            BinaryOperator::Subtract => Ok(self.get_duration(lhs)? - self.get_duration(rhs)?),
            // One side of a product is a duration, and the other a number.
            BinaryOperator::Multiply if self.is_duration(lhs) => {
                Ok(self.get_duration(lhs)? * self.get_float(rhs)?)
            }
            BinaryOperator::Multiply => Ok(self.get_float(lhs)? * self.get_duration(rhs)?),
            BinaryOperator::Divide => self.divide_duration(span, lhs, rhs),
            _ => Err(get_invalid(span, "this operator is not for durations")),
        }
    }

    fn divide_duration(&mut self, span: Span, lhs: &Expression, rhs: &Expression) -> Result<f64> {
        if self.is_duration(rhs) {
            return refuse(span, "a comparison or a ratio of two durations");
        }
        let seconds = self.get_duration(lhs)?;
        let divisor = self.get_float(rhs)?;
        divide(span, seconds, divisor)
    }

    /// Whether an expression is a length of time, from how it is written.
    pub(super) fn is_duration(&self, expression: &Expression) -> bool {
        match &expression.kind {
            ExpressionKind::DurationLiteral { .. } => true,
            ExpressionKind::Identifier { name } => {
                matches!(self.scopes.get(name), Some(Binding::Duration { .. }))
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.is_duration(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. } => {
                self.is_duration(lhs) || self.is_duration(rhs)
            }
            _ => false,
        }
    }
}

fn divide(span: Span, seconds: f64, divisor: f64) -> Result<f64> {
    if divisor == 0.0 {
        return Err(get_invalid(span, "a division by zero"));
    }
    Ok(seconds / divisor)
}

/// A number of a unit of time, in seconds.
fn get_seconds(span: Span, value: f64, unit: TimeUnit) -> Result<f64> {
    let seconds_in_unit = match unit {
        TimeUnit::Ns => NANOSECOND,
        TimeUnit::Us => MICROSECOND,
        TimeUnit::Ms => MILLISECOND,
        TimeUnit::S => 1.0,
        // How long a step of a device is depends on the device.
        TimeUnit::Dt => return refuse(span, "a duration in steps of a device, dt,"),
    };
    Ok(value * seconds_in_unit)
}
