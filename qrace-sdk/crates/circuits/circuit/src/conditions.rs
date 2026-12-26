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

//! Conditions on bits as a program writes them.
//!
//! A cluster plays on six conditions only: any of some bits is 1, or all are, or not, or two
//! bits differ, or not. One that is any of them is written so that rfqontrol sees which.

use alqontrol_evaluator::{Condition, Register};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{BinaryOperator, Expression};

use crate::syntax::{get_binary, get_member_value, get_not};

/// A condition as an expression: `c[0] && c[1]`.
pub(crate) fn write_condition(condition: &Condition, cregs: &[Register]) -> Result<Expression> {
    let mut bits = Vec::with_capacity(condition.clbits.len());
    for clbit in &condition.clbits {
        bits.push(find_value(cregs, *clbit)?);
    }
    if let [first, second] = bits.as_slice() {
        // Whether it holds for 00, 01, 10 and 11.
        let comparison = match condition.holds.as_slice() {
            [false, true, true, false] => Some(BinaryOperator::NotEqual),
            [true, false, false, true] => Some(BinaryOperator::Equal),
            _ => None,
        };
        if let Some(op) = comparison {
            return Ok(get_binary(op, first.clone(), second.clone()));
        }
    }
    let numbers_that_hold = find_numbers(condition, true);
    let numbers_that_do_not = find_numbers(condition, false);
    if let [number] = numbers_that_do_not.as_slice() {
        // It holds if any bit is not what it is in the one number.
        let others = !*number;
        return join(BinaryOperator::Or, get_bits_as_in(&bits, others));
    }
    let mut cases = Vec::with_capacity(numbers_that_hold.len());
    for number in numbers_that_hold {
        cases.push(join(BinaryOperator::And, get_bits_as_in(&bits, number))?);
    }
    join(BinaryOperator::Or, cases)
}

/// The numbers its bits make for which a condition holds, or does not.
fn find_numbers(condition: &Condition, is_held: bool) -> Vec<usize> {
    let mut numbers = Vec::new();
    for (number, holds) in condition.holds.iter().enumerate() {
        if *holds == is_held {
            numbers.push(number);
        }
    }
    numbers
}

/// Each bit, or its opposite where a number has a 0: `c[0]` and `!c[1]` for 1.
fn get_bits_as_in(bits: &[Expression], number: usize) -> Vec<Expression> {
    let mut expressions = Vec::with_capacity(bits.len());
    for (place, bit) in bits.iter().enumerate() {
        let is_one = number >> place & 1 == 1;
        expressions.push(if is_one {
            bit.clone()
        } else {
            get_not(bit.clone())
        });
    }
    expressions
}

/// `a op b op c`
fn join(op: BinaryOperator, expressions: Vec<Expression>) -> Result<Expression> {
    expressions
        .into_iter()
        .reduce(|joined, next| get_binary(op, joined, next))
        .ok_or_else(|| get_invalid("a condition that never holds, or reads no bits"))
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
