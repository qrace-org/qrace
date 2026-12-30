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

//! Conditions on bits as a program writes them.
//!
//! A cluster plays on six conditions only: any of some bits is 1, or all are, or not, or two
//! bits differ, or not. One that is any of them is written so that qrace-control sees which.

use qrace_control::qasm::ast::{BinaryOperator, Expression, ExpressionKind};
use qrace_control::{Error, ErrorKind, Result};

use crate::circuit::syntax::{get_binary, get_bool, get_member_value, get_not};
use crate::evaluator::{Condition, Register};

/// A condition as an expression: `c[0] && c[1]`.
pub(crate) fn write_condition(condition: &Condition, cregs: &[Register]) -> Result<Expression> {
    let mut bits = Vec::with_capacity(condition.clbits.len());
    for clbit in &condition.clbits {
        bits.push(find_value(cregs, *clbit)?);
    }
    write_function(&bits, &condition.holds)
}

/// An expression that is true where `holds` says, for each number the bits can make.
///
/// It is put together from the function of the bits before the last, where the last is 0 and
/// where it is 1.
fn write_function(bits: &[Expression], holds: &[bool]) -> Result<Expression> {
    let Some((last, others)) = bits.split_last() else {
        return Err(get_invalid("a condition that reads no bits"));
    };
    let (if_0, if_1) = holds.split_at(holds.len() / 2);
    if if_0 == if_1 {
        return write_function(others, if_0);
    }
    let (is_1, is_0) = (last.clone(), get_not(last.clone()));
    let expression = match (get_constant(if_0), get_constant(if_1)) {
        (Some(false), Some(_)) => is_1,
        (Some(true), Some(_)) => is_0,
        (Some(false), None) => get_and(write_function(others, if_1)?, is_1),
        (Some(true), None) => get_or(write_function(others, if_1)?, is_0),
        (None, Some(false)) => get_and(write_function(others, if_0)?, is_0),
        (None, Some(true)) => get_or(write_function(others, if_0)?, is_1),
        (None, None) if are_opposite(if_0, if_1) => write_comparison(others, if_0, if_1, is_1)?,
        (None, None) => get_or(
            get_and(write_function(others, if_0)?, is_0),
            get_and(write_function(others, if_1)?, is_1),
        ),
    };
    Ok(expression)
}

/// `rest != last` or `rest == last`, whichever has the `rest` that does not hold where all its
/// bits are 0, and so is written with fewer `!`.
fn write_comparison(
    others: &[Expression],
    if_0: &[bool],
    if_1: &[bool],
    last: Expression,
) -> Result<Expression> {
    let (op, rest) = if if_0[0] {
        (BinaryOperator::Equal, if_1)
    } else {
        (BinaryOperator::NotEqual, if_0)
    };
    let rest = write_function(others, rest)?;
    // OpenQASM compares a bit with a bit, and what an operator gives with a `bool`.
    let last = match rest.kind {
        ExpressionKind::BinaryExpression { .. } => get_bool(last),
        _ => last,
    };
    Ok(get_binary(op, rest, last))
}

/// What a function is, if it is the same for every number.
fn get_constant(holds: &[bool]) -> Option<bool> {
    let is_same = holds.iter().all(|value| *value == holds[0]);
    is_same.then_some(holds[0])
}

fn are_opposite(first: &[bool], second: &[bool]) -> bool {
    first.iter().zip(second).all(|(a, b)| a != b)
}

fn get_and(first: Expression, second: Expression) -> Expression {
    get_binary(BinaryOperator::And, first, second)
}

fn get_or(first: Expression, second: Expression) -> Expression {
    get_binary(BinaryOperator::Or, first, second)
}

fn find_value(cregs: &[Register], clbit: usize) -> Result<Expression> {
    let mut first = 0;
    for register in cregs {
        if clbit < first + register.size {
            return Ok(get_member_value(register, clbit - first));
        }
        first += register.size;
    }
    Err(get_invalid(format!(
        "there is no bit {clbit}: the circuit has {first}"
    )))
}

fn get_invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
