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

//! The statements a circuit adds to its program, as nodes of the syntax tree.

use qrace_control::qasm::ast::{
    AssignmentOperator, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression,
    ExpressionKind, GateModifierName, IOKeyword, Identifier, IndexElement, IndexItem,
    IndexedIdentifier, Measurement, Operand, Program, QuantumGateModifier, QuantumMeasurement,
    Span, Statement, StatementKind, TimeUnit, UnaryOperator,
};
use qrace_sdk_evaluator::Register;

/// The place of what a circuit builds: it is in no text.
pub(crate) const NOWHERE: Span = Span {
    start_line: 0,
    start_column: 0,
    end_line: 0,
    end_column: 0,
};

/// How many controls a gate has: `ctrl(closed) @ negctrl(open) @`. They come first among its
/// qubits, those that must be 1 before those that must be 0.
#[derive(Debug, Clone, Default)]
pub(crate) struct Controls {
    pub(crate) closed: usize,
    pub(crate) open: usize,
}

/// `include "filename";`
pub(crate) fn get_include(filename: &str) -> Statement {
    get_statement(StatementKind::Include {
        filename: filename.to_owned(),
    })
}

/// `qubit[size] name;`, or `qubit name;`
pub(crate) fn get_qubit_declaration(register: &Register) -> Statement {
    get_statement(StatementKind::QubitDeclaration {
        qubit: get_identifier(&register.name),
        size: get_size_expression(register),
    })
}

/// `bit[size] name;`, or `bit name;`
pub(crate) fn get_bit_declaration(register: &Register) -> Statement {
    let bits = ClassicalType {
        span: NOWHERE,
        kind: ClassicalTypeKind::BitType {
            size: get_size_expression(register).map(Box::new),
        },
    };
    get_statement(StatementKind::ClassicalDeclaration {
        classical_type: bits,
        identifier: get_identifier(&register.name),
        init_expression: None,
    })
}

/// `name(params) qubits;`
pub(crate) fn get_gate(name: &str, params: &[f64], qubits: Vec<Operand>) -> Statement {
    get_controlled_gate(name, params, &Controls::default(), qubits)
}

/// `name(angles) qubits;`, with angles that may have parameters in them.
pub(crate) fn get_gate_of(name: &str, angles: Vec<Expression>, qubits: Vec<Operand>) -> Statement {
    get_statement(StatementKind::QuantumGate {
        modifiers: Vec::new(),
        name: get_identifier(name),
        arguments: angles,
        qubits,
        duration: None,
    })
}

/// `input float name;`
pub(crate) fn get_float_input(name: &str) -> Statement {
    get_statement(StatementKind::IODeclaration {
        io_identifier: IOKeyword::Input,
        classical_type: ClassicalType {
            span: NOWHERE,
            kind: ClassicalTypeKind::FloatType { size: None },
        },
        identifier: get_identifier(name),
    })
}

/// `ctrl(2) @ negctrl(1) @ name(params) qubits;`
pub(crate) fn get_controlled_gate(
    name: &str,
    params: &[f64],
    controls: &Controls,
    qubits: Vec<Operand>,
) -> Statement {
    get_statement(StatementKind::QuantumGate {
        modifiers: get_modifiers(controls),
        name: get_identifier(name),
        arguments: params.iter().map(|param| get_float(*param)).collect(),
        qubits,
        duration: None,
    })
}

/// `gphase(angle);`, or `ctrl(2) @ gphase(angle) qubits;`
pub(crate) fn get_phase(angle: f64, controls: &Controls, qubits: Vec<Operand>) -> Statement {
    get_statement(StatementKind::QuantumPhase {
        modifiers: get_modifiers(controls),
        argument: get_float(angle),
        qubits,
    })
}

/// `clbit = 1;`
pub(crate) fn get_bit_assignment(clbit: Operand, value: bool) -> Statement {
    get_statement(StatementKind::ClassicalAssignment {
        lvalue: clbit,
        op: AssignmentOperator::Assign,
        rvalue: get_integer(usize::from(value)),
    })
}

/// `clbit = measure qubit;`, or `measure qubit;`
pub(crate) fn get_measurement(qubit: Operand, clbit: Option<Operand>) -> Statement {
    let measure = Measurement::QuantumMeasurement(QuantumMeasurement {
        span: NOWHERE,
        qubit,
    });
    get_statement(StatementKind::QuantumMeasurementStatement {
        measure,
        target: clbit,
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

/// `if (condition) { if_block } else { else_block }`
pub(crate) fn get_branch(
    condition: Expression,
    if_block: Vec<Statement>,
    else_block: Vec<Statement>,
) -> Statement {
    get_statement(StatementKind::BranchingStatement {
        condition,
        if_block,
        else_block,
    })
}

/// The value of a member of a register: `c[1]`, or `c`.
pub(crate) fn get_member_value(register: &Register, place: usize) -> Expression {
    let name = get_expression(ExpressionKind::Identifier {
        name: register.name.clone(),
    });
    if !register.is_indexed {
        return name;
    }
    let index = IndexItem::Expression(get_integer(place));
    get_expression(ExpressionKind::IndexExpression {
        collection: Box::new(name),
        index: IndexElement::Items(vec![index]),
    })
}

/// `!value`
pub(crate) fn get_not(value: Expression) -> Expression {
    get_expression(ExpressionKind::UnaryExpression {
        op: UnaryOperator::Not,
        expression: Box::new(value),
    })
}

/// `bool(value)`
pub(crate) fn get_bool(value: Expression) -> Expression {
    get_expression(ExpressionKind::Cast {
        classical_type: Box::new(ClassicalType {
            span: NOWHERE,
            kind: ClassicalTypeKind::BoolType,
        }),
        argument: Box::new(value),
    })
}

/// `lhs op rhs`
pub(crate) fn get_binary(op: BinaryOperator, lhs: Expression, rhs: Expression) -> Expression {
    get_expression(ExpressionKind::BinaryExpression {
        op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    })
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
    let Ok(program) = qrace_control::qasm::parse(&format!("qubit {text};")) else {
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

/// The size a register is declared with, if it has one.
fn get_size_expression(register: &Register) -> Option<Expression> {
    if register.is_indexed {
        Some(get_integer(register.size))
    } else {
        None
    }
}

/// `ctrl(closed) @ negctrl(open) @`, without what there are none of.
fn get_modifiers(controls: &Controls) -> Vec<QuantumGateModifier> {
    let kinds = [
        (GateModifierName::Ctrl, controls.closed),
        (GateModifierName::Negctrl, controls.open),
    ];
    let mut modifiers = Vec::new();
    for (modifier, count) in kinds {
        if count > 0 {
            modifiers.push(QuantumGateModifier {
                span: NOWHERE,
                modifier,
                argument: Some(get_integer(count)),
            });
        }
    }
    modifiers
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
