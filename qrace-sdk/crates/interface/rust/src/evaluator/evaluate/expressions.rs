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

//! The value of an expression.

use num_complex::Complex64;
use qrace_control::Result;
use qrace_control::qasm::ast::{
    ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Span,
};

use crate::evaluator::errors::{get_invalid, get_unsupported};
use crate::evaluator::evaluate::arrays::get_name_and_indices;
use crate::evaluator::evaluate::timing::get_duration_literal;
use crate::evaluator::evaluate::{Evaluator, refuse};
use crate::evaluator::scopes::Binding;
use crate::evaluator::values::{self, MAX_BITS, Value, ValueType};

impl Evaluator<'_> {
    pub(super) fn get_value(&mut self, expression: &Expression) -> Result<Value> {
        let span = expression.span;
        let computed = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => get_integer_literal(*value),
            ExpressionKind::FloatLiteral { value } => Ok(Value::Float(*value)),
            ExpressionKind::ImaginaryLiteral { value } => {
                Ok(Value::Complex(Complex64::new(0.0, *value)))
            }
            ExpressionKind::BooleanLiteral { value } => Ok(Value::Boolean(*value)),
            ExpressionKind::Identifier { name } => return self.get_named_value(span, name),
            ExpressionKind::UnaryExpression { op, expression } => {
                values::apply_unary(*op, self.get_value(expression)?)
            }
            ExpressionKind::BitstringLiteral { value, .. } => get_integer_literal(*value),
            ExpressionKind::DurationLiteral { value, unit } => {
                return get_duration_literal(span, *value, *unit);
            }
            ExpressionKind::DurationOf { .. } => return refuse(span, "durationof"),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                let lhs = self.get_value(lhs)?;
                match values::get_from_left_alone(*op, lhs) {
                    Some(decided) => decided,
                    None => values::apply_binary(*op, lhs, self.get_value(rhs)?),
                }
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                return self.call(span, name, arguments);
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => return Ok(self.cast(classical_type, argument)?.1),
            ExpressionKind::IndexExpression { .. } => return self.get_member_value(expression),
            ExpressionKind::SizeOf { target, index } => {
                return self.get_size_of(target, index.as_deref());
            }
            _ => return refuse(span, "an expression of this kind"),
        };
        computed.map_err(|fault| get_invalid(span, fault))
    }

    pub(super) fn get_float(&mut self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression)?;
        values::get_number(value).map_err(|fault| get_invalid(expression.span, fault))
    }

    /// A whole number that counts or picks something, and so is one of 64 bits.
    pub(super) fn get_integer(&mut self, expression: &Expression) -> Result<i64> {
        let number = self.get_whole_number(expression)?;
        i64::try_from(number).map_err(|_| {
            let message = format!("{number} is too large here");
            get_invalid(expression.span, message)
        })
    }

    /// Any whole number, up to the largest `uint[64]`.
    pub(super) fn get_whole_number(&mut self, expression: &Expression) -> Result<i128> {
        match self.get_value(expression)? {
            Value::Integer(number, _) => Ok(number),
            _ => Err(get_invalid(
                expression.span,
                "a whole number is needed here",
            )),
        }
    }

    pub(super) fn is_true(&mut self, condition: &Expression) -> Result<bool> {
        let value = self.get_value(condition)?;
        values::is_true(value).map_err(|fault| get_invalid(condition.span, fault))
    }

    /// `name(arguments)`: a subroutine of the program, or a function of the language.
    fn call(&mut self, span: Span, name: &Identifier, arguments: &[Expression]) -> Result<Value> {
        if let Some(subroutine) = self.find_subroutine(&name.name) {
            return match self.call_subroutine(span, name, &subroutine, arguments)? {
                Some(value) => Ok(value),
                None => {
                    let message = format!("'{}' returns nothing to use here", name.name);
                    Err(get_invalid(span, message))
                }
            };
        }
        if let Some(value) = self.call_bit_function(span, name, arguments)? {
            return Ok(value);
        }
        let values = self.get_values(arguments)?;
        values::call_function(&name.name, &values).map_err(|fault| get_invalid(span, fault))
    }

    fn get_values(&mut self, expressions: &[Expression]) -> Result<Vec<Value>> {
        let mut values = Vec::with_capacity(expressions.len());
        for expression in expressions {
            values.push(self.get_value(expression)?);
        }
        Ok(values)
    }

    fn get_named_value(&mut self, span: Span, name: &str) -> Result<Value> {
        let message = match self.scopes.get(name) {
            Some(Binding::Constant { value, .. }) => return Ok(*value),
            Some(Binding::Variable {
                value: Some(value), ..
            }) => return Ok(*value),
            Some(Binding::Variable { value: None, .. }) => {
                format!("'{name}' is read before it is given a value")
            }
            Some(Binding::Clbits(members)) => {
                let clbits = members.indices.clone();
                return self.read_clbits(span, &clbits);
            }
            Some(Binding::BitAlias(_)) => {
                let name = Identifier {
                    span,
                    name: name.to_owned(),
                };
                return self.get_variable_bits(&name, &[]);
            }
            Some(Binding::Qubits(_)) => format!("'{name}' is a qubit, and has no value"),
            Some(Binding::Array { .. }) => {
                format!("'{name}' is an array, and has a value at each index")
            }
            None if self.inputs_without_value.contains(name) => {
                self.is_input_needed = true;
                format!("'{name}' has no value yet: it is an input, or is worked out from one")
            }
            None => match values::get_constant(name) {
                Some(number) => return Ok(Value::Float(number)),
                None => format!("there is no variable named '{name}'"),
            },
        };
        Err(get_invalid(span, message))
    }

    /// The type of value a declaration is of. None for a type that is not evaluated yet, and
    /// for an array, which holds no single value.
    pub(super) fn get_value_type(
        &mut self,
        classical_type: &ClassicalType,
    ) -> Result<Option<ValueType>> {
        let value_type = match &classical_type.kind {
            ClassicalTypeKind::IntType { size } => ValueType::Integer {
                bits: self.get_bit_count(size.as_deref(), MAX_BITS)?,
            },
            ClassicalTypeKind::UintType { size } => ValueType::UnsignedInteger {
                bits: self.get_bit_count(size.as_deref(), MAX_BITS)?,
            },
            ClassicalTypeKind::BitType { size } => {
                let count = self.get_bit_count(size.as_deref(), MAX_BITS)?;
                ValueType::Bits {
                    count: count.unwrap_or(1),
                }
            }
            ClassicalTypeKind::AngleType { size } => {
                let bits = self.get_bit_count(size.as_deref(), u32::MAX)?;
                ValueType::Angle { bits }
            }
            ClassicalTypeKind::FloatType { .. } => ValueType::Float,
            ClassicalTypeKind::ComplexType { .. } => ValueType::Complex,
            ClassicalTypeKind::BoolType => ValueType::Boolean,
            ClassicalTypeKind::DurationType => ValueType::Duration,
            _ => return Ok(None),
        };
        Ok(Some(value_type))
    }

    /// The size written in `int[size]`, `uint[size]`, `bit[size]` or `angle[size]`.
    fn get_bit_count(&mut self, size: Option<&Expression>, most: u32) -> Result<Option<u32>> {
        let Some(size) = size else {
            return Ok(None);
        };
        let number = self.get_integer(size)?;
        match u32::try_from(number) {
            Ok(count) if (1..=most).contains(&count) => Ok(Some(count)),
            _ => {
                let message = format!("a size here is 1 to {most}, and this is {number}");
                Err(get_unsupported(size.span, message))
            }
        }
    }

    /// `int(argument)`, and the like: the type that was asked for, and the value as one of it.
    pub(super) fn cast(
        &mut self,
        classical_type: &ClassicalType,
        argument: &Expression,
    ) -> Result<(ValueType, Value)> {
        let Some(value_type) = self.get_value_type(classical_type)? else {
            return refuse(classical_type.span, "a cast to this type");
        };
        let value = self.get_value(argument)?;
        let cast = if matches!(value_type, ValueType::Angle { .. }) {
            self.fit(argument.span, value, value_type)?
        } else {
            values::cast(value, value_type).map_err(|fault| get_invalid(argument.span, fault))?
        };
        Ok((value_type, cast))
    }

    /// A value given to a variable of a type: `float x = 1;`. `span` is where it is given.
    pub(super) fn fit(&mut self, span: Span, value: Value, value_type: ValueType) -> Result<Value> {
        let fitted = values::fit(value, value_type).map_err(|fault| get_invalid(span, fault))?;
        let (ValueType::Angle { bits: Some(_) }, Value::Float(rounded)) = (value_type, fitted)
        else {
            return Ok(fitted);
        };
        let given = values::get_number(value).map_err(|fault| get_invalid(span, fault))?;
        let angle = self.rounding_mode.place(given, rounded);
        Ok(Value::Float(values::wrap_angle(angle, None)))
    }

    /// `a[0][1]`: a value of an array. `c[0]` or `c[0:1]`: some of the bits of a register, as a
    /// number, or of a variable.
    fn get_member_value(&mut self, expression: &Expression) -> Result<Value> {
        let Some((name, indices)) = get_name_and_indices(expression) else {
            return refuse(expression.span, "a member of a value without a name");
        };
        if self.is_array_name(&name.name) {
            return self.get_array_member(&name, &indices);
        }
        if self.input_arrays.contains(&name.name) {
            let message = format!(
                "'{}' is an array that is an input, and a size cannot be read from it",
                name.name
            );
            return Err(get_unsupported(name.span, message));
        }
        if self.inputs_without_value.contains(&name.name) {
            self.is_input_needed = true;
            let message = format!("'{}' has no value yet", name.name);
            return Err(get_invalid(name.span, message));
        }
        match (self.scopes.get(&name.name), indices.as_slice()) {
            (Some(Binding::Clbits(_)), [index]) => {
                let clbits = self.select_clbit_members(&name, index)?;
                self.read_clbits(name.span, &clbits)
            }
            _ => self.get_variable_bits(&name, &indices),
        }
    }
}

fn get_integer_literal(value: u64) -> std::result::Result<Value, values::Fault> {
    Ok(Value::integer(i128::from(value)))
}
