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

//! The operators, casts and built-in functions of OpenQASM's classical values.

use rfqontrol_error::ErrorKind;
use rfqontrol_qasm::ast::{AssignmentOperator, BinaryOperator, UnaryOperator};

use super::{MAX_WIDTH, Refusal, Type, Value, WHOLE_LIMIT};

pub(crate) fn get_unary(op: UnaryOperator, value: Value) -> std::result::Result<Value, Refusal> {
    Ok(match (op, value) {
        (UnaryOperator::Negate, Value::Integer(value)) => Value::Integer(
            value
                .checked_neg()
                .ok_or_else(|| get_invalid("the number is too large"))?,
        ),
        (UnaryOperator::Negate, Value::Float(value)) => Value::Float(-value),
        (UnaryOperator::Negate, Value::Duration(value)) => Value::Duration(-value),
        (UnaryOperator::Negate, Value::Bool(_) | Value::Bit(_)) => {
            return Err(get_invalid("'-' takes a number or a duration"));
        }
        (UnaryOperator::Not, Value::Bool(value) | Value::Bit(value)) => Value::Bool(!value),
        (UnaryOperator::Not, _) => return Err(get_invalid("'!' takes true or false")),
        (UnaryOperator::BitNot, Value::Integer(value)) => Value::Integer(!value),
        (UnaryOperator::BitNot, Value::Bit(value)) => Value::Bit(!value),
        (UnaryOperator::BitNot, _) => return Err(get_invalid("'~' takes a whole number")),
    })
}

/// A value as a type. The error is what is wrong with the value, to follow what the value is
/// called.
///
/// A cast to a whole number drops the fraction, as in C, and a number that is cast to a
/// `bool` is true unless it is 0. The widths of `float` and `angle` are not applied.
pub(crate) fn get_typed(
    kind: Type,
    value: Value,
    is_cast: bool,
) -> std::result::Result<Value, String> {
    let (is_signed, width) = match (kind, value) {
        (Type::Float, Value::Bool(flag)) if is_cast => {
            return Ok(Value::Float(f64::from(u8::from(flag))));
        }
        (Type::Float, _) => {
            return match get_real(value) {
                Some(number) => Ok(Value::Float(number)),
                None => Err(format!("is {}, not a number", get_kind_name(value))),
            };
        }
        (Type::Duration, Value::Duration(_)) | (Type::Bool, Value::Bool(_)) => return Ok(value),
        (Type::Bool, Value::Bit(flag)) => return Ok(Value::Bool(flag)),
        (Type::Duration, _) => return Err("is not a duration".to_owned()),
        (Type::Bool, Value::Integer(number)) if is_cast => return Ok(Value::Bool(number != 0)),
        (Type::Bool, Value::Float(number)) if is_cast => return Ok(Value::Bool(number != 0.0)),
        (Type::Bool, _) => {
            return Err(format!("is {}, not true or false", get_kind_name(value)));
        }
        (Type::Int(width), _) => (true, width),
        (Type::Uint(width), _) => (false, width),
    };
    let number = match value {
        Value::Integer(number) => number,
        Value::Bit(flag) => i64::from(flag),
        Value::Bool(flag) if is_cast => i64::from(flag),
        Value::Float(number) if is_cast => {
            let whole = number.trunc();
            // Every float in this range is a whole number that an i64 holds.
            if !(-WHOLE_LIMIT..WHOLE_LIMIT).contains(&whole) {
                return Err("is too large for a whole number".to_owned());
            }
            whole as i64
        }
        Value::Float(_) => return Err("is not a whole number".to_owned()),
        Value::Duration(_) | Value::Bool(_) => {
            return Err(format!("is {}, not a whole number", get_kind_name(value)));
        }
    };
    if !is_signed && number < 0 {
        return Err(format!("is {number}, and a uint is not negative"));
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
    match (fits, width) {
        (false, Some(width)) => Err(format!(
            "is {number}, which does not fit in {type_name}[{width}]"
        )),
        _ => Ok(Value::Integer(number)),
    }
}

/// A value as a bit: a bit, true or false, or the number 0 or 1.
pub(crate) fn get_bit(value: Value) -> std::result::Result<bool, String> {
    match value {
        Value::Bool(flag) | Value::Bit(flag) => Ok(flag),
        Value::Integer(number @ 0..=1) => Ok(number == 1),
        Value::Integer(number) => Err(format!("is {number}, and a bit is 0 or 1")),
        _ => Err(format!("is {}, not a bit", get_kind_name(value))),
    }
}

pub(super) fn get_type_name(kind: Type) -> &'static str {
    match kind {
        Type::Int(_) => "an int",
        Type::Uint(_) => "a uint",
        Type::Float => "a float",
        Type::Duration => "a duration",
        Type::Bool => "a bool",
    }
}

pub(super) fn get_real(value: Value) -> Option<f64> {
    match value {
        Value::Integer(value) => Some(value as f64),
        Value::Float(value) => Some(value),
        Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => None,
    }
}

/// What a value is, in an error.
pub(crate) fn get_kind_name(value: Value) -> &'static str {
    match value {
        Value::Integer(_) | Value::Float(_) => "a number",
        Value::Duration(_) => "a duration",
        Value::Bool(_) => "true or false",
        Value::Bit(_) => "a bit",
    }
}

fn get_invalid(message: &str) -> Refusal {
    (ErrorKind::InvalidInput, message.to_owned())
}

/// The operator that `+=` and the like do before they assign; none for `=`.
pub(crate) fn get_operator(op: AssignmentOperator) -> Option<BinaryOperator> {
    Some(match op {
        AssignmentOperator::Assign => return None,
        AssignmentOperator::Add => BinaryOperator::Add,
        AssignmentOperator::Subtract => BinaryOperator::Subtract,
        AssignmentOperator::Multiply => BinaryOperator::Multiply,
        AssignmentOperator::Divide => BinaryOperator::Divide,
        AssignmentOperator::BitAnd => BinaryOperator::BitAnd,
        AssignmentOperator::BitOr => BinaryOperator::BitOr,
        AssignmentOperator::BitXor => BinaryOperator::BitXor,
        AssignmentOperator::ShiftLeft => BinaryOperator::ShiftLeft,
        AssignmentOperator::ShiftRight => BinaryOperator::ShiftRight,
        AssignmentOperator::Modulo => BinaryOperator::Modulo,
        AssignmentOperator::Power => BinaryOperator::Power,
    })
}

pub(crate) fn get_binary(
    op: BinaryOperator,
    lhs: Value,
    rhs: Value,
) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{And, Equal, Greater, GreaterEqual, Less, LessEqual, NotEqual, Or};
    use Value::{Bit, Bool};

    // A bit is true or false beside one, and beside another bit; beside a number, it is 0 or 1.
    let (lhs, rhs) = match (lhs, rhs) {
        (Bit(lhs), Bit(rhs)) => return combine_bits(op, lhs, rhs),
        sides => without_bits(sides),
    };
    if let (Bool(lhs), Bool(rhs)) = (lhs, rhs) {
        return combine_bools(op, lhs, rhs);
    }
    if matches!(lhs, Bool(_)) || matches!(rhs, Bool(_)) {
        let message = "true or false is not combined with a number or a duration";
        return Err(get_invalid(message));
    }
    match op {
        And | Or => Err(get_invalid("'&&' and '||' take true or false")),
        Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual => compare(op, lhs, rhs),
        _ => calculate(op, lhs, rhs),
    }
}

fn combine_bits(op: BinaryOperator, lhs: bool, rhs: bool) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{And, BitAnd, BitOr, BitXor, Equal, NotEqual, Or};
    use Value::{Bit, Bool, Integer};

    match op {
        BitAnd => Ok(Bit(lhs && rhs)),
        BitOr => Ok(Bit(lhs || rhs)),
        BitXor => Ok(Bit(lhs != rhs)),
        Equal | NotEqual | And | Or => get_binary(op, Bool(lhs), Bool(rhs)),
        _ => get_binary(op, Integer(i64::from(lhs)), Integer(i64::from(rhs))),
    }
}

/// A bit beside what is no bit, as what it is there: true or false, or a number.
fn without_bits(sides: (Value, Value)) -> (Value, Value) {
    use Value::{Bit, Bool, Integer};

    match sides {
        (Bit(lhs), rhs @ Bool(_)) => (Bool(lhs), rhs),
        (lhs @ Bool(_), Bit(rhs)) => (lhs, Bool(rhs)),
        (Bit(lhs), rhs) => (Integer(i64::from(lhs)), rhs),
        (lhs, Bit(rhs)) => (lhs, Integer(i64::from(rhs))),
        sides => sides,
    }
}

fn combine_bools(op: BinaryOperator, lhs: bool, rhs: bool) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{And, BitAnd, BitOr, BitXor, Equal, NotEqual, Or};
    use Value::Bool;

    match op {
        Equal => Ok(Bool(lhs == rhs)),
        NotEqual | BitXor => Ok(Bool(lhs != rhs)),
        And | BitAnd => Ok(Bool(lhs && rhs)),
        Or | BitOr => Ok(Bool(lhs || rhs)),
        _ => Err(get_invalid("true and false are not numbers")),
    }
}

/// `==`, `<` and the like, of two numbers or two durations.
fn compare(op: BinaryOperator, lhs: Value, rhs: Value) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{Equal, Greater, Less, LessEqual, NotEqual};
    use Value::{Bool, Duration, Integer};

    let order = match (lhs, rhs) {
        (Integer(lhs), Integer(rhs)) => Some(lhs.cmp(&rhs)),
        (Duration(lhs), Duration(rhs)) => lhs.partial_cmp(&rhs),
        (lhs, rhs) => match (get_real(lhs), get_real(rhs)) {
            (Some(lhs), Some(rhs)) => lhs.partial_cmp(&rhs),
            _ => {
                let message = "a duration is compared with a duration, not a number";
                return Err(get_invalid(message));
            }
        },
    };
    let Some(order) = order else {
        return Err(get_invalid("the values cannot be compared"));
    };
    Ok(Bool(match op {
        Equal => order.is_eq(),
        NotEqual => order.is_ne(),
        Less => order.is_lt(),
        LessEqual => order.is_le(),
        Greater => order.is_gt(),
        _ => order.is_ge(),
    }))
}

/// Arithmetic and the operators on the bits of whole numbers.
fn calculate(op: BinaryOperator, lhs: Value, rhs: Value) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{
        Add, BitAnd, BitOr, BitXor, Divide, Modulo, Multiply, ShiftLeft, ShiftRight, Subtract,
    };
    use Value::{Duration, Float, Integer};

    match (op, lhs, rhs) {
        (op, Integer(lhs), Integer(rhs)) => calculate_whole(op, lhs, rhs),
        (BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight, _, _) => Err(get_invalid(
            "'&', '|', '^', '<<' and '>>' take whole numbers",
        )),
        (Divide | Modulo, Float(_) | Duration(_), Integer(0)) => {
            Err(get_invalid("division by zero"))
        }
        (Modulo, _, _) => Err(get_invalid("'%' takes whole numbers")),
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
                _ => unreachable!("durations, true and false are matched above"),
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

/// An operator on two whole numbers: the result is whole, but for a negative power.
fn calculate_whole(op: BinaryOperator, lhs: i64, rhs: i64) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{
        Add, BitAnd, BitOr, BitXor, Divide, Modulo, Multiply, ShiftLeft, ShiftRight, Subtract,
    };
    use Value::{Float, Integer};

    // Each `checked_` method gives none when the result does not fit.
    let result = match op {
        BitAnd => Some(lhs & rhs),
        BitOr => Some(lhs | rhs),
        BitXor => Some(lhs ^ rhs),
        ShiftLeft | ShiftRight => return shift(op, lhs, rhs),
        Add => lhs.checked_add(rhs),
        Subtract => lhs.checked_sub(rhs),
        Multiply => lhs.checked_mul(rhs),
        Divide | Modulo if rhs == 0 => return Err(get_invalid("division by zero")),
        // As in C: the division of whole numbers is a whole number.
        Divide => lhs.checked_div(rhs),
        Modulo => lhs.checked_rem(rhs),
        _ if rhs >= 0 => match u32::try_from(rhs) {
            Ok(exponent) => lhs.checked_pow(exponent),
            Err(_) => None,
        },
        _ => return Ok(Float((lhs as f64).powf(rhs as f64))),
    };
    match result {
        Some(result) => Ok(Integer(result)),
        None => Err(get_invalid("the number is too large")),
    }
}

fn shift(op: BinaryOperator, lhs: i64, rhs: i64) -> std::result::Result<Value, Refusal> {
    let bits = match u32::try_from(rhs) {
        Ok(bits) if bits < MAX_WIDTH => bits,
        _ => return Err(get_invalid("a shift is by 0 to 63 bits")),
    };
    if op != BinaryOperator::ShiftLeft {
        return Ok(Value::Integer(lhs >> bits));
    }
    // A shift that drops a bit that is set, or sets the sign, is past 63 bits.
    let shifted = lhs << bits;
    if shifted >> bits != lhs || (shifted < 0) != (lhs < 0) {
        return Err(get_invalid("the number is too large"));
    }
    Ok(Value::Integer(shifted))
}

/// 2^63: a whole number is below it.
pub(super) const MAX_WHOLE: f64 = 9_223_372_036_854_775_808.0;

/// The functions of the language, of which some are not evaluated yet.
const FUNCTIONS: &[&str] = &[
    "sin", "cos", "tan", "arcsin", "arccos", "arctan", "exp", "log", "sqrt", "floor", "ceiling",
    "mod", "popcount", "pow", "rotl", "rotr", "real", "imag",
];

/// Whether a name is a function of the language.
pub(crate) fn is_function(name: &str) -> bool {
    FUNCTIONS.contains(&name)
}

pub(crate) fn get_function(name: &str, arguments: &[Value]) -> std::result::Result<Value, Refusal> {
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
        "popcount" => {
            return match arguments {
                [Value::Integer(number @ 0..)] => Ok(Value::Integer(number.count_ones().into())),
                [Value::Bit(flag)] => Ok(Value::Integer(i64::from(*flag))),
                _ => Err(get_invalid(
                    "'popcount' takes bits, or a number that is not negative",
                )),
            };
        }
        _ if is_function(name) => {
            let message = format!("the function '{name}' is not evaluated");
            return Err((ErrorKind::Unsupported, message));
        }
        _ => {
            let message = format!(
                "there is no function or subroutine named '{name}': a subroutine is defined \
                 before it is called"
            );
            return Err((ErrorKind::InvalidInput, message));
        }
    };
    match arguments {
        [argument] => match get_real(*argument) {
            Some(argument) => Ok(Value::Float(function(argument))),
            None => Err(get_invalid(&format!(
                "'{name}' takes a number, not {}",
                get_kind_name(*argument)
            ))),
        },
        _ => Err(get_invalid(&format!("'{name}' takes one number"))),
    }
}
