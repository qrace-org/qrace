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

//! Working out what an expression comes to, from the variables in scope.

use std::collections::BTreeMap;
use std::f64::consts::{E, PI, TAU};

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Span,
    TimeUnit, UnaryOperator,
};

use super::operators::MAX_WHOLE;
use super::{
    FRAME_READS, Number, PHASE_USES, Type, Value, Variable, Variables, arrays, get_binary,
    get_function, get_kind_name, get_not_known, get_real, get_typed, get_unary,
};
use crate::convert::get_error;
use crate::convert::options::Input;

impl Variables {
    /// An angle, in radians.
    pub(crate) fn get_angle(&self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression)?;
        get_real(value).ok_or_else(|| {
            let message = format!("expected an angle, found {}", get_kind_name(value));
            get_error(ErrorKind::InvalidInput, expression.span, &message)
        })
    }

    /// The whole number that an expression comes to.
    pub(crate) fn get_integer(&self, expression: &Expression) -> Result<i64> {
        match self.get_value(expression)? {
            Value::Integer(value) => Ok(value),
            _ => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "expected a whole number",
            )),
        }
    }

    /// A duration that is not negative, in seconds.
    pub(crate) fn get_duration(&self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression).map_err(|mut error| {
            if let Some(Detail::UnknownValue { is_duration, .. }) = error.detail.as_deref_mut() {
                *is_duration = true;
            }
            error
        })?;
        match value {
            Value::Duration(value) if value >= 0.0 => Ok(value),
            Value::Duration(_) => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "a duration cannot be negative",
            )),
            _ => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "expected a duration, such as 100ns",
            )
            .with_detail(Detail::NotADuration {})),
        }
    }

    /// What a gate definition, a calibration or a subroutine sees: the constants of the
    /// program, and its own angles by name.
    ///
    /// What a `cal` declared is seen if `sees_calibrations`, as a constant of the value it has
    /// by now: by a calibration, and by what a calibration uses.
    pub(crate) fn get_for_gate(
        &self,
        angles: BTreeMap<String, Value>,
        sees_calibrations: bool,
    ) -> Self {
        let (program, mut hidden) = self.split_for_gate(sees_calibrations);
        for arrays in &self.arrays {
            hidden.extend(arrays.keys().cloned());
        }
        for scope in &self.stretchy {
            hidden.extend(scope.keys().cloned());
        }
        for scope in &self.phases {
            hidden.extend(scope.keys().cloned());
        }
        let arrays = if sees_calibrations {
            self.get_arrays_of_calibration()
        } else {
            BTreeMap::new()
        };
        hidden.retain(|name| !program.contains_key(name) && !arrays.contains_key(name));
        Self {
            scopes: vec![program, get_angle_scope(angles)],
            stretchy: vec![BTreeMap::new(), BTreeMap::new()],
            phases: vec![BTreeMap::new(), BTreeMap::new()],
            readings: Vec::new(),
            arrays: vec![arrays, BTreeMap::new()],
            hidden,
            subroutines: self.subroutines.clone(),
            bits: Vec::new(),
            sees_only_constants: false,
            results: Vec::new(),
            time_step: self.time_step,
        }
    }

    /// The constants of the program that a gate definition, a calibration or a subroutine
    /// sees, and the names of what it does not.
    fn split_for_gate(&self, sees_calibrations: bool) -> (BTreeMap<String, Variable>, Vec<String>) {
        let mut program = BTreeMap::new();
        let mut hidden = self.hidden.clone();
        for (index, scope) in self.scopes.iter().enumerate() {
            for (name, variable) in scope {
                let is_seen = if variable.is_of_calibration {
                    sees_calibrations
                } else {
                    variable.is_constant
                };
                if index == 0 && is_seen {
                    let constant = Variable {
                        is_constant: true,
                        is_of_calibration: false,
                        ..*variable
                    };
                    program.insert(name.clone(), constant);
                } else {
                    hidden.push(name.clone());
                }
            }
        }
        (program, hidden)
    }

    /// A number: a whole one stays whole.
    pub(crate) fn get_number(&self, expression: &Expression) -> Result<Number> {
        match self.get_value(expression)? {
            Value::Integer(number) => Ok(Number::Integer(number)),
            Value::Float(number) => Ok(Number::Float(number)),
            value => {
                let message = format!("expected a number, found {}", get_kind_name(value));
                Err(get_error(
                    ErrorKind::InvalidInput,
                    expression.span,
                    &message,
                ))
            }
        }
    }

    /// What an expression of constants and variables comes to.
    pub(crate) fn get_value(&self, expression: &Expression) -> Result<Value> {
        // An expression is worked out part inside part, and the deepest one is worked out at
        // the bottom of the deepest program: what each kind of part takes is in a method of
        // its own, so that the frame of this one is small.
        let span = expression.span;
        let value = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => get_whole(span, *value),
            ExpressionKind::FloatLiteral { value } => Ok(Value::Float(*value)),
            ExpressionKind::BooleanLiteral { value } => Ok(Value::Bool(*value)),
            // The bit on the right is bit 0.
            ExpressionKind::BitstringLiteral { value, .. } => get_bit_string(span, *value),
            ExpressionKind::DurationLiteral { value, unit } => self.get_length(span, *value, *unit),
            ExpressionKind::Identifier { name } => self.get_named(span, name),
            ExpressionKind::UnaryExpression { op, expression } => {
                self.get_of_one(span, *op, expression)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs }
                if matches!(op, BinaryOperator::And | BinaryOperator::Or) =>
            {
                self.get_logic(*op, lhs, rhs)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.get_of_two(span, *op, lhs, rhs)
            }
            ExpressionKind::FunctionCall { name, .. } if FRAME_READS.contains(&&*name.name) => {
                self.get_frame_result(span, name)
            }
            ExpressionKind::FunctionCall { name, .. } if self.subroutines.contains(&name.name) => {
                self.get_call_result(span, name)
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                self.get_of_function(span, name, arguments)
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => self.get_cast(span, classical_type, argument),
            ExpressionKind::DurationOf { .. } => self.get_duration_result(span),
            ExpressionKind::SizeOf { target, index } => {
                self.get_size(span, target, index.as_deref())
            }
            _ => self.get_other(expression),
        };
        check_is_finite(span, value)
    }

    /// What an operator of one side comes to.
    #[inline(never)]
    pub(super) fn get_of_one(
        &self,
        span: Span,
        op: UnaryOperator,
        operand: &Expression,
    ) -> Result<Value> {
        let value = self.get_value(operand)?;
        get_unary(op, value).map_err(|(kind, message)| get_error(kind, span, &message))
    }

    /// What an operator of two sides comes to.
    #[inline(never)]
    pub(super) fn get_of_two(
        &self,
        span: Span,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<Value> {
        let (lhs, rhs) = (self.get_value(lhs)?, self.get_value(rhs)?);
        get_binary_at(span, op, lhs, rhs)
    }

    /// What a call of a function of the language comes to.
    #[inline(never)]
    pub(super) fn get_of_function(
        &self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<Value> {
        let arguments = arguments
            .iter()
            .map(|argument| self.get_value(argument))
            .collect::<Result<Vec<_>>>()?;
        get_function(&name.name, &arguments)
            .map_err(|(kind, message)| get_error(kind, span, &message))
    }

    /// What a cast comes to.
    #[inline(never)]
    pub(super) fn get_cast(
        &self,
        span: Span,
        classical_type: &ClassicalType,
        argument: &Expression,
    ) -> Result<Value> {
        let value = self.get_value(argument)?;

        if let ClassicalTypeKind::BitType { size } = &classical_type.kind {
            return self.get_as_bits(span, size.as_deref(), value);
        }
        let Some(kind) = self.get_type(classical_type)? else {
            let message = "only a cast to float, angle, int, uint, bool or bit is evaluated";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        get_typed(kind, value, true).map_err(|fault| {
            let message = format!("the value that is cast {fault}");
            get_error(ErrorKind::InvalidInput, span, &message)
        })
    }

    /// What a `durationof` came to, which was worked out before.
    #[inline(never)]
    pub(super) fn get_duration_result(&self, span: Span) -> Result<Value> {
        let Some(value) = self.get_result(span) else {
            let message = "'durationof' is not converted yet here: in a gate definition";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        Ok(value)
    }

    /// What an index, an array or what else there is comes to.
    #[inline(never)]
    pub(super) fn get_other(&self, expression: &Expression) -> Result<Value> {
        let span = expression.span;

        if let Some(element) = self.get_element(expression)? {
            return Ok(element);
        }
        if let Some(bits) = self.get_result(span) {
            return Ok(bits);
        }
        if let Some(bit) = self.get_bit_of_variable(expression)? {
            return Ok(bit);
        }
        // A part of bits, such as `c[0]`, is a value that is measured, and a part of
        // an array may be of one that is not seen here.
        // A name that is of nothing is a mistake, with an index as without one.
        if let Some(((name, named), _)) = arrays::get_indexed(expression)
            && self.get(name).is_none()
        {
            return Err(self.get_unknown(name, named));
        }
        if matches!(expression.kind, ExpressionKind::ArrayLiteral { .. }) {
            let message = "a list in braces is the value of an array where it is \
                                   declared, with a list in it for each dimension after the first";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        let message = "only numbers, durations, true and false, constants, variables \
                               and what is worked out of them are evaluated";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    /// A duration that is written with a unit, in seconds.
    #[inline(never)]
    pub(super) fn get_length(&self, span: Span, value: f64, unit: TimeUnit) -> Result<Value> {
        // Divided, not multiplied by 1e-9: 200 ns is then the number written 200e-9.
        let per_second = match unit {
            TimeUnit::Ns => 1e9,
            TimeUnit::Us => 1e6,
            TimeUnit::Ms => 1e3,
            TimeUnit::S => 1.0,
            TimeUnit::Dt => return self.get_time_steps(span, value),
        };
        Ok(Value::Duration(value / per_second))
    }

    /// A duration of `count` time steps, `dt`.
    fn get_time_steps(&self, span: Span, count: f64) -> Result<Value> {
        let Some(time_step) = self.time_step else {
            let message = "the unit 'dt' has no length here: give the time step with the \
                           program, or write ns, us, ms or s";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        // To the attosecond: 40dt of 1 ns is then the number written 40e-9.
        let seconds = (count * time_step * 1e18).round() / 1e18;
        if !seconds.is_finite() {
            let message = "the value is not a finite number";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        Ok(Value::Duration(seconds))
    }

    /// What a name comes to: a constant of the language, or a constant or variable.
    #[inline(never)]
    pub(super) fn get_named(&self, span: Span, name: &str) -> Result<Value> {
        if let Some(number) = get_built_in(name) {
            return Ok(Value::Float(number));
        }
        let Some(variable) = self.get_seen(name) else {
            // Bits that were given a value, which is kept as that of a call is.
            return self
                .get_result(span)
                .ok_or_else(|| self.get_unknown(name, span));
        };
        if variable.computed.is_some() {
            return Err(get_not_known(name, span));
        }
        variable.value.ok_or_else(|| {
            let message = format!("'{name}' has no value yet");
            get_error(ErrorKind::InvalidInput, span, &message)
        })
    }

    /// What `&&` or `||` comes to.
    #[inline(never)]
    pub(super) fn get_logic(
        &self,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<Value> {
        // As in C: the right side is not looked at when the left one decides.
        let is_and = op == BinaryOperator::And;
        if (self.get_side(lhs)?) != is_and {
            return Ok(Value::Bool(!is_and));
        }
        Ok(Value::Bool(self.get_side(rhs)?))
    }

    /// A side of `&&` or `||`.
    #[inline(never)]
    pub(super) fn get_side(&self, side: &Expression) -> Result<bool> {
        let flag = self.get_value(side)?.get_flag();
        flag.ok_or_else(|| {
            let message = "'&&' and '||' take true or false";
            get_error(ErrorKind::InvalidInput, side.span, message)
        })
    }

    /// What a frame was read to be at.
    #[inline(never)]
    pub(super) fn get_frame_result(&self, span: Span, name: &Identifier) -> Result<Value> {
        if self.get_reading(span).is_some() {
            let message =
                format!("this 'get_phase' is read when the schedule is compiled: {PHASE_USES}");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        let Some(value) = self.get_result(span) else {
            let message = format!(
                "'{}' is not converted yet here: what a frame is at is read in a \
                         statement of a 'cal' or of the body of a 'defcal'",
                name.name
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        };
        Ok(value)
    }

    /// What a call of a subroutine returned, which was done before.
    #[inline(never)]
    pub(super) fn get_call_result(&self, span: Span, name: &Identifier) -> Result<Value> {
        let Some(value) = self.get_result(span) else {
            let message = format!(
                "a call of the subroutine '{}' is not converted yet here: in the size \
                         of an argument, or in a gate that is worked out as one gate, with a \
                         power that is not a whole number or more controls than a gate has",
                name.name
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        };
        Ok(value)
    }
}

/// The constant of the language that has the name.
pub(super) fn get_built_in(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(PI),
        "tau" | "τ" => Some(TAU),
        "euler" | "ℇ" => Some(E),
        _ => None,
    }
}

/// What an `input` of a type, or an element of one that is an array, is given.
pub(super) fn get_input_value(kind: Type, identifier: &Identifier, input: &Input) -> Result<Value> {
    let name = &identifier.name;
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, identifier.span, message);
    // JSON does not tell 2.0 from 2, so a whole number is one however it is written.
    let is_whole = matches!(kind, Type::Int(_) | Type::Uint(_));
    let value = match (kind, input) {
        (_, Input::Float(value)) if is_whole && value.is_finite() && value.fract() == 0.0 => {
            if value.abs() >= MAX_WHOLE {
                let message = format!(
                    "the value of the input '{name}' is too large: a whole number is at most \
                     2^63 - 1"
                );
                return Err(invalid(&message));
            }
            Value::Integer(*value as i64)
        }
        (Type::Duration, Input::Integer(seconds)) => Value::Duration(*seconds as f64),
        (Type::Duration, Input::Float(seconds)) => Value::Duration(*seconds),
        (_, Input::Bool(value)) => Value::Bool(*value),
        (_, Input::Integer(value)) => Value::Integer(*value),
        (_, Input::Float(value)) => Value::Float(*value),
        (_, Input::Array(_)) => {
            let message = format!(
                "the value of the input '{name}' is a list where it is one value: a list is \
                 for an array, with a list in it for each dimension after the first"
            );
            return Err(invalid(&message));
        }
    };
    if let Value::Float(number) | Value::Duration(number) = value
        && !number.is_finite()
    {
        let message = format!("the value of the input '{name}' is not a finite number");
        return Err(invalid(&message));
    }
    Ok(value)
}

/// An integer literal.
#[inline(never)]
pub(super) fn get_whole(span: Span, value: u64) -> Result<Value> {
    let number = i64::try_from(value).map_err(|_| {
        let message = format!("{value} is too large a whole number");
        get_error(ErrorKind::InvalidInput, span, &message)
    })?;
    Ok(Value::Integer(number))
}

/// A literal of a string of bits, as a number.
#[inline(never)]
pub(super) fn get_bit_string(span: Span, value: u64) -> Result<Value> {
    let number = i64::try_from(value).map_err(|_| {
        let message = "a string of bits as a number has 63 bits at most";
        get_error(ErrorKind::InvalidInput, span, message)
    })?;
    Ok(Value::Integer(number))
}

/// Refuses a number or a duration that is infinite or no number.
#[inline(never)]
pub(super) fn check_is_finite(span: Span, value: Result<Value>) -> Result<Value> {
    match value {
        Ok(Value::Float(number) | Value::Duration(number)) if !number.is_finite() => {
            let message = "the value is not a finite number";
            Err(get_error(ErrorKind::InvalidInput, span, message))
        }
        value => value,
    }
}

/// `get_binary`, with its error at `span`.
#[inline(never)]
pub(super) fn get_binary_at(
    span: Span,
    op: BinaryOperator,
    lhs: Value,
    rhs: Value,
) -> Result<Value> {
    get_binary(op, lhs, rhs).map_err(|(kind, message)| get_error(kind, span, &message))
}

/// The angles of a gate, as constants of the names it knows them by.
fn get_angle_scope(angles: BTreeMap<String, Value>) -> BTreeMap<String, Variable> {
    let get_constant = |(name, value): (String, Value)| {
        let variable = Variable {
            kind: Type::Float,
            value: Some(value),
            computed: None,
            is_constant: true,
            is_of_calibration: false,
        };
        (name, variable)
    };
    angles.into_iter().map(get_constant).collect()
}
