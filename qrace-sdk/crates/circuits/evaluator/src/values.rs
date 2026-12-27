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

//! The classical values a program computes with, and what its operators make of them.
//!
//! Values are kept in 64 bits. An `int[8]` or a `uint[8]` wraps around as 8 bits do. A float of
//! any size is a 64-bit float, and an angle is one from 0 up to a turn.

use std::cmp::Ordering;
use std::f64::consts::{E, PI, TAU};

use num_complex::Complex64;
use rfqontrol_qasm::ast::{BinaryOperator, UnaryOperator};

/// The most bits a `uint` or the bits of a block have: one less than a value is kept in, so that
/// every such number is above zero.
pub(crate) const MAX_UNSIGNED_BITS: u32 = 63;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    /// A length of time, in nanoseconds, in which 0.1us is as long as 100ns.
    Duration(f64),
    Complex(Complex64),
}

/// The types a value can be declared as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValueType {
    /// `int`, or `int[bits]`, which wraps around as a number of that many bits does.
    Integer {
        bits: Option<u32>,
    },
    /// `uint`, or `uint[bits]`, which wraps around too.
    UnsignedInteger {
        bits: Option<u32>,
    },
    Float,
    /// `angle`, or `angle[bits]`, a turn in as many steps as that many bits count.
    Angle {
        bits: Option<u32>,
    },
    Boolean,
    Duration,
    Complex,
    /// `bit` or `bit[count]` declared in a block: bits kept as one number, the first of them
    /// its lowest bit. They are no part of what the program measures out.
    Bits {
        count: u32,
    },
}

impl ValueType {
    /// How many bits a value of the type is of, if it is of a number of them.
    pub(crate) fn get_bit_count(self) -> Option<usize> {
        match self {
            ValueType::Bits { count } => Some(count as usize),
            ValueType::Integer { bits } | ValueType::UnsignedInteger { bits } => {
                bits.map(|bits| bits as usize)
            }
            _ => None,
        }
    }
}

/// An `int` with no size.
pub(crate) const ANY_INTEGER: ValueType = ValueType::Integer { bits: None };

/// Why a value could not be computed. The caller knows where in the program it is, and makes
/// the error.
pub(crate) type Fault = String;

/// `pi`, `tau` and `euler`, which every program has, under either spelling.
pub(crate) fn get_constant(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(PI),
        "tau" | "τ" => Some(TAU),
        "euler" | "ℇ" => Some(E),
        _ => None,
    }
}

/// Whether a name is of a number that every program has, as `pi` is.
pub fn is_constant(name: &str) -> bool {
    get_constant(name).is_some()
}

/// A value given to a variable of a type: `float x = 1;`. A value is only widened, so a float
/// is not given to an integer.
pub(crate) fn fit(value: Value, value_type: ValueType) -> Result<Value, Fault> {
    match (value_type, value) {
        (ValueType::Integer { bits: None }, Value::Integer(_)) => Ok(value),
        (ValueType::Integer { bits: Some(bits) }, Value::Integer(number)) => {
            Ok(Value::Integer(wrap_signed(number, bits)))
        }
        (ValueType::UnsignedInteger { bits: None }, Value::Integer(number)) => get_unsigned(number),
        (ValueType::UnsignedInteger { bits: Some(bits) }, Value::Integer(number)) => {
            Ok(Value::Integer(wrap_unsigned(number, bits)))
        }
        (ValueType::Bits { count }, Value::Integer(number)) => get_bits(number, count),
        (ValueType::Float, Value::Integer(number)) => Ok(Value::Float(number as f64)),
        (ValueType::Float, Value::Float(_)) => Ok(value),
        (ValueType::Angle { bits }, Value::Integer(_) | Value::Float(_)) => {
            Ok(Value::Float(wrap_angle(get_number(value)?, bits)))
        }
        (ValueType::Complex, Value::Integer(_) | Value::Float(_) | Value::Complex(_)) => {
            Ok(Value::Complex(get_complex(value)?))
        }
        (ValueType::Boolean, Value::Boolean(_)) => Ok(value),
        (ValueType::Duration, Value::Duration(_)) => Ok(value),
        _ => Err(format!(
            "{} is not given to {} without a cast",
            describe(value),
            get_type_name(value_type)
        )),
    }
}

/// A value turned into one of a type, as a program asks for with `int(x)`.
pub(crate) fn cast(value: Value, value_type: ValueType) -> Result<Value, Fault> {
    match (value_type, value) {
        (ValueType::Integer { .. } | ValueType::UnsignedInteger { .. }, Value::Float(number)) => {
            fit(truncate(number)?, value_type)
        }
        (
            ValueType::Integer { .. } | ValueType::UnsignedInteger { .. } | ValueType::Bits { .. },
            Value::Boolean(flag),
        ) => Ok(Value::Integer(i64::from(flag))),
        (ValueType::Float, Value::Boolean(flag)) => Ok(Value::Float(f64::from(u8::from(flag)))),
        (ValueType::Boolean, Value::Integer(number)) => Ok(Value::Boolean(number != 0)),
        (ValueType::Boolean, Value::Float(number)) => Ok(Value::Boolean(number != 0.0)),
        _ => fit(value, value_type),
    }
}

pub(crate) fn apply_unary(op: UnaryOperator, value: Value) -> Result<Value, Fault> {
    match (op, value) {
        (UnaryOperator::Negate, Value::Integer(number)) => number
            .checked_neg()
            .map(Value::Integer)
            .ok_or_else(get_overflow),
        (UnaryOperator::Negate, Value::Float(number)) => Ok(Value::Float(-number)),
        (UnaryOperator::Negate, Value::Duration(length)) => Ok(Value::Duration(-length)),
        (UnaryOperator::Negate, Value::Complex(number)) => Ok(Value::Complex(-number)),
        (UnaryOperator::Not, _) => Ok(Value::Boolean(!is_true(value)?)),
        (UnaryOperator::BitNot, Value::Integer(number)) => Ok(Value::Integer(!number)),
        _ => Err(format!("this operator is not for {}", describe(value))),
    }
}

/// What `+=` and the like make of a value that is kept as a type.
///
/// A sized integer and bits wrap around. So their sum, difference, product and shift up are
/// worked out wrapping, where those of a plain integer are refused if 64 bits cannot hold
/// them.
pub(crate) fn apply_to_stored(
    op: BinaryOperator,
    old: Value,
    given: Value,
    value_type: ValueType,
) -> Result<Value, Fault> {
    if let (Value::Integer(old), Value::Integer(given)) = (old, given)
        && is_wrapping(value_type)
        && let Some(result) = calculate_wrapping(op, old, given)
    {
        return fit(Value::Integer(keep_bits(result, value_type)), value_type);
    }
    apply_binary(op, old, given)
}

pub(crate) fn apply_binary(op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value, Fault> {
    use BinaryOperator as Op;
    match op {
        Op::Add | Op::Subtract | Op::Multiply | Op::Divide | Op::Modulo | Op::Power => {
            calculate(op, lhs, rhs)
        }
        Op::Greater | Op::Less | Op::GreaterEqual | Op::LessEqual | Op::Equal | Op::NotEqual => {
            compare(op, lhs, rhs)
        }
        Op::And => Ok(Value::Boolean(is_true(lhs)? && is_true(rhs)?)),
        Op::Or => Ok(Value::Boolean(is_true(lhs)? || is_true(rhs)?)),
        Op::BitAnd | Op::BitOr | Op::BitXor | Op::ShiftLeft | Op::ShiftRight => {
            combine_bits(op, lhs, rhs)
        }
    }
}

/// What `&&` or `||` gives if its left side alone decides it, so that its right side is not
/// worked out: `false && x` is false whatever `x` is.
pub(crate) fn get_from_left_alone(op: BinaryOperator, lhs: Value) -> Option<Result<Value, Fault>> {
    let is_or = match op {
        BinaryOperator::And => false,
        BinaryOperator::Or => true,
        _ => return None,
    };
    match is_true(lhs) {
        // `true || x` is true and `false && x` is false: the left side is the answer.
        Ok(is_left_true) if is_left_true == is_or => Some(Ok(Value::Boolean(is_left_true))),
        Ok(_) => None,
        Err(fault) => Some(Err(fault)),
    }
}

/// A function every program has, such as `sin`, of its arguments.
pub(crate) fn call_function(name: &str, arguments: &[Value]) -> Result<Value, Fault> {
    match (name, arguments) {
        ("mod", &[lhs, rhs]) => calculate(BinaryOperator::Modulo, lhs, rhs),
        ("pow", &[lhs, rhs]) => calculate(BinaryOperator::Power, lhs, rhs),
        ("real", &[argument]) => Ok(Value::Float(get_complex(argument)?.re)),
        ("imag", &[argument]) => Ok(Value::Float(get_complex(argument)?.im)),
        ("exp", &[Value::Complex(argument)]) => get_finite_complex(argument.exp()),
        ("sqrt", &[Value::Complex(argument)]) => get_finite_complex(argument.sqrt()),
        (_, &[argument]) => call_float_function(name, get_number(argument)?),
        _ => Err(get_unknown_function(name, arguments.len())),
    }
}

/// The bits at some places of a number, as a number of their own.
pub(crate) fn pick_bits(number: i64, places: &[usize]) -> i64 {
    let mut picked = 0;
    for (place_in_picked, place) in places.iter().enumerate() {
        picked |= (number >> place & 1) << place_in_picked;
    }
    picked
}

/// Whether a value is true, as the condition of an `if` or a `while`.
pub(crate) fn is_true(value: Value) -> Result<bool, Fault> {
    match value {
        Value::Boolean(flag) => Ok(flag),
        Value::Integer(number) => Ok(number != 0),
        Value::Float(_) | Value::Duration(_) | Value::Complex(_) => {
            Err(format!("{} is neither true nor false", describe(value)))
        }
    }
}

/// A value as a float, if it is a number.
pub(crate) fn get_number(value: Value) -> Result<f64, Fault> {
    match value {
        Value::Integer(number) => Ok(number as f64),
        Value::Float(number) => Ok(number),
        Value::Boolean(_) | Value::Duration(_) | Value::Complex(_) => Err(format!(
            "{} is here where a number is needed",
            describe(value)
        )),
    }
}

/// A number as a complex one, which has no imaginary part if the number is not complex.
fn get_complex(value: Value) -> Result<Complex64, Fault> {
    match value {
        Value::Complex(number) => Ok(number),
        _ => Ok(Complex64::from(get_number(value)?)),
    }
}

/// An angle from 0 up to a turn: the same direction with every whole turn left out. One of some
/// bits is the nearest of as many steps as they count, and the even one of two as near.
pub(crate) fn wrap_angle(angle: f64, bits: Option<u32>) -> f64 {
    let wrapped = match bits {
        Some(bits) if bits < f64::MANTISSA_DIGITS => {
            let step = TAU / 2f64.powi(bits as i32);
            (angle / step).round_ties_even() * step
        }
        _ => angle,
    }
    .rem_euclid(TAU);
    // A little less than 0 is rounded to a whole turn, which is 0 again.
    if wrapped >= TAU { 0.0 } else { wrapped }
}

/// A number as bits, if it is one that `count` bits can be. A number below zero is what `~`
/// makes of bits, and its lowest `count` bits are kept.
fn get_bits(number: i64, count: u32) -> Result<Value, Fault> {
    if number < 0 {
        return Ok(Value::Integer(wrap_unsigned(number, count)));
    }
    if number >> count != 0 {
        return Err(format!("{number} does not fit in {count} bits"));
    }
    Ok(Value::Integer(number))
}

/// What is left of a number in `bits` bits, the highest of them its sign.
fn wrap_signed(number: i64, bits: u32) -> i64 {
    // Moving the bits up drops those above, and moving them back down fills in the sign.
    let unused = i64::BITS - bits;
    (number << unused) >> unused
}

/// What is left of a number in `bits` bits, none of them a sign.
fn wrap_unsigned(number: i64, bits: u32) -> i64 {
    // The largest number there is, moved down until only `bits` ones are left.
    let kept = i64::MAX >> (MAX_UNSIGNED_BITS - bits);
    number & kept
}

fn is_wrapping(value_type: ValueType) -> bool {
    match value_type {
        ValueType::Integer { bits } | ValueType::UnsignedInteger { bits } => bits.is_some(),
        ValueType::Bits { .. } => true,
        _ => false,
    }
}

/// A sum, a difference, a product, a whole power or a shift up of two integers, with what 64
/// bits cannot hold dropped. None for another operator, which cannot pass 64 bits, and for a
/// power or a shift below zero.
fn calculate_wrapping(op: BinaryOperator, lhs: i64, rhs: i64) -> Option<i64> {
    match op {
        BinaryOperator::Add => Some(lhs.wrapping_add(rhs)),
        BinaryOperator::Subtract => Some(lhs.wrapping_sub(rhs)),
        BinaryOperator::Multiply => Some(lhs.wrapping_mul(rhs)),
        BinaryOperator::Power if rhs >= 0 => Some(raise_wrapping(lhs, rhs)),
        BinaryOperator::ShiftLeft if rhs >= i64::from(i64::BITS) => Some(0),
        BinaryOperator::ShiftLeft => shift_left(lhs, rhs),
        _ => None,
    }
}

/// A number to a whole power of 0 or more, by squaring: `x^5` is `x^4 * x`.
fn raise_wrapping(base: i64, exponent: i64) -> i64 {
    let mut result: i64 = 1;
    let mut square = base;
    let mut exponent_left = exponent;
    while exponent_left > 0 {
        if exponent_left % 2 == 1 {
            result = result.wrapping_mul(square);
        }
        square = square.wrapping_mul(square);
        exponent_left /= 2;
    }
    result
}

/// A number with only the bits that bits of a type have. A sized integer is wrapped when it
/// is fitted to its type, and is left as it is here.
fn keep_bits(number: i64, value_type: ValueType) -> i64 {
    match value_type {
        ValueType::Bits { count } => wrap_unsigned(number, count),
        _ => number,
    }
}

fn get_unsigned(number: i64) -> Result<Value, Fault> {
    if number < 0 {
        return Err(format!("{number} is below zero, and a uint is not"));
    }
    Ok(Value::Integer(number))
}

/// A float without what is after its point, as an integer.
fn truncate(number: f64) -> Result<Value, Fault> {
    let whole = number.trunc();
    // The limits of an i64, as floats. One past the upper limit is the first float too large.
    let is_in_range = whole >= -(2f64.powi(63)) && whole < 2f64.powi(63);
    if !is_in_range {
        return Err(get_overflow());
    }
    Ok(Value::Integer(whole as i64))
}

fn calculate(op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value, Fault> {
    if let (Value::Integer(lhs), Value::Integer(rhs)) = (lhs, rhs) {
        return calculate_integers(op, lhs, rhs);
    }
    if matches!(lhs, Value::Duration(_)) || matches!(rhs, Value::Duration(_)) {
        return calculate_durations(op, lhs, rhs);
    }
    if matches!(lhs, Value::Complex(_)) || matches!(rhs, Value::Complex(_)) {
        return calculate_complex(op, get_complex(lhs)?, get_complex(rhs)?);
    }
    calculate_floats(op, get_number(lhs)?, get_number(rhs)?)
}

/// Integers stay integers: `5 / 2` is 2. Only a power below zero gives a float.
fn calculate_integers(op: BinaryOperator, lhs: i64, rhs: i64) -> Result<Value, Fault> {
    let is_division = matches!(op, BinaryOperator::Divide | BinaryOperator::Modulo);
    if is_division && rhs == 0 {
        return Err(get_division_by_zero());
    }
    if op == BinaryOperator::Power && rhs < 0 {
        return calculate_floats(op, lhs as f64, rhs as f64);
    }
    let result = match op {
        BinaryOperator::Add => lhs.checked_add(rhs),
        BinaryOperator::Subtract => lhs.checked_sub(rhs),
        BinaryOperator::Multiply => lhs.checked_mul(rhs),
        BinaryOperator::Divide => lhs.checked_div(rhs),
        BinaryOperator::Modulo => lhs.checked_rem(rhs),
        BinaryOperator::Power => raise_integer(lhs, rhs),
        _ => None,
    };
    result.map(Value::Integer).ok_or_else(get_overflow)
}

fn raise_integer(base: i64, exponent: i64) -> Option<i64> {
    let exponent = u32::try_from(exponent).ok()?;
    base.checked_pow(exponent)
}

fn calculate_floats(op: BinaryOperator, lhs: f64, rhs: f64) -> Result<Value, Fault> {
    let is_division = matches!(op, BinaryOperator::Divide | BinaryOperator::Modulo);
    if is_division && rhs == 0.0 {
        return Err(get_division_by_zero());
    }
    let result = match op {
        BinaryOperator::Add => lhs + rhs,
        BinaryOperator::Subtract => lhs - rhs,
        BinaryOperator::Multiply => lhs * rhs,
        BinaryOperator::Divide => lhs / rhs,
        BinaryOperator::Modulo => lhs % rhs,
        _ => lhs.powf(rhs),
    };
    get_finite(result)
}

fn calculate_complex(op: BinaryOperator, lhs: Complex64, rhs: Complex64) -> Result<Value, Fault> {
    let result = match op {
        BinaryOperator::Add => lhs + rhs,
        BinaryOperator::Subtract => lhs - rhs,
        BinaryOperator::Multiply => lhs * rhs,
        BinaryOperator::Divide if rhs == Complex64::ZERO => return Err(get_division_by_zero()),
        BinaryOperator::Divide => lhs / rhs,
        BinaryOperator::Power => lhs.powc(rhs),
        _ => return Err("this operator is not for complex numbers".to_owned()),
    };
    get_finite_complex(result)
}

/// Durations are added and taken away, scaled by a number, and divided by one another to a
/// number.
fn calculate_durations(op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value, Fault> {
    use BinaryOperator as Op;
    let result = match (op, lhs, rhs) {
        (Op::Add, Value::Duration(lhs), Value::Duration(rhs)) => lhs + rhs,
        (Op::Subtract, Value::Duration(lhs), Value::Duration(rhs)) => lhs - rhs,
        (Op::Divide, Value::Duration(lhs), Value::Duration(rhs)) => {
            return calculate_floats(op, lhs, rhs);
        }
        (Op::Multiply, Value::Duration(length), Value::Integer(_) | Value::Float(_)) => {
            length * get_number(rhs)?
        }
        (Op::Multiply, Value::Integer(_) | Value::Float(_), Value::Duration(length)) => {
            get_number(lhs)? * length
        }
        (Op::Divide, Value::Duration(length), Value::Integer(_) | Value::Float(_)) => {
            get_number(calculate_floats(op, length, get_number(rhs)?)?)?
        }
        _ => return Err("this operator is not for durations".to_owned()),
    };
    get_number(get_finite(result)?).map(Value::Duration)
}

fn compare(op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value, Fault> {
    if matches!(lhs, Value::Complex(_)) || matches!(rhs, Value::Complex(_)) {
        return compare_complex(op, get_complex(lhs)?, get_complex(rhs)?);
    }
    let ordering = get_ordering(lhs, rhs)?;
    let is_so = match op {
        BinaryOperator::Greater => ordering == Ordering::Greater,
        BinaryOperator::Less => ordering == Ordering::Less,
        BinaryOperator::GreaterEqual => ordering != Ordering::Less,
        BinaryOperator::LessEqual => ordering != Ordering::Greater,
        BinaryOperator::Equal => ordering == Ordering::Equal,
        _ => ordering != Ordering::Equal,
    };
    Ok(Value::Boolean(is_so))
}

/// Complex numbers are the same or not, and none is less than another.
fn compare_complex(op: BinaryOperator, lhs: Complex64, rhs: Complex64) -> Result<Value, Fault> {
    match op {
        BinaryOperator::Equal => Ok(Value::Boolean(lhs == rhs)),
        BinaryOperator::NotEqual => Ok(Value::Boolean(lhs != rhs)),
        _ => Err("a complex number is neither less nor greater than another".to_owned()),
    }
}

fn get_ordering(lhs: Value, rhs: Value) -> Result<Ordering, Fault> {
    match (lhs, rhs) {
        (Value::Integer(lhs), Value::Integer(rhs)) => Ok(lhs.cmp(&rhs)),
        (Value::Boolean(lhs), Value::Boolean(rhs)) => Ok(lhs.cmp(&rhs)),
        (Value::Duration(lhs), Value::Duration(rhs)) => compare_numbers(lhs, rhs),
        _ => compare_numbers(get_number(lhs)?, get_number(rhs)?),
    }
}

/// Floats compared as numbers, so that `-0.0` equals `0.0`.
fn compare_numbers(lhs: f64, rhs: f64) -> Result<Ordering, Fault> {
    // `partial_cmp` gives None only for what is not a number, which no value here is.
    lhs.partial_cmp(&rhs)
        .ok_or_else(|| "what is not a number is not compared".to_owned())
}

fn combine_bits(op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value, Fault> {
    let (Value::Integer(lhs), Value::Integer(rhs)) = (lhs, rhs) else {
        return Err("an operator on bits is for integers".to_owned());
    };
    let is_shift = matches!(op, BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight);
    if is_shift && rhs < 0 {
        return Err(format!("a shift is by 0 places or more, and not {rhs}"));
    }
    let result = match op {
        BinaryOperator::BitAnd => Some(lhs & rhs),
        BinaryOperator::BitOr => Some(lhs | rhs),
        BinaryOperator::BitXor => Some(lhs ^ rhs),
        BinaryOperator::ShiftLeft => shift_left(lhs, rhs),
        _ => shift_right(lhs, rhs),
    };
    result.map(Value::Integer).ok_or_else(get_overflow)
}

fn shift_left(number: i64, places: i64) -> Option<i64> {
    let places = u32::try_from(places).ok()?;
    number.checked_shl(places)
}

fn shift_right(number: i64, places: i64) -> Option<i64> {
    let places = u32::try_from(places).ok()?;
    number.checked_shr(places)
}

fn call_float_function(name: &str, argument: f64) -> Result<Value, Fault> {
    let result = match name {
        "sin" => argument.sin(),
        "cos" => argument.cos(),
        "tan" => argument.tan(),
        "arcsin" => argument.asin(),
        "arccos" => argument.acos(),
        "arctan" => argument.atan(),
        "exp" => argument.exp(),
        "log" => argument.ln(),
        "sqrt" => argument.sqrt(),
        "floor" => argument.floor(),
        "ceiling" => argument.ceil(),
        _ => return Err(get_unknown_function(name, 1)),
    };
    get_finite(result)
}

fn get_finite(number: f64) -> Result<Value, Fault> {
    if !number.is_finite() {
        return Err("the result is not a number that can be written".to_owned());
    }
    Ok(Value::Float(number))
}

fn get_finite_complex(number: Complex64) -> Result<Value, Fault> {
    if !number.is_finite() {
        return Err("the result is not a number that can be written".to_owned());
    }
    Ok(Value::Complex(number))
}

pub(crate) fn describe(value: Value) -> &'static str {
    match value {
        Value::Integer(_) => "an integer",
        Value::Float(_) => "a float",
        Value::Boolean(_) => "a boolean",
        Value::Duration(_) => "a duration",
        Value::Complex(_) => "a complex number",
    }
}

fn get_type_name(value_type: ValueType) -> &'static str {
    match value_type {
        ValueType::Integer { .. } => "an int",
        ValueType::UnsignedInteger { .. } => "a uint",
        ValueType::Float => "a float",
        ValueType::Angle { .. } => "an angle",
        ValueType::Complex => "a complex",
        ValueType::Boolean => "a bool",
        ValueType::Duration => "a duration",
        ValueType::Bits { .. } => "bits",
    }
}

fn get_overflow() -> Fault {
    "the result is too large for an integer".to_owned()
}

fn get_division_by_zero() -> Fault {
    "a division by zero".to_owned()
}

fn get_unknown_function(name: &str, argument_count: usize) -> Fault {
    format!("there is no function '{name}' of {argument_count} arguments")
}

#[cfg(test)]
mod tests {
    use super::*;

    const INT: ValueType = ValueType::Integer { bits: None };
    const UINT: ValueType = ValueType::UnsignedInteger { bits: None };

    #[test]
    fn integers_stay_integers_until_a_float_joins_them() {
        let divide = |lhs, rhs| apply_binary(BinaryOperator::Divide, lhs, rhs);

        assert_eq!(
            divide(Value::Integer(5), Value::Integer(2)),
            Ok(Value::Integer(2))
        );
        assert_eq!(
            divide(Value::Float(5.0), Value::Integer(2)),
            Ok(Value::Float(2.5))
        );
    }

    #[test]
    fn a_power_below_zero_is_a_float() {
        let raise = |lhs, rhs| apply_binary(BinaryOperator::Power, lhs, rhs);

        assert_eq!(
            raise(Value::Integer(2), Value::Integer(10)),
            Ok(Value::Integer(1024))
        );
        assert_eq!(
            raise(Value::Integer(2), Value::Integer(-1)),
            Ok(Value::Float(0.5))
        );
    }

    #[test]
    fn what_has_no_result_is_a_fault_and_not_a_panic() {
        let largest = Value::Integer(i64::MAX);

        assert!(apply_binary(BinaryOperator::Add, largest, Value::Integer(1)).is_err());
        assert!(apply_binary(BinaryOperator::Divide, largest, Value::Integer(0)).is_err());
        assert!(
            apply_binary(BinaryOperator::Modulo, Value::Float(1.0), Value::Float(0.0)).is_err()
        );
        assert!(apply_unary(UnaryOperator::Negate, Value::Integer(i64::MIN)).is_err());
        assert!(call_function("sqrt", &[Value::Integer(-1)]).is_err());
        assert!(call_function("log", &[Value::Integer(0)]).is_err());
    }

    #[test]
    fn a_value_is_widened_when_given_and_narrowed_only_by_a_cast() {
        assert_eq!(
            fit(Value::Integer(1), ValueType::Float),
            Ok(Value::Float(1.0))
        );
        assert!(fit(Value::Float(2.7), INT).is_err());
        assert_eq!(cast(Value::Float(2.7), INT), Ok(Value::Integer(2)));
        assert_eq!(cast(Value::Float(-2.7), INT), Ok(Value::Integer(-2)));
        assert!(cast(Value::Float(-2.7), UINT).is_err());
        assert!(cast(Value::Float(1e300), INT).is_err());
        assert_eq!(
            cast(Value::Integer(3), ValueType::Boolean),
            Ok(Value::Boolean(true))
        );
    }

    #[test]
    fn durations_are_equal_in_whichever_unit_they_were_written() {
        // `0.1us` and `100ns`: a tenth of a thousand nanoseconds.
        let (tenth, hundred) = (Value::Duration(0.1 * 1e3), Value::Duration(100.0));

        assert_eq!(
            apply_binary(BinaryOperator::Equal, tenth, hundred),
            Ok(Value::Boolean(true))
        );
        assert_eq!(
            apply_binary(BinaryOperator::Divide, tenth, hundred),
            Ok(Value::Float(1.0))
        );
        assert!(apply_binary(BinaryOperator::Less, tenth, Value::Integer(1)).is_err());
        assert!(apply_binary(BinaryOperator::Multiply, tenth, hundred).is_err());
    }

    #[test]
    fn numbers_compare_whichever_kind_they_are() {
        let is_less = |lhs, rhs| apply_binary(BinaryOperator::Less, lhs, rhs);

        assert_eq!(
            is_less(Value::Integer(1), Value::Float(1.5)),
            Ok(Value::Boolean(true))
        );
        assert_eq!(
            is_less(Value::Integer(2), Value::Integer(2)),
            Ok(Value::Boolean(false))
        );
        assert!(is_less(Value::Boolean(true), Value::Integer(2)).is_err());
    }

    #[test]
    fn minus_zero_is_zero() {
        let compare = |op| apply_binary(op, Value::Float(-0.0), Value::Integer(0));

        assert_eq!(compare(BinaryOperator::Equal), Ok(Value::Boolean(true)));
        assert_eq!(compare(BinaryOperator::Less), Ok(Value::Boolean(false)));
    }

    #[test]
    fn the_functions_and_constants_of_the_language_are_known() {
        let half_turn = Value::Float(get_constant("π").expect("a constant"));

        assert_eq!(call_function("cos", &[half_turn]), Ok(Value::Float(-1.0)));
        assert_eq!(
            call_function("mod", &[Value::Integer(7), Value::Integer(4)]),
            Ok(Value::Integer(3))
        );
        assert_eq!(get_constant("tau"), get_constant("τ"));
        assert!(call_function("cosine", &[half_turn]).is_err());
    }

    #[test]
    fn a_sized_integer_wraps_around() {
        let int8 = ValueType::Integer { bits: Some(8) };
        let uint8 = ValueType::UnsignedInteger { bits: Some(8) };
        let cases = [
            (int8, 127, 127),
            (int8, 128, -128),
            (int8, -129, 127),
            (int8, 256, 0),
            (uint8, 255, 255),
            (uint8, 256, 0),
            (uint8, -1, 255),
            (ValueType::UnsignedInteger { bits: Some(63) }, -1, i64::MAX),
        ];

        for (value_type, given, kept) in cases {
            assert_eq!(
                fit(Value::Integer(given), value_type),
                Ok(Value::Integer(kept)),
                "{given}"
            );
        }
        assert_eq!(cast(Value::Float(300.9), uint8), Ok(Value::Integer(44)));
    }

    #[test]
    fn bits_hold_what_fits_in_them_and_nothing_else() {
        let two_bits = ValueType::Bits { count: 2 };

        assert_eq!(fit(Value::Integer(3), two_bits), Ok(Value::Integer(3)));
        assert!(fit(Value::Integer(4), two_bits).is_err());
        assert!(fit(Value::Boolean(true), two_bits).is_err());
        assert_eq!(cast(Value::Boolean(true), two_bits), Ok(Value::Integer(1)));
    }

    #[test]
    fn bits_keep_the_lowest_bits_of_a_number_below_zero_and_of_a_change() {
        let two_bits = ValueType::Bits { count: 2 };
        let (one, three) = (Value::Integer(1), Value::Integer(3));

        // `!2` is every bit but the second, which is -3.
        assert_eq!(fit(Value::Integer(!2), two_bits), Ok(Value::Integer(1)));
        assert_eq!(
            apply_to_stored(BinaryOperator::ShiftLeft, three, one, two_bits),
            Ok(Value::Integer(2))
        );
        assert_eq!(
            apply_to_stored(BinaryOperator::Add, three, one, two_bits),
            Ok(Value::Integer(0))
        );
    }
}
