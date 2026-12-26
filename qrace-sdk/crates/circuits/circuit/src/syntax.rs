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

//! The statements a circuit adds to its program, as nodes of the syntax tree.

use alqontrol_evaluator::Register;
use rfqontrol_qasm::ast::{
    ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, IndexedIdentifier, Measurement, Operand, Program, QuantumMeasurement, Span,
    Statement, StatementKind, TimeUnit, UnaryOperator,
};

/// The place of what a circuit builds: it is in no text.
pub(crate) const NOWHERE: Span = Span {
    start_line: 0,
    start_column: 0,
    end_line: 0,
    end_column: 0,
};

/// `include "filename";`
pub(crate) fn get_include(filename: &str) -> Statement {
    get_statement(StatementKind::Include {
        filename: filename.to_owned(),
    })
}

/// `qubit[size] name;`
pub(crate) fn get_qubit_declaration(register: &Register) -> Statement {
    get_statement(StatementKind::QubitDeclaration {
        qubit: get_identifier(&register.name),
        size: Some(get_integer(register.size)),
    })
}

/// `bit[size] name;`
pub(crate) fn get_bit_declaration(register: &Register) -> Statement {
    let size = Box::new(get_integer(register.size));
    let bits = ClassicalType {
        span: NOWHERE,
        kind: ClassicalTypeKind::BitType { size: Some(size) },
    };
    get_statement(StatementKind::ClassicalDeclaration {
        classical_type: bits,
        identifier: get_identifier(&register.name),
        init_expression: None,
    })
}

/// `name(params) qubits;`
pub(crate) fn get_gate(name: &str, params: &[f64], qubits: Vec<Operand>) -> Statement {
    get_statement(StatementKind::QuantumGate {
        modifiers: Vec::new(),
        name: get_identifier(name),
        arguments: params.iter().map(|param| get_float(*param)).collect(),
        qubits,
        duration: None,
    })
}

/// `clbit = measure qubit;`
pub(crate) fn get_measurement(qubit: Operand, clbit: Operand) -> Statement {
    let measure = Measurement::QuantumMeasurement(QuantumMeasurement {
        span: NOWHERE,
        qubit,
    });
    get_statement(StatementKind::QuantumMeasurementStatement {
        measure,
        target: Some(clbit),
    })
}

/// `reset qubit;`
pub(crate) fn get_reset(qubit: Operand) -> Statement {
    get_statement(StatementKind::QuantumReset { qubits: qubit })
}

/// `barrier qubits;`
pub(crate) fn get_barrier(qubits: Vec<Operand>) -> Statement {
    get_statement(StatementKind::QuantumBarrier { qubits })
}

/// `delay[duration unit] qubits;`
pub(crate) fn get_delay(duration: f64, unit: TimeUnit, qubits: Vec<Operand>) -> Statement {
    let duration = get_expression(ExpressionKind::DurationLiteral {
        value: duration,
        unit,
    });
    get_statement(StatementKind::DelayInstruction { duration, qubits })
}

/// A member of a register as a program names it: `q[1]`, or `q` for one declared alone.
pub(crate) fn get_member(register: &Register, place: usize) -> Operand {
    let name = get_identifier(&register.name);
    if !register.is_indexed {
        return Operand::Identifier(name);
    }
    let index = IndexItem::Expression(get_integer(place));
    Operand::IndexedIdentifier(IndexedIdentifier {
        span: NOWHERE,
        name,
        indices: vec![IndexElement::Items(vec![index])],
    })
}

/// Whether a program can use a text as a name: the parser reads `qubit name;` as one qubit of
/// that name. It does not for a keyword, as `if`, nor for text that is more than a name.
pub(crate) fn is_name(text: &str) -> bool {
    let Ok(program) = rfqontrol_qasm::parse(&format!("qubit {text};")) else {
        return false;
    };
    match program.statements.as_slice() {
        [statement] => get_declared_name(statement) == Some(text),
        _ => false,
    }
}

/// The names a program declares outside every block: its qubits, bits, variables, constants,
/// gates and subroutines.
pub(crate) fn get_declared_names(program: &Program) -> Vec<&str> {
    let mut names = Vec::new();
    for statement in &program.statements {
        if let Some(name) = get_declared_name(statement) {
            names.push(name);
        }
    }
    names
}

/// The name a statement declares, if it declares one.
fn get_declared_name(statement: &Statement) -> Option<&str> {
    let name = match &statement.kind {
        StatementKind::QubitDeclaration { qubit, .. } => qubit,
        StatementKind::ClassicalDeclaration { identifier, .. }
        | StatementKind::ConstantDeclaration { identifier, .. }
        | StatementKind::IODeclaration { identifier, .. } => identifier,
        StatementKind::AliasStatement { target, .. } => target,
        StatementKind::QuantumGateDefinition { name, .. }
        | StatementKind::SubroutineDefinition { name, .. }
        | StatementKind::ExternDeclaration { name, .. } => name,
        _ => return None,
    };
    Some(&name.name)
}

fn get_statement(kind: StatementKind) -> Statement {
    Statement {
        span: NOWHERE,
        annotations: Vec::new(),
        kind,
    }
}

fn get_identifier(name: &str) -> Identifier {
    Identifier {
        span: NOWHERE,
        name: name.to_owned(),
    }
}

fn get_integer(value: usize) -> Expression {
    get_expression(ExpressionKind::IntegerLiteral {
        value: value as u64,
    })
}

/// A number as the tree has it: a literal is never below zero, and `-0.5` is `-` on `0.5`.
fn get_float(value: f64) -> Expression {
    let literal = get_expression(ExpressionKind::FloatLiteral { value: value.abs() });
    if value.is_sign_positive() {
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
