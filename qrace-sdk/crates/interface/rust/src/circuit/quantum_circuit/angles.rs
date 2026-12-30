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

use qrace_control::Result;
use qrace_control::qasm::ast::{Expression, ExpressionKind, StatementKind};

use super::{
    QuantumCircuit, check_are_distinct, check_counts, check_is_name, get_invalid, get_operands,
};
use crate::circuit::syntax::{self, NOWHERE};
use crate::evaluator::{get_input_names, get_standard_gate, is_constant};

impl QuantumCircuit {
    /// Applies a gate whose angles are written as OpenQASM 3 writes them: `&["theta"]`, or
    /// `&["2 * theta + pi / 2"]`.
    ///
    /// A name that the program does not have is a new parameter of the circuit, as Qiskit's
    /// `Parameter("theta")` is.
    pub fn append_expressions(
        &mut self,
        name: &str,
        params: &[&str],
        qubits: &[usize],
    ) -> Result<()> {
        self.check_sizes_are_known()?;
        check_is_name(name)?;
        check_are_distinct(name, qubits)?;
        check_counts(name, params.len(), qubits.len())?;
        let operands = get_operands(&self.qregs, qubits)?;
        let mut angles = Vec::with_capacity(params.len());
        for param in params {
            angles.push(read_angle(param)?);
        }
        let names = self.get_new_names(&angles)?;
        self.add(syntax::get_gate_of(name, angles, operands))?;
        self.declare_parameters(names);
        Ok(())
    }

    /// The names that angles use and the program does not have, each once.
    fn get_new_names(&self, angles: &[Expression]) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for name in angles.iter().flat_map(get_names_used) {
            // `to_owned` makes a `String`, which is what the lists have, of a borrowed text.
            let name = name.to_owned();
            if self.qregs.iter().any(|register| register.name == name) {
                return Err(get_invalid(format!("'{name}' is a qubit, and no angle")));
            }
            if names.contains(&name) || self.has_name(&name) {
                continue;
            }
            check_is_parameter_name(&name)?;
            names.push(name);
        }
        Ok(names)
    }

    /// Whether an angle can use a name as it is. The parameters are looked at first: they are few,
    /// and the statements of a program may be many.
    fn has_name(&self, name: &str) -> bool {
        self.parameters.iter().any(|parameter| parameter == name)
            || is_constant(name)
            || syntax::get_declared_names(&self.program).contains(&name)
    }

    /// Declares parameters after the inputs and the includes that the program starts with.
    fn declare_parameters(&mut self, names: Vec<String>) {
        if names.is_empty() {
            return;
        }
        let is_at_the_start = |kind: &StatementKind| {
            matches!(
                kind,
                StatementKind::Include { .. } | StatementKind::IODeclaration { .. }
            )
        };
        let statements = &mut self.program.statements;
        let place = statements
            .iter()
            .take_while(|statement| is_at_the_start(&statement.kind))
            .count();
        let inputs = names.iter().map(|name| syntax::get_float_input(name));
        // `splice` puts statements at a place in the list, which moves what is after it once.
        statements.splice(place..place, inputs);
        self.parameters = get_input_names(&self.program);
    }
}

/// The angle a text says.
fn read_angle(text: &str) -> Result<Expression> {
    let refuse = |why: &str| get_invalid(format!("the angle '{text}' {why}"));
    let mut program = qrace_control::qasm::parse(&format!("{text};"))
        .map_err(|error| refuse(&format!("cannot be read: {}", error.message)))?;
    let statement = program.statements.pop();
    // `Some(..)` with a pattern inside: a statement there is, which is an expression.
    let Some(StatementKind::ExpressionStatement { mut expression }) =
        statement.map(|statement| statement.kind)
    else {
        return Err(refuse("is no expression"));
    };
    if !program.statements.is_empty() || !is_angle(&expression) {
        return Err(refuse(
            "is not made of numbers, names, operators and functions alone",
        ));
    }
    remove_places(&mut expression);
    Ok(expression)
}

fn is_angle(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::Identifier { .. }
        | ExpressionKind::IntegerLiteral { .. }
        | ExpressionKind::FloatLiteral { .. } => true,
        ExpressionKind::UnaryExpression { expression, .. } => is_angle(expression),
        ExpressionKind::BinaryExpression { lhs, rhs, .. } => is_angle(lhs) && is_angle(rhs),
        ExpressionKind::FunctionCall { arguments, .. } => arguments.iter().all(is_angle),
        _ => false,
    }
}

/// The names of the variables an angle uses, from left to right.
fn get_names_used(angle: &Expression) -> Vec<&str> {
    match &angle.kind {
        ExpressionKind::Identifier { name } => vec![name],
        ExpressionKind::UnaryExpression { expression, .. } => get_names_used(expression),
        ExpressionKind::BinaryExpression { lhs, rhs, .. } => {
            let mut names = get_names_used(lhs);
            names.extend(get_names_used(rhs));
            names
        }
        ExpressionKind::FunctionCall { arguments, .. } => {
            arguments.iter().flat_map(get_names_used).collect()
        }
        _ => Vec::new(),
    }
}

/// Forgets where in its text an angle was: the circuit's program has it elsewhere.
fn remove_places(angle: &mut Expression) {
    angle.span = NOWHERE;
    match &mut angle.kind {
        ExpressionKind::UnaryExpression { expression, .. } => remove_places(expression),
        ExpressionKind::BinaryExpression { lhs, rhs, .. } => {
            remove_places(lhs);
            remove_places(rhs);
        }
        ExpressionKind::FunctionCall { name, arguments } => {
            name.span = NOWHERE;
            arguments.iter_mut().for_each(remove_places);
        }
        _ => {}
    }
}

fn check_is_parameter_name(name: &str) -> Result<()> {
    if get_standard_gate(name).is_some() {
        return Err(get_invalid(format!(
            "'{name}' is a gate, and cannot be the name of a parameter"
        )));
    }
    if name.starts_with('$') {
        return Err(get_invalid(format!("'{name}' is a qubit, and no angle")));
    }
    // What a language writes for a number that is too large, or none: a caller that turns numbers
    // into text means no parameter by it.
    let is_no_number = ["inf", "infinity", "nan"]
        .iter()
        .any(|word| name.eq_ignore_ascii_case(word));
    if is_no_number {
        return Err(get_invalid(format!("'{name}' is no angle")));
    }
    Ok(())
}
