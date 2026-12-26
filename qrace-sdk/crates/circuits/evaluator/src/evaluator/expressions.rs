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

//! The value of an expression.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, IndexElement,
    RangeDefinition, Span,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::{Evaluator, refuse};
use crate::scopes::Binding;
use crate::values::{self, MAX_BITS, Value, ValueType};

/// The functions of the language that are not worked out yet.
const FUNCTIONS_NOT_EVALUATED: [&str; 5] = ["popcount", "rotl", "rotr", "real", "imag"];

/// The whole numbers of `start:step:end`, its end among them: `[0:2]` is 0, 1 and 2. They are
/// counted and not listed, so that a range of a billion numbers takes no memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Range {
    start: i64,
    step: i64,
    pub(super) count: u64,
}

impl Range {
    /// The number at a place of the range, the first at place 0.
    pub(super) fn get(&self, place: u64) -> i64 {
        // A place within the range is a number between its start and its end, so this fits.
        let offset = i128::from(place) * i128::from(self.step);
        (i128::from(self.start) + offset) as i64
    }
}

impl Evaluator<'_> {
    pub(super) fn get_value(&mut self, expression: &Expression) -> Result<Value> {
        let span = expression.span;
        let computed = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => get_integer_literal(*value),
            ExpressionKind::FloatLiteral { value } => Ok(Value::Float(*value)),
            ExpressionKind::BooleanLiteral { value } => Ok(Value::Boolean(*value)),
            ExpressionKind::Identifier { name } => return self.get_named_value(span, name),
            ExpressionKind::UnaryExpression { op, expression } => {
                values::apply_unary(*op, self.get_value(expression)?)
            }
            ExpressionKind::BitstringLiteral { value, .. } => get_integer_literal(*value),
            ExpressionKind::DurationLiteral { .. } => {
                Err("a duration is here where a number is needed".to_owned())
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                if self.is_duration(lhs) && self.is_duration(rhs) {
                    return refuse(span, "a comparison or a ratio of two durations");
                }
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
            } => return self.cast(classical_type, argument),
            ExpressionKind::IndexExpression { collection, index } => {
                return self.get_member_value(collection, index);
            }
            ExpressionKind::SizeOf {
                target,
                index: None,
            } => return self.get_size_of(target),
            _ => return refuse(span, "an expression of this kind"),
        };
        computed.map_err(|fault| get_invalid(span, fault))
    }

    pub(super) fn get_float(&mut self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression)?;
        values::get_number(value).map_err(|fault| get_invalid(expression.span, fault))
    }

    pub(super) fn get_integer(&mut self, expression: &Expression) -> Result<i64> {
        match self.get_value(expression)? {
            Value::Integer(number) => Ok(number),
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

    /// The whole numbers `start:step:end` runs over. A part left out is `first` or `last`;
    /// with neither given, it has to be written.
    pub(super) fn get_range(
        &mut self,
        range: &RangeDefinition,
        first: Option<i64>,
        last: Option<i64>,
    ) -> Result<Range> {
        let start = self.get_range_part(range.span, range.start.as_ref(), first)?;
        let end = self.get_range_part(range.span, range.end.as_ref(), last)?;
        let step = self.get_range_part(range.span, range.step.as_ref(), Some(1))?;
        if step == 0 {
            return Err(get_invalid(range.span, "a range has a step that is not 0"));
        }
        Ok(Range {
            start,
            step,
            count: count_steps(start, end, step),
        })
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
        if FUNCTIONS_NOT_EVALUATED.contains(&name.name.as_str()) {
            return refuse(span, &format!("the function '{}'", name.name));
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
            Some(Binding::Constant(value)) => return Ok(*value),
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
            Some(Binding::Qubits(_)) => format!("'{name}' is a qubit, and has no value"),
            Some(Binding::Duration { .. }) => format!("'{name}' is a duration, and no number"),
            Some(Binding::Array { .. }) => {
                format!("'{name}' is an array, and has a value at each index")
            }
            None if self.inputs_without_value.contains(name) => format!(
                "the input '{name}' has no value here: the qubits and bits of a program are \
                 read before its inputs are given values"
            ),
            None => match values::get_constant(name) {
                Some(number) => return Ok(Value::Float(number)),
                None => format!("there is no variable named '{name}'"),
            },
        };
        Err(get_invalid(span, message))
    }

    /// The type of value a declaration is of. None for a type that holds no single value, as
    /// an array or a duration.
    pub(super) fn get_value_type(
        &mut self,
        classical_type: &ClassicalType,
    ) -> Result<Option<ValueType>> {
        let value_type = match &classical_type.kind {
            ClassicalTypeKind::IntType { size } => ValueType::Integer {
                bits: self.get_bit_count(size.as_deref())?,
            },
            ClassicalTypeKind::UintType { size } => ValueType::UnsignedInteger {
                bits: self.get_bit_count(size.as_deref())?,
            },
            ClassicalTypeKind::BitType { size } => ValueType::Bits {
                count: self.get_bit_count(size.as_deref())?.unwrap_or(1),
            },
            ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. } => {
                ValueType::Float
            }
            ClassicalTypeKind::BoolType => ValueType::Boolean,
            _ => return Ok(None),
        };
        Ok(Some(value_type))
    }

    /// The size written in `int[size]`, `uint[size]` or `bit[size]`.
    fn get_bit_count(&mut self, size: Option<&Expression>) -> Result<Option<u32>> {
        let Some(size) = size else {
            return Ok(None);
        };
        let number = self.get_integer(size)?;
        match u32::try_from(number) {
            Ok(count) if (1..=MAX_BITS).contains(&count) => Ok(Some(count)),
            _ => {
                let message = format!("a size here is 1 to {MAX_BITS}, and this is {number}");
                Err(get_unsupported(size.span, message))
            }
        }
    }

    /// `int(argument)`, and the like.
    fn cast(&mut self, classical_type: &ClassicalType, argument: &Expression) -> Result<Value> {
        let Some(value_type) = self.get_value_type(classical_type)? else {
            return refuse(classical_type.span, "a cast to this type");
        };
        let value = self.get_value(argument)?;
        values::cast(value, value_type).map_err(|fault| get_invalid(argument.span, fault))
    }

    /// `c[0]` or `c[0:1]`: some of the bits of a register, as a number.
    fn get_member_value(&mut self, collection: &Expression, index: &IndexElement) -> Result<Value> {
        let ExpressionKind::Identifier { name } = &collection.kind else {
            return refuse(collection.span, "a member of a variable");
        };
        let register = Identifier {
            span: collection.span,
            name: name.clone(),
        };
        if self.is_array_name(name) {
            return self.get_array_member(&register, index);
        }
        if !matches!(self.scopes.get(name), Some(Binding::Clbits(_))) {
            return refuse(collection.span, "a member of a variable");
        }
        let clbits = self.select_clbit_members(&register, index)?;
        self.read_clbits(collection.span, &clbits)
    }

    fn get_range_part(
        &mut self,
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

/// How many numbers there are from `start` to `end` in steps of `step`, the end among them.
/// The step may go down. There are none if the step leads away from the end.
fn count_steps(start: i64, end: i64, step: i64) -> u64 {
    // In 128 bits, the distance between any two 64-bit numbers fits.
    let distance = i128::from(end) - i128::from(start);
    let leads_away = (distance > 0 && step < 0) || (distance < 0 && step > 0);
    if leads_away {
        return 0;
    }
    let steps = distance / i128::from(step);
    u64::try_from(steps + 1).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_is_counted_with_its_end_whichever_way_it_goes() {
        let cases = [
            ((0, 2, 1), 3),
            ((2, 0, -1), 3),
            ((0, 5, 2), 3),
            ((0, 0, 7), 1),
            ((0, -1, 1), 0),
            ((0, -1, 2), 0),
            ((0, 1, -3), 0),
            ((i64::MIN, i64::MAX, 1), u64::MAX),
        ];

        for ((start, end, step), count) in cases {
            assert_eq!(count_steps(start, end, step), count, "{start}:{step}:{end}");
        }
    }

    #[test]
    fn a_range_gives_the_number_at_each_place() {
        let range = Range {
            start: 5,
            step: -2,
            count: 3,
        };

        assert_eq!([range.get(0), range.get(1), range.get(2)], [5, 3, 1]);
    }
}
