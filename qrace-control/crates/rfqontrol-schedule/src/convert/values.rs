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

//! The numbers of a program: what an expression of constants comes to.

use std::collections::BTreeMap;
use std::f64::consts::{E, PI, TAU};

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    TimeUnit, UnaryOperator,
};

use super::get_error;

/// The most bits a whole number has.
const MAX_WIDTH: u32 = 64;
/// The functions of OpenPulse that read what a frame is at.
const FRAME_READS: &[&str] = &["get_phase", "get_frequency", "get_scale"];
/// 2^63: a float below it, and not below its negative, is in the range of an i64.
const WHOLE_LIMIT: f64 = 9_223_372_036_854_775_808.0;

/// What an expression of constants comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    Integer(i64),
    Float(f64),
    /// In seconds.
    Duration(f64),
}

/// The constants a program has declared, by name. A block has constants of its own, which
/// hide those of the same name outside it and end with it.
#[derive(Debug)]
pub(crate) struct Constants {
    /// The innermost block last; the first is the program.
    scopes: Vec<BTreeMap<String, Value>>,
}

impl Default for Constants {
    fn default() -> Self {
        Self {
            scopes: vec![BTreeMap::new()],
        }
    }
}

impl Constants {
    /// Whether the block that is open, or the program if none is, declared the name.
    pub(crate) fn has(&self, name: &str) -> bool {
        self.scopes
            .last()
            .is_some_and(|scope| scope.contains_key(name))
    }

    pub(crate) fn is_in_block(&self) -> bool {
        self.scopes.len() > 1
    }

    pub(crate) fn open_block(&mut self) {
        self.scopes.push(BTreeMap::new());
    }

    pub(crate) fn close_block(&mut self) {
        if self.is_in_block() {
            self.scopes.pop();
        }
    }

    /// Declares `const <type> <identifier> = <value>;`.
    pub(crate) fn add(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: &Expression,
    ) -> Result<()> {
        let name = &identifier.name;
        let width = self.get_width(classical_type)?;
        let value = self.get_value(value)?;
        let value = match get_typed(&classical_type.kind, width, value, false) {
            Some(Ok(value)) => value,
            Some(Err(fault)) => {
                let message = format!("the value of the constant '{name}' {fault}");
                return Err(get_error(
                    ErrorKind::InvalidInput,
                    identifier.span,
                    &message,
                ));
            }
            None => {
                let message = format!(
                    "the constant '{name}' is not a float, an angle, an int, a uint or a duration"
                );
                return Err(get_error(
                    ErrorKind::Unsupported,
                    classical_type.span,
                    &message,
                ));
            }
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.clone(), value);
        }
        Ok(())
    }

    /// Declares the variable of a loop, which is a constant each time the body is run.
    pub(crate) fn add_value(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Value,
    ) -> Result<()> {
        let name = &identifier.name;
        let width = self.get_width(classical_type)?;
        let value = match get_typed(&classical_type.kind, width, value, false) {
            Some(Ok(value)) => value,
            Some(Err(fault)) => {
                let message = format!("a value of the loop variable '{name}' {fault}");
                return Err(get_error(
                    ErrorKind::InvalidInput,
                    identifier.span,
                    &message,
                ));
            }
            None => {
                let message = format!(
                    "the loop variable '{name}' is not a float, an angle, an int, a uint or a \
                     duration"
                );
                return Err(get_error(
                    ErrorKind::Unsupported,
                    classical_type.span,
                    &message,
                ));
            }
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.clone(), value);
        }
        Ok(())
    }

    /// What an expression of constants comes to: a number or a duration.
    pub(crate) fn get_constant(&self, expression: &Expression) -> Result<Value> {
        self.get_value(expression)
    }

    /// Whether a condition of constants holds: comparisons, `true`, `false`, `!`, `&&`, `||`.
    pub(crate) fn get_condition(&self, expression: &Expression) -> Result<bool> {
        use BinaryOperator::{And, Equal, Greater, GreaterEqual, Less, LessEqual, NotEqual, Or};

        let span = expression.span;
        match &expression.kind {
            ExpressionKind::BooleanLiteral { value } => Ok(*value),
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Not,
                expression,
            } => Ok(!self.get_condition(expression)?),
            ExpressionKind::BinaryExpression { op: And, lhs, rhs } => {
                Ok(self.get_condition(lhs)? && self.get_condition(rhs)?)
            }
            ExpressionKind::BinaryExpression { op: Or, lhs, rhs } => {
                Ok(self.get_condition(lhs)? || self.get_condition(rhs)?)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs }
                if matches!(
                    op,
                    Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual
                ) =>
            {
                let order = match (self.get_value(lhs)?, self.get_value(rhs)?) {
                    (Value::Integer(lhs), Value::Integer(rhs)) => Some(lhs.cmp(&rhs)),
                    (Value::Duration(lhs), Value::Duration(rhs)) => lhs.partial_cmp(&rhs),
                    (lhs, rhs) => match (get_real(lhs), get_real(rhs)) {
                        (Some(lhs), Some(rhs)) => lhs.partial_cmp(&rhs),
                        _ => {
                            let message = "a duration is compared with a duration, not a number";
                            return Err(get_error(ErrorKind::InvalidInput, span, message));
                        }
                    },
                };
                let Some(order) = order else {
                    let message = "the values cannot be compared";
                    return Err(get_error(ErrorKind::InvalidInput, span, message));
                };
                Ok(match op {
                    Equal => order.is_eq(),
                    NotEqual => order.is_ne(),
                    Less => order.is_lt(),
                    LessEqual => order.is_le(),
                    Greater => order.is_gt(),
                    _ => order.is_ge(),
                })
            }
            _ => {
                let message = "a condition is true, false, or a comparison of constants, with \
                               !, && and ||";
                Err(get_error(ErrorKind::Unsupported, span, message))
            }
        }
    }

    /// The width in bits that an `int` or a `uint` is given, if any.
    fn get_width(&self, classical_type: &ClassicalType) -> Result<Option<u32>> {
        let (ClassicalTypeKind::IntType { size: Some(size) }
        | ClassicalTypeKind::UintType { size: Some(size) }) = &classical_type.kind
        else {
            return Ok(None);
        };
        match u32::try_from(self.get_integer(size)?) {
            Ok(width) if (1..=MAX_WIDTH).contains(&width) => Ok(Some(width)),
            _ => {
                let message = format!("a whole number has 1 to {MAX_WIDTH} bits");
                Err(get_error(ErrorKind::InvalidInput, size.span, &message))
            }
        }
    }

    /// An angle, in radians.
    pub(crate) fn get_angle(&self, expression: &Expression) -> Result<f64> {
        get_real(self.get_value(expression)?).ok_or_else(|| {
            let message = "expected an angle, found a duration";
            get_error(ErrorKind::InvalidInput, expression.span, message)
        })
    }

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
        match self.get_value(expression)? {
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
            )),
        }
    }

    /// The constants a gate definition sees: those of the program, and its angles by name.
    pub(crate) fn get_for_gate(&self, angles: BTreeMap<String, Value>) -> Self {
        let program = self.scopes.first().cloned().unwrap_or_default();
        Self {
            scopes: vec![program, angles],
        }
    }

    /// A number: a whole one stays whole.
    pub(crate) fn get_number(&self, expression: &Expression) -> Result<Value> {
        match self.get_value(expression)? {
            Value::Duration(_) => {
                let message = "expected a number, found a duration";
                Err(get_error(ErrorKind::InvalidInput, expression.span, message))
            }
            number => Ok(number),
        }
    }

    fn get_value(&self, expression: &Expression) -> Result<Value> {
        let span = expression.span;
        let value = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => {
                Value::Integer(i64::try_from(*value).map_err(|_| {
                    let message = format!("{value} is too large a whole number");
                    get_error(ErrorKind::InvalidInput, span, &message)
                })?)
            }
            ExpressionKind::FloatLiteral { value } => Value::Float(*value),
            ExpressionKind::DurationLiteral { value, unit } => {
                // Divided, not multiplied by 1e-9: 200 ns is then the number written 200e-9.
                let per_second = match unit {
                    TimeUnit::Ns => 1e9,
                    TimeUnit::Us => 1e6,
                    TimeUnit::Ms => 1e3,
                    TimeUnit::S => 1.0,
                    TimeUnit::Dt => {
                        let message = "the unit 'dt' has no length here; write ns, us, ms or s";
                        return Err(get_error(ErrorKind::Unsupported, span, message));
                    }
                };
                Value::Duration(value / per_second)
            }
            ExpressionKind::Identifier { name } => match name.as_str() {
                "pi" | "π" => Value::Float(PI),
                "tau" | "τ" => Value::Float(TAU),
                "euler" | "ℇ" => Value::Float(E),
                _ => self.get(name).ok_or_else(|| {
                    let message = format!("'{name}' is not a constant");
                    get_error(ErrorKind::InvalidInput, span, &message)
                })?,
            },
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => match self.get_value(expression)? {
                Value::Integer(value) => Value::Integer(value.checked_neg().ok_or_else(|| {
                    get_error(ErrorKind::InvalidInput, span, "the number is too large")
                })?),
                Value::Float(value) => Value::Float(-value),
                Value::Duration(value) => Value::Duration(-value),
            },
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                let (lhs, rhs) = (self.get_value(lhs)?, self.get_value(rhs)?);
                get_binary(*op, lhs, rhs)
                    .map_err(|(kind, message)| get_error(kind, span, &message))?
            }
            ExpressionKind::FunctionCall { name, .. } if FRAME_READS.contains(&&*name.name) => {
                let message = format!(
                    "'{}' is not converted yet: what a frame is at is not read",
                    name.name
                );
                return Err(get_error(ErrorKind::Unsupported, span, &message));
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.get_value(argument))
                    .collect::<Result<Vec<_>>>()?;
                get_function(&name.name, &arguments)
                    .map_err(|(kind, message)| get_error(kind, span, &message))?
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => {
                let width = self.get_width(classical_type)?;
                let value = self.get_value(argument)?;
                match get_typed(&classical_type.kind, width, value, true) {
                    Some(Ok(value)) => value,
                    Some(Err(fault)) => {
                        let message = format!("the value that is cast {fault}");
                        return Err(get_error(ErrorKind::InvalidInput, span, &message));
                    }
                    None => {
                        let message = "only a cast to float, angle, int or uint is evaluated";
                        return Err(get_error(ErrorKind::Unsupported, span, message));
                    }
                }
            }
            _ => {
                let message = "only numbers, durations, constants and arithmetic are evaluated";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            }
        };
        match value {
            Value::Float(number) | Value::Duration(number) if !number.is_finite() => {
                Err(get_error(
                    ErrorKind::InvalidInput,
                    span,
                    "the value is not a finite number",
                ))
            }
            value => Ok(value),
        }
    }

    fn get(&self, name: &str) -> Option<Value> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }
}

type Refusal = (ErrorKind, String);

/// A value as a type; `None` for a type that is not evaluated. The error is what is wrong
/// with the value, to follow what the value is called.
///
/// A cast to a whole number drops the fraction, as in C. The widths of `float` and `angle`
/// are not applied: either is 64 bits.
fn get_typed(
    kind: &ClassicalTypeKind,
    width: Option<u32>,
    value: Value,
    is_cast: bool,
) -> Option<std::result::Result<Value, String>> {
    let is_signed = match kind {
        ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. } => {
            return Some(match get_real(value) {
                Some(number) => Ok(Value::Float(number)),
                None => Err("is a duration, not a number".to_owned()),
            });
        }
        ClassicalTypeKind::DurationType => {
            return Some(match value {
                Value::Duration(_) => Ok(value),
                _ => Err("is not a duration".to_owned()),
            });
        }
        ClassicalTypeKind::IntType { .. } => true,
        ClassicalTypeKind::UintType { .. } => false,
        _ => return None,
    };
    let number = match value {
        Value::Integer(number) => number,
        Value::Float(number) if is_cast => {
            let whole = number.trunc();
            // Every float in this range is a whole number that an i64 holds.
            if !(-WHOLE_LIMIT..WHOLE_LIMIT).contains(&whole) {
                return Some(Err("is too large for a whole number".to_owned()));
            }
            whole as i64
        }
        Value::Float(_) => return Some(Err("is not a whole number".to_owned())),
        Value::Duration(_) => return Some(Err("is a duration, not a whole number".to_owned())),
    };
    if !is_signed && number < 0 {
        return Some(Err(format!("is {number}, and a uint is not negative")));
    }
    let type_name = if is_signed { "int" } else { "uint" };
    let fits = match (width, is_signed) {
        (None, _) => true,
        (Some(width), true) => {
            width == MAX_WIDTH || {
                let limit = 1_i64 << (width - 1);
                (-limit..limit).contains(&number)
            }
        }
        // A value is held in 63 bits and a sign, so one that is not negative fits in 63.
        (Some(width), false) => width >= MAX_WIDTH - 1 || number < 1_i64 << width,
    };
    Some(match (fits, width) {
        (false, Some(width)) => Err(format!(
            "is {number}, which does not fit in {type_name}[{width}]"
        )),
        _ => Ok(Value::Integer(number)),
    })
}

fn get_real(value: Value) -> Option<f64> {
    match value {
        Value::Integer(value) => Some(value as f64),
        Value::Float(value) => Some(value),
        Value::Duration(_) => None,
    }
}

fn get_invalid(message: &str) -> Refusal {
    (ErrorKind::InvalidInput, message.to_owned())
}

fn get_binary(op: BinaryOperator, lhs: Value, rhs: Value) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{Add, Divide, Modulo, Multiply, Power, Subtract};
    use Value::{Duration, Float, Integer};

    if !matches!(op, Add | Subtract | Multiply | Divide | Modulo | Power) {
        let message = "only +, -, *, /, % and ** are evaluated";
        return Err((ErrorKind::Unsupported, message.to_owned()));
    }
    let too_large = || get_invalid("the number is too large");
    match (op, lhs, rhs) {
        (Add, Integer(lhs), Integer(rhs)) => {
            lhs.checked_add(rhs).map(Integer).ok_or_else(too_large)
        }
        (Subtract, Integer(lhs), Integer(rhs)) => {
            lhs.checked_sub(rhs).map(Integer).ok_or_else(too_large)
        }
        (Multiply, Integer(lhs), Integer(rhs)) => {
            lhs.checked_mul(rhs).map(Integer).ok_or_else(too_large)
        }
        (Divide | Modulo, Integer(_) | Float(_) | Duration(_), Integer(0)) => {
            Err(get_invalid("division by zero"))
        }
        // As in C: the division of whole numbers is a whole number.
        (Divide, Integer(lhs), Integer(rhs)) => {
            lhs.checked_div(rhs).map(Integer).ok_or_else(too_large)
        }
        (Modulo, Integer(lhs), Integer(rhs)) => {
            lhs.checked_rem(rhs).map(Integer).ok_or_else(too_large)
        }
        (Modulo, _, _) => Err(get_invalid("'%' takes whole numbers")),
        (Power, Integer(lhs), Integer(rhs)) if rhs >= 0 => u32::try_from(rhs)
            .ok()
            .and_then(|rhs| lhs.checked_pow(rhs))
            .map(Integer)
            .ok_or_else(too_large),
        (Add, Duration(lhs), Duration(rhs)) => Ok(Duration(lhs + rhs)),
        (Subtract, Duration(lhs), Duration(rhs)) => Ok(Duration(lhs - rhs)),
        (Divide, Duration(lhs), Duration(rhs)) => Ok(Float(lhs / rhs)),
        (Multiply, Duration(duration), number) | (Multiply, number, Duration(duration)) => {
            match get_real(number) {
                Some(number) => Ok(Duration(duration * number)),
                None => Err(get_invalid("a duration is not multiplied by a duration")),
            }
        }
        (Divide, Duration(duration), number) => match get_real(number) {
            Some(number) => Ok(Duration(duration / number)),
            None => unreachable!("a duration by a duration is matched above"),
        },
        (_, Duration(_), _) | (_, _, Duration(_)) => Err(get_invalid(
            "a duration and a number are not combined this way",
        )),
        (op, lhs, rhs) => {
            let (lhs, rhs) = match (get_real(lhs), get_real(rhs)) {
                (Some(lhs), Some(rhs)) => (lhs, rhs),
                _ => unreachable!("durations are matched above"),
            };
            Ok(Float(match op {
                Add => lhs + rhs,
                Subtract => lhs - rhs,
                Multiply => lhs * rhs,
                Divide => lhs / rhs,
                _ => lhs.powf(rhs),
            }))
        }
    }
}

fn get_function(name: &str, arguments: &[Value]) -> std::result::Result<Value, Refusal> {
    let function: fn(f64) -> f64 = match name {
        "sin" => f64::sin,
        "cos" => f64::cos,
        "tan" => f64::tan,
        "arcsin" => f64::asin,
        "arccos" => f64::acos,
        "arctan" => f64::atan,
        "exp" => f64::exp,
        "log" => f64::ln,
        "sqrt" => f64::sqrt,
        "floor" => f64::floor,
        "ceiling" => f64::ceil,
        "mod" => {
            let [Value::Integer(_), Value::Integer(_)] = arguments else {
                return Err(get_invalid("'mod' takes two whole numbers"));
            };
            return get_binary(BinaryOperator::Modulo, arguments[0], arguments[1]);
        }
        _ => {
            let message = format!("the function '{name}' is not evaluated");
            return Err((ErrorKind::Unsupported, message));
        }
    };
    match arguments {
        [argument] => match get_real(*argument) {
            Some(argument) => Ok(Value::Float(function(argument))),
            None => Err(get_invalid(&format!(
                "'{name}' takes a number, not a duration"
            ))),
        },
        _ => Err(get_invalid(&format!("'{name}' takes one number"))),
    }
}
