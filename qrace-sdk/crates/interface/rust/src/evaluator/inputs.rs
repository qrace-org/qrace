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

//! The inputs of a program, `input float theta;`, and the values they are given.

use std::collections::{BTreeMap, HashMap, HashSet};

use qrace_control::Result;
use qrace_control::qasm::ast::{
    self, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, IOKeyword,
    Identifier, Program, Statement, StatementKind, TimeUnit, UnaryOperator,
};

use crate::evaluator::errors::{NOWHERE, get_invalid, get_unsupported};
use crate::evaluator::evaluate::get_input_array_sizes;

/// The largest whole number a float holds exactly: 2 to the power 53.
const MAX_WHOLE_FLOAT: f64 = 9_007_199_254_740_992.0;

/// The names the inputs of a program that are yet to be given a value are given one by, in
/// the order the inputs are declared.
///
/// An input of one number is given by its own name. An array is given value by value, as
/// `a[0]` and `a[1]`, and a `complex` by its two parts, `real(z)` and `imag(z)`. An array
/// whose size needs another input is listed by its name until that input has a value.
pub fn get_input_names(program: &Program) -> Vec<String> {
    // What is wrong with a size is told where the inputs are checked.
    let sizes = get_input_array_sizes(program).unwrap_or_default();
    let mut names = Vec::new();
    for statement in &program.statements {
        if let Some((classical_type, name)) = get_input(statement) {
            names.extend(get_value_names(classical_type, name, &sizes));
        }
    }
    names
}

/// Refuses inputs that could not be given values: an array of no size an array may have, or
/// arrays that take too many in all.
pub fn check_inputs(program: &Program) -> Result<()> {
    get_input_array_sizes(program)?;
    Ok(())
}

/// A program with its inputs given values: `input float theta;` becomes
/// `const float theta = 0.5;`, and an array an array with those values.
///
/// An input that `values` does not name stays an input, to be given a value later. An array or
/// a `complex` is given all its values at once. An integer is given as a whole number, a `bool`
/// or a `bit` as 0 or 1, and a `duration` in seconds.
pub fn bind_inputs(program: &Program, values: &[(&str, f64)]) -> Result<Program> {
    check_given_once(values)?;
    let names: HashSet<String> = get_input_names(program).into_iter().collect();
    let (now, later): (Vec<_>, Vec<_>) = values.iter().partition(|(name, _)| names.contains(*name));
    if let (true, Some((name, _))) = (now.is_empty(), later.first()) {
        let message = format!("the program has no input named '{name}' to give a value");
        return Err(get_invalid(NOWHERE, message));
    }
    let bound = bind_named(program, &now.into_iter().collect())?;
    if later.is_empty() {
        return Ok(bound);
    }
    // An array whose size is one of the values just given has its names only now.
    bind_inputs(&bound, &later)
}

/// Gives each input the values that are named for it, if any are.
fn bind_named(program: &Program, values: &HashMap<&str, f64>) -> Result<Program> {
    let sizes = get_input_array_sizes(program)?;
    let mut bound = program.clone();
    for statement in &mut bound.statements {
        let Some((classical_type, name)) = get_input(statement) else {
            continue;
        };
        let names = get_value_names(classical_type, name, &sizes);
        let Some(given) = get_given_values(name, &names, values)? else {
            continue;
        };
        let size = sizes.get(&name.name);
        statement.kind = get_declaration(classical_type, name, size, &given)?;
    }
    // A value may have been the size of an array.
    check_inputs(&bound)?;
    Ok(bound)
}

/// Refuses two values for one input.
fn check_given_once(values: &[(&str, f64)]) -> Result<()> {
    let mut seen = HashSet::new();
    for (input, _) in values {
        if !seen.insert(input) {
            let message = format!("the input '{input}' is given a value twice");
            return Err(get_invalid(NOWHERE, message));
        }
    }
    Ok(())
}

/// The names the values of one input are given by.
fn get_value_names(
    classical_type: &ClassicalType,
    name: &Identifier,
    sizes: &BTreeMap<String, Vec<usize>>,
) -> Vec<String> {
    let mut names = vec![name.name.clone()];
    let mut element_type = classical_type;
    if let ClassicalTypeKind::ArrayType { base_type, .. } = &classical_type.kind {
        let Some(sizes) = sizes.get(&name.name) else {
            return names;
        };
        for size in sizes {
            names = add_indices(&names, *size);
        }
        element_type = base_type;
    }
    if !matches!(element_type.kind, ClassicalTypeKind::ComplexType { .. }) {
        return names;
    }
    let mut parts = Vec::with_capacity(names.len() * 2);
    for name in names {
        parts.push(format!("real({name})"));
        parts.push(format!("imag({name})"));
    }
    parts
}

/// `a` and a size of 2 give `a[0]` and `a[1]`.
fn add_indices(names: &[String], size: usize) -> Vec<String> {
    let mut indexed = Vec::with_capacity(names.len() * size);
    for name in names {
        for index in 0..size {
            indexed.push(format!("{name}[{index}]"));
        }
    }
    indexed
}

/// The values of an input, in the order of their names. None if none of them is given.
fn get_given_values(
    input: &Identifier,
    names: &[String],
    values: &HashMap<&str, f64>,
) -> Result<Option<Vec<f64>>> {
    if !names.iter().any(|name| values.contains_key(name.as_str())) {
        return Ok(None);
    }
    let mut given = Vec::with_capacity(names.len());
    for name in names {
        let Some(value) = values.get(name.as_str()) else {
            let message = format!(
                "the input '{}' takes all its values at once, and '{name}' is not given",
                input.name
            );
            return Err(get_invalid(input.span, message));
        };
        given.push(*value);
    }
    Ok(Some(given))
}

/// The declaration that takes the place of an input that has its values.
///
/// An array is declared as any array is, for OpenQASM 3 as it is read here has no `const` one.
fn get_declaration(
    classical_type: &ClassicalType,
    name: &Identifier,
    sizes: Option<&Vec<usize>>,
    values: &[f64],
) -> Result<StatementKind> {
    let ClassicalTypeKind::ArrayType { base_type, .. } = &classical_type.kind else {
        let literal = get_element(classical_type, name, values)?;
        return Ok(StatementKind::ConstantDeclaration {
            classical_type: classical_type.clone(),
            identifier: name.clone(),
            init_expression: ast::Value::Expression(literal),
        });
    };
    // An array whose size is not known is listed by its name alone, and given no values.
    let Some(sizes) = sizes else {
        let message = format!(
            "the size of the input '{}' is another input, to be given a value first",
            name.name
        );
        return Err(get_invalid(name.span, message));
    };
    let element_count: usize = sizes.iter().product();
    let mut elements = Vec::with_capacity(element_count);
    for element_values in values.chunks(values.len() / element_count) {
        elements.push(get_element(base_type, name, element_values)?);
    }
    Ok(StatementKind::ClassicalDeclaration {
        classical_type: classical_type.clone(),
        identifier: name.clone(),
        init_expression: Some(ast::Value::Expression(nest(elements, sizes))),
    })
}

/// One number, or the two parts of a `complex`, as the program would write it.
fn get_element(
    classical_type: &ClassicalType,
    name: &Identifier,
    values: &[f64],
) -> Result<Expression> {
    match values {
        [real, imaginary] => get_complex_literal(name, *real, *imaginary),
        _ => get_literal(classical_type, name, values[0]),
    }
}

/// `real + imaginary * 1im`, with each part's sign.
fn get_complex_literal(name: &Identifier, real: f64, imaginary: f64) -> Result<Expression> {
    check_is_finite(name, real)?;
    check_is_finite(name, imaginary)?;
    let real_part = ExpressionKind::FloatLiteral { value: real.abs() };
    let imaginary_part = ExpressionKind::ImaginaryLiteral {
        value: imaginary.abs(),
    };
    Ok(get_expression(ExpressionKind::BinaryExpression {
        op: BinaryOperator::Add,
        lhs: Box::new(get_signed(real_part, real)),
        rhs: Box::new(get_signed(imaginary_part, imaginary)),
    }))
}

/// The values of an array in braces, those of each dimension inside those of the one before.
fn nest(elements: Vec<Expression>, sizes: &[usize]) -> Expression {
    let [first, rest @ ..] = sizes else {
        return get_expression(ExpressionKind::ArrayLiteral { values: elements });
    };
    if rest.is_empty() {
        return get_expression(ExpressionKind::ArrayLiteral { values: elements });
    }
    let row_length = elements.len() / first;
    let mut rows = Vec::with_capacity(*first);
    for row in elements.chunks(row_length) {
        rows.push(nest(row.to_vec(), rest));
    }
    get_expression(ExpressionKind::ArrayLiteral { values: rows })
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

/// A value as the program would write it for an input of a type.
fn get_literal(
    classical_type: &ClassicalType,
    name: &Identifier,
    value: f64,
) -> Result<Expression> {
    let input = &name.name;
    match &classical_type.kind {
        ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. } => {
            check_is_finite(name, value)?;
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

/// Refuses a value that is infinite or not a number.
fn check_is_finite(name: &Identifier, value: f64) -> Result<()> {
    if value.is_finite() {
        return Ok(());
    }
    let message = format!(
        "the input '{}' is given {value}, which is no number",
        name.name
    );
    Err(get_invalid(name.span, message))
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
