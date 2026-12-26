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

//! The inputs of a program, `input float theta;`, and the values they are given.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, IOKeyword, Identifier,
    Program, Statement, StatementKind, UnaryOperator,
};

use crate::errors::{NOWHERE, get_invalid, get_unsupported};

/// The largest whole number a float holds exactly: 2 to the power 53.
const MAX_WHOLE_FLOAT: f64 = 9_007_199_254_740_992.0;

/// The names of the inputs a program has that are yet to be given a value, in the order
/// they are declared.
pub fn get_input_names(program: &Program) -> Vec<String> {
    let mut names = Vec::new();
    for statement in &program.statements {
        if let Some((_, name)) = get_input(statement) {
            names.push(name.name.clone());
        }
    }
    names
}

/// A program with its inputs given values: `input float theta;` becomes
/// `const float theta = 0.5;`.
///
/// An input that `values` does not name stays an input, to be given a value later. An integer
/// is given as a whole number, and a `bool` or a `bit` as 0 or 1.
pub fn bind_inputs(program: &Program, values: &[(&str, f64)]) -> Result<Program> {
    check_are_inputs(program, values)?;
    let mut bound = program.clone();
    for statement in &mut bound.statements {
        let Some((classical_type, name)) = get_input(statement) else {
            continue;
        };
        let Some(value) = find_value(values, &name.name) else {
            continue;
        };
        statement.kind = StatementKind::ConstantDeclaration {
            classical_type: classical_type.clone(),
            identifier: name.clone(),
            init_expression: ast::Value::Expression(get_literal(classical_type, name, value)?),
        };
    }
    Ok(bound)
}

/// The type and the name of the input a statement declares, if it declares one.
fn get_input(statement: &Statement) -> Option<(&ClassicalType, &Identifier)> {
    match &statement.kind {
        StatementKind::IODeclaration {
            io_identifier: IOKeyword::Input,
            classical_type,
            identifier,
        } => Some((classical_type, identifier)),
        _ => None,
    }
}

fn find_value(values: &[(&str, f64)], name: &str) -> Option<f64> {
    for (input, value) in values {
        if *input == name {
            return Some(*value);
        }
    }
    None
}

/// Refuses a value for what is no input of the program, and two values for one input.
fn check_are_inputs(program: &Program, values: &[(&str, f64)]) -> Result<()> {
    let names = get_input_names(program);
    for (place, (input, _)) in values.iter().enumerate() {
        if !names.iter().any(|name| name == input) {
            let message = format!("the program has no input named '{input}' to give a value");
            return Err(get_invalid(NOWHERE, message));
        }
        let is_given_before = values[..place].iter().any(|(earlier, _)| earlier == input);
        if is_given_before {
            let message = format!("the input '{input}' is given a value twice");
            return Err(get_invalid(NOWHERE, message));
        }
    }
    Ok(())
}

/// A value as the program would write it for an input of a type.
fn get_literal(
    classical_type: &ClassicalType,
    name: &Identifier,
    value: f64,
) -> Result<Expression> {
    let input = &name.name;
    match &classical_type.kind {
        ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. } => {
            if !value.is_finite() {
                let message = format!("the input '{input}' is given {value}, which is no number");
                return Err(get_invalid(name.span, message));
            }
            Ok(get_signed(
                ExpressionKind::FloatLiteral { value: value.abs() },
                value,
            ))
        }
        ClassicalTypeKind::IntType { .. }
        | ClassicalTypeKind::UintType { .. }
        | ClassicalTypeKind::BitType { .. } => {
            let whole = get_whole(input, name, value)?;
            Ok(get_signed(
                ExpressionKind::IntegerLiteral { value: whole },
                value,
            ))
        }
        ClassicalTypeKind::BoolType => {
            let is_true = get_whole(input, name, value)? != 0;
            Ok(get_expression(ExpressionKind::BooleanLiteral {
                value: is_true,
            }))
        }
        _ => {
            let message = format!("the input '{input}' is of a type that is not given a value yet");
            Err(get_unsupported(classical_type.span, message))
        }
    }
}

/// The size of a whole number, without its sign.
fn get_whole(input: &str, name: &Identifier, value: f64) -> Result<u64> {
    let is_whole = value.fract() == 0.0 && value.abs() <= MAX_WHOLE_FLOAT;
    if !is_whole {
        let message = format!("the input '{input}' takes a whole number, and is given {value}");
        return Err(get_invalid(name.span, message));
    }
    Ok(value.abs() as u64)
}

/// A literal with the sign of a value: a literal is never below zero, and `-0.5` is `-` on
/// `0.5`.
fn get_signed(literal: ExpressionKind, value: f64) -> Expression {
    let literal = get_expression(literal);
    if value >= 0.0 {
        return literal;
    }
    get_expression(ExpressionKind::UnaryExpression {
        op: UnaryOperator::Negate,
        expression: Box::new(literal),
    })
}

fn get_expression(kind: ExpressionKind) -> Expression {
    Expression {
        span: NOWHERE,
        kind,
    }
}
