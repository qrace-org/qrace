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

//! The hardware qubits of a program: `$0`, `$1`. They are declared nowhere, so the program is searched
//! for them.

use qrace_control_error::Result;
use qrace_control_qasm::ast::{
    Expression, ExpressionKind, IndexElement, IndexItem, Measurement, Operand, Program, Statement,
    StatementKind,
};
use qrace_control_qasm::get_highest_hardware_qubit;

/// How many hardware qubits a program has: one more than the highest it names, so that `$3` is
/// qubit 3. One too large for this machine is the largest number, and refused when the qubits are
/// declared.
pub(crate) fn count_hardware_qubits(program: &Program) -> Result<usize> {
    // The parser finds hardware qubits in text. Writing a statement out for it takes longer than
    // running it, so the most common ones, of which a circuit has thousands, are left out.
    let mut text = String::new();
    for statement in &program.statements {
        if !is_without_hardware_qubits(statement) {
            text += &statement.to_string();
            text.push('\n');
        }
    }
    let Some(highest) = get_highest_hardware_qubit(&text)? else {
        return Ok(0);
    };
    match usize::try_from(highest) {
        Ok(highest) => Ok(highest.saturating_add(1)),
        Err(_) => Ok(usize::MAX),
    }
}

/// Whether a statement is a gate or a measurement that plainly names no hardware qubit. One that
/// is more than that may name one, and is not looked into.
fn is_without_hardware_qubits(statement: &Statement) -> bool {
    match &statement.kind {
        StatementKind::QuantumGate {
            modifiers,
            name: _,
            arguments,
            qubits,
            duration: None,
        } => {
            modifiers.is_empty()
                && arguments.iter().all(is_plain)
                && qubits.iter().all(is_plain_operand)
        }
        StatementKind::QuantumMeasurementStatement {
            measure: Measurement::QuantumMeasurement(measurement),
            target,
        } => is_plain_operand(&measurement.qubit) && target.iter().all(is_plain_operand),
        _ => false,
    }
}

/// Whether an operand is `q`, or `q[0]` with plain expressions as its indices.
fn is_plain_operand(operand: &Operand) -> bool {
    let indexed = match operand {
        Operand::Identifier(name) => return is_plain_name(&name.name),
        Operand::IndexedIdentifier(indexed) => indexed,
    };
    is_plain_name(&indexed.name.name) && indexed.indices.iter().all(is_plain_index)
}

fn is_plain_index(index: &IndexElement) -> bool {
    let IndexElement::Items(items) = index else {
        return false;
    };
    items
        .iter()
        .all(|item| matches!(item, IndexItem::Expression(expression) if is_plain(expression)))
}

/// Whether an expression is of numbers and names alone, and none of a hardware qubit.
fn is_plain(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::Identifier { name } => is_plain_name(name),
        ExpressionKind::IntegerLiteral { .. } | ExpressionKind::FloatLiteral { .. } => true,
        ExpressionKind::UnaryExpression { expression, .. } => is_plain(expression),
        ExpressionKind::BinaryExpression { lhs, rhs, .. } => is_plain(lhs) && is_plain(rhs),
        _ => false,
    }
}

fn is_plain_name(name: &str) -> bool {
    !name.starts_with('$')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_qubits_are_found_wherever_a_program_names_them() {
        for (text, count) in [
            ("qubit[2] q; bit c; rx(-pi / 2) q[1]; c = measure q[0];", 0),
            ("U(0, 0, 0) $2;", 3),
            ("qubit q; cx q, $2;", 3),
            ("rx(f($2)) q;", 3),
            ("rx(-(1 + f($2))) q;", 3),
            ("x q[f($2)];", 3),
            ("x q[0:f($2)];", 3),
            ("x q[{0, f($2)}];", 3),
            ("pow(f($2)) @ x q;", 3),
            ("x[f($2)] q;", 3),
            ("bit c = measure $2;", 3),
            ("c = measure $2;", 3),
            ("measure q -> c[f($2)];", 3),
            ("c[f($2)] = 1;", 3),
            ("reset $2;", 3),
            ("let pair = $0 ++ $2;", 3),
            ("for int i in [0:f($2)] { x q; }", 3),
            ("if (c) { x $1; } else { x $2; }", 3),
            ("box[durationof({x $2;})] { x q; }", 3),
            ("defcal x $2 { play(d2, w); }", 3),
            ("x $99999999999999999999;", usize::MAX),
        ] {
            let program = qrace_control_qasm::parse(text).expect("a program that parses");

            assert_eq!(count_hardware_qubits(&program), Ok(count), "{text}");
        }
    }
}
