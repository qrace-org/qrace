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

//! The value of an expression, where it is known before the program runs.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{ClassicalType, Expression, ExpressionKind, RangeDefinition, Span};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::{Evaluator, MAX_LOOP_PASSES, refuse};
use crate::scopes::Binding;
use crate::values::{self, Value};

impl Evaluator {
    pub(super) fn get_value(&self, expression: &Expression) -> Result<Value> {
        let span = expression.span;
        let computed = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => get_integer_literal(*value),
            ExpressionKind::FloatLiteral { value } => Ok(Value::Float(*value)),
            ExpressionKind::BooleanLiteral { value } => Ok(Value::Boolean(*value)),
            ExpressionKind::Identifier { name } => return self.get_named_value(span, name),
            ExpressionKind::UnaryExpression { op, expression } => {
                values::apply_unary(*op, self.get_value(expression)?)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                values::apply_binary(*op, self.get_value(lhs)?, self.get_value(rhs)?)
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                values::call_function(&name.name, &self.get_values(arguments)?)
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => return self.cast(classical_type, argument),
            ExpressionKind::IndexExpression { collection, .. } => {
                return self.refuse_member_of(collection);
            }
            _ => return refuse(span, "an expression of this kind"),
        };
        computed.map_err(|fault| get_invalid(span, fault))
    }

    pub(super) fn get_float(&self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression)?;
        values::get_number(value).map_err(|fault| get_invalid(expression.span, fault))
    }

    pub(super) fn get_integer(&self, expression: &Expression) -> Result<i64> {
        match self.get_value(expression)? {
            Value::Integer(number) => Ok(number),
            _ => Err(get_invalid(
                expression.span,
                "a whole number is needed here",
            )),
        }
    }

    pub(super) fn is_true(&self, condition: &Expression) -> Result<bool> {
        let value = self.get_value(condition)?;
        values::is_true(value).map_err(|fault| get_invalid(condition.span, fault))
    }

    /// The whole numbers `start:step:end` runs over, its end among them. A part left out is
    /// `first` or `last`; with neither given, it has to be written.
    pub(super) fn get_range_values(
        &self,
        range: &RangeDefinition,
        first: Option<i64>,
        last: Option<i64>,
    ) -> Result<Vec<i64>> {
        let start = self.get_range_part(range.span, range.start.as_ref(), first)?;
        let end = self.get_range_part(range.span, range.end.as_ref(), last)?;
        let step = self.get_range_part(range.span, range.step.as_ref(), Some(1))?;
        count_up(range.span, start, end, step)
    }

    fn get_values(&self, expressions: &[Expression]) -> Result<Vec<Value>> {
        let mut values = Vec::with_capacity(expressions.len());
        for expression in expressions {
            values.push(self.get_value(expression)?);
        }
        Ok(values)
    }

    fn get_named_value(&self, span: Span, name: &str) -> Result<Value> {
        let message = match self.scopes.get(name) {
            Some(Binding::Constant(value)) => return Ok(*value),
            Some(Binding::Variable {
                value: Some(value), ..
            }) => return Ok(*value),
            Some(Binding::Variable { value: None, .. }) => {
                format!("'{name}' is read before it is given a value")
            }
            Some(Binding::Clbits(_)) => return Err(get_measured(span, name)),
            Some(Binding::Qubits(_)) => format!("'{name}' is a qubit, and has no value"),
            None => match values::get_constant(name) {
                Some(number) => return Ok(Value::Float(number)),
                None => format!("there is no variable named '{name}'"),
            },
        };
        Err(get_invalid(span, message))
    }

    /// `int(argument)`, and the like.
    fn cast(&self, classical_type: &ClassicalType, argument: &Expression) -> Result<Value> {
        let Some(value_type) = values::get_value_type(&classical_type.kind) else {
            return refuse(classical_type.span, "a cast to this type");
        };
        let value = self.get_value(argument)?;
        values::cast(value, value_type).map_err(|fault| get_invalid(argument.span, fault))
    }

    fn refuse_member_of(&self, collection: &Expression) -> Result<Value> {
        let ExpressionKind::Identifier { name } = &collection.kind else {
            return refuse(collection.span, "a member of a variable");
        };
        match self.scopes.get(name) {
            Some(Binding::Clbits(_)) => Err(get_measured(collection.span, name)),
            _ => refuse(collection.span, "a member of a variable"),
        }
    }

    fn get_range_part(
        &self,
        span: Span,
        part: Option<&Expression>,
        if_left_out: Option<i64>,
    ) -> Result<i64> {
        match (part, if_left_out) {
            (Some(part), _) => self.get_integer(part),
            (None, Some(number)) => Ok(number),
            (None, None) => Err(get_invalid(
                span,
                "a range here needs its start and its end",
            )),
        }
    }
}

fn get_integer_literal(value: u64) -> std::result::Result<Value, values::Fault> {
    match i64::try_from(value) {
        Ok(number) => Ok(Value::Integer(number)),
        Err(_) => Err(format!("{value} is too large for an integer")),
    }
}

/// The numbers from `start` to `end` in steps of `step`, which may go down.
fn count_up(span: Span, start: i64, end: i64, step: i64) -> Result<Vec<i64>> {
    if step == 0 {
        return Err(get_invalid(span, "a range has a step that is not 0"));
    }
    let mut numbers = Vec::new();
    let mut number = start;
    while (step > 0 && number <= end) || (step < 0 && number >= end) {
        if numbers.len() as u64 == MAX_LOOP_PASSES {
            let message = format!("a range has {MAX_LOOP_PASSES} numbers at most");
            return Err(get_unsupported(span, message));
        }
        numbers.push(number);
        let Some(next) = number.checked_add(step) else {
            break;
        };
        number = next;
    }
    Ok(numbers)
}

fn get_measured(span: Span, name: &str) -> rfqontrol_error::Error {
    let message = format!(
        "'{name}' is measured as the program runs, and what depends on a measurement is not \
         evaluated yet"
    );
    get_unsupported(span, message)
}
