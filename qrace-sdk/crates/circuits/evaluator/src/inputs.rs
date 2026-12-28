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

use std::collections::{HashMap, HashSet};

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, IOKeyword, Identifier,
    Program, Statement, StatementKind, TimeUnit, UnaryOperator,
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
/// is given as a whole number, a `bool` or a `bit` as 0 or 1, and a `duration` in seconds.
pub fn bind_inputs(program: &Program, values: &[(&str, f64)]) -> Result<Program> {
    let values = get_values_by_name(program, values)?;
    let mut bound = program.clone();
    for statement in &mut bound.statements {
        let Some((classical_type, name)) = get_input(statement) else {
            continue;
        };
        let Some(value) = values.get(name.name.as_str()) else {
            continue;
        };
        statement.kind = StatementKind::ConstantDeclaration {
            classical_type: classical_type.clone(),
            identifier: name.clone(),
            init_expression: ast::Value::Expression(get_literal(classical_type, name, *value)?),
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

/// The value of each input. A value for what is no input of the program is refused, and so are
/// two values for one input.
fn get_values_by_name<'a>(
    program: &Program,
    values: &[(&'a str, f64)],
) -> Result<HashMap<&'a str, f64>> {
    let names: HashSet<String> = get_input_names(program).into_iter().collect();
    let mut values_by_name = HashMap::new();
    for (input, value) in values {
        if !names.contains(*input) {
            let message = format!("the program has no input named '{input}' to give a value");
            return Err(get_invalid(NOWHERE, message));
        }
        if values_by_name.insert(*input, *value).is_some() {
            let message = format!("the input '{input}' is given a value twice");
            return Err(get_invalid(NOWHERE, message));
        }
    }
    Ok(values_by_name)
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
        ClassicalTypeKind::DurationType => {
            if !value.is_finite() || value < 0.0 {
                let message = format!("the input '{input}' takes seconds, and is given {value}");
                return Err(get_invalid(name.span, message));
            }
            Ok(get_expression(ExpressionKind::DurationLiteral {
                value,
                unit: TimeUnit::S,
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
    if value.fract() != 0.0 || !value.is_finite() {
        let message = format!("the input '{input}' takes a whole number, and is given {value}");
        return Err(get_invalid(name.span, message));
    }
    if value.abs() > MAX_WHOLE_FLOAT {
        let message = format!(
            "the input '{input}' is given {value}, and past 2 to the power 53 a value given here \
             is not told from the whole numbers beside it"
        );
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
