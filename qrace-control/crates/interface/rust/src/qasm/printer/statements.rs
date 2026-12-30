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

//! Statements: each on a line of its own, after its annotations.

mod calibrations;
mod declarations;
mod flow;
mod quantum;

use super::Printer;
use crate::qasm::ast::{Annotation, Statement, StatementKind};
use crate::qasm::operators::get_assignment_text;

impl Printer {
    /// A statement and its annotations, each on a line of its own.
    pub(super) fn write_statement(&mut self, statement: &Statement) {
        let place = self.layout.begin_statement(statement);
        self.start_line(place);
        for annotation in &statement.annotations {
            self.write_indent();
            self.write_annotation(annotation);
            self.write("\n");
        }
        self.write_indent();
        self.write_statement_kind(&statement.kind);
        self.end_line(place);
    }

    /// `@keyword command`
    fn write_annotation(&mut self, annotation: &Annotation) {
        self.write("@");
        self.write(&annotation.keyword);
        if let Some(command) = &annotation.command {
            self.write(" ");
            self.write(command);
        }
    }

    /// The statement itself, without annotations, indent or line break.
    fn write_statement_kind(&mut self, kind: &StatementKind) {
        match kind {
            StatementKind::Pragma { command } => self.write(&format!("pragma {command}")),
            StatementKind::CompoundStatement { statements } => self.write_block(statements),
            StatementKind::Include { filename } => self.write_named_text("include", filename),
            StatementKind::ExpressionStatement { expression } => {
                self.write_expression(expression);
                self.write(";");
            }
            StatementKind::QubitDeclaration { qubit, size } => {
                self.write_qubit_declaration(qubit, size.as_ref());
            }
            StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                body,
            } => self.write_gate_definition(name, arguments, qubits, body),
            StatementKind::ExternDeclaration {
                name,
                arguments,
                return_type,
            } => self.write_extern(name, arguments, return_type.as_ref()),
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            } => self.write_gate(modifiers, name, arguments, qubits, duration.as_ref()),
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                qubits,
            } => self.write_phase(modifiers, argument, qubits),
            StatementKind::QuantumNop { operands } => self.write_on_operands("nop", operands),
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.write_measurement_statement(measure, target.as_ref());
            }
            StatementKind::QuantumBarrier { qubits } => self.write_on_operands("barrier", qubits),
            StatementKind::QuantumReset { qubits } => {
                self.write("reset ");
                self.write_operand(qubits);
                self.write(";");
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.write_declaration(classical_type, identifier, init_expression.as_ref()),
            StatementKind::IODeclaration {
                io_identifier,
                classical_type,
                identifier,
            } => self.write_io_declaration(*io_identifier, classical_type, identifier),
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                self.write("const ");
                self.write_declaration(classical_type, identifier, Some(init_expression));
            }
            StatementKind::CalibrationGrammarDeclaration { name } => {
                self.write_named_text("defcalgrammar", name);
            }
            StatementKind::CalibrationStatement { body } => {
                self.write("cal ");
                self.write_block(body);
            }
            StatementKind::CalibrationDefinition {
                name,
                arguments,
                qubits,
                return_type,
                body,
            } => {
                self.write_calibration_definition(
                    name,
                    arguments,
                    qubits,
                    return_type.as_ref(),
                    body,
                );
            }
            StatementKind::SubroutineDefinition {
                name,
                arguments,
                body,
                return_type,
            } => self.write_subroutine(name, arguments, return_type.as_ref(), body),
            StatementKind::ReturnStatement { expression } => {
                self.write_return(expression.as_ref());
            }
            StatementKind::BreakStatement => self.write("break;"),
            StatementKind::ContinueStatement => self.write("continue;"),
            StatementKind::EndStatement => self.write("end;"),
            StatementKind::BranchingStatement {
                condition,
                if_block,
                else_block,
            } => self.write_if(condition, if_block, else_block),
            StatementKind::WhileLoop {
                while_condition,
                block,
            } => self.write_while(while_condition, block),
            StatementKind::ForInLoop {
                classical_type,
                identifier,
                set_declaration,
                block,
            } => self.write_for(classical_type, identifier, set_declaration, block),
            StatementKind::SwitchStatement {
                target,
                cases,
                default,
            } => self.write_switch(target, cases, default.as_ref()),
            StatementKind::DelayInstruction { duration, qubits } => {
                self.write("delay");
                self.write_designator(duration);
                self.write_on_operands("", qubits);
            }
            StatementKind::Box { duration, body } => {
                self.write("box");
                self.write_optional_designator(duration.as_ref());
                self.write(" ");
                self.write_block(body);
            }
            StatementKind::AliasStatement { target, value } => {
                self.write(&format!("let {} = ", target.name));
                self.write_expression(value);
                self.write(";");
            }
            StatementKind::ClassicalAssignment { lvalue, op, rvalue } => {
                self.write_operand(lvalue);
                self.write(&format!(" {} ", get_assignment_text(*op)));
                self.write_expression(rvalue);
                self.write(";");
            }
        }
    }

    /// `include "file";` or `defcalgrammar "name";`
    fn write_named_text(&mut self, keyword: &str, text: &str) {
        let quote = if text.contains('"') { '\'' } else { '"' };
        self.write(&format!("{keyword} {quote}{text}{quote};"));
    }
}
