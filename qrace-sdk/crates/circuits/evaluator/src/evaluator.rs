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

//! Walks the statements of a program, and writes down what they do.

mod declarations;
mod expressions;
mod flow;
mod quantum;

use std::collections::BTreeMap;

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{Program, QuantumGateModifier, Span, Statement, StatementKind};

use crate::errors::get_unsupported;
use crate::evaluation::{Evaluation, Instruction, Register, Registers};
use crate::scopes::Scopes;

/// The most instructions a program may come to: more than a circuit that can be simulated has,
/// and few enough to fit in memory.
const MAX_INSTRUCTIONS: usize = 10_000_000;
/// The most times the bodies of loops are run in all. A loop that never ends stops here.
const MAX_LOOP_PASSES: u64 = 100_000_000;
/// The most qubits a program may have, and the most bits.
const MAX_REGISTER_MEMBERS: usize = 1 << 16;
/// How deep a gate may apply gates that apply gates. One that applies itself stops here.
const MAX_GATE_DEPTH: usize = 64;
const STANDARD_LIBRARY: &str = "stdgates.inc";

/// What a program comes to: the gates, measurements, resets and barriers it does, in order.
///
/// Its loops are run, its gate definitions are opened down to the gates of `stdgates.inc`, and
/// its constants and variables are worked out. A program is `Unsupported` if what it does
/// depends on what it measures, or if it has a statement that is not evaluated yet.
pub fn evaluate(program: &Program) -> Result<Evaluation> {
    let mut evaluator = Evaluator::new();
    evaluator.declare_hardware_qubits(program)?;
    evaluator.run_statements(&program.statements)?;
    Ok(Evaluation {
        qregs: evaluator.qregs,
        cregs: evaluator.cregs,
        instructions: evaluator.instructions,
    })
}

/// The qubits and the bits a program declares outside every block, without running it. It
/// succeeds on a program that [`evaluate`] does not support yet.
pub fn get_registers(program: &Program) -> Result<Registers> {
    let mut evaluator = Evaluator::new();
    evaluator.declare_hardware_qubits(program)?;
    for statement in &program.statements {
        evaluator.run_if_declaration(statement)?;
    }
    Ok(Registers {
        qregs: evaluator.qregs,
        cregs: evaluator.cregs,
    })
}

/// What is known of a program at the statement being run.
struct Evaluator {
    scopes: Scopes,
    qregs: Vec<Register>,
    cregs: Vec<Register>,
    /// The gates the program defines, by name.
    definitions: BTreeMap<String, Definition>,
    instructions: Vec<Instruction>,
    has_standard_library: bool,
    /// How many gate definitions are being applied, one inside the other.
    gate_depth: usize,
    /// How many loops are being run, one inside the other.
    loop_depth: usize,
    /// How many times the bodies of loops were run so far.
    loop_passes: u64,
}

/// A gate a program defines: `gate name(params) qubits { body }`.
#[derive(Debug, Clone)]
struct Definition {
    params: Vec<String>,
    qubits: Vec<String>,
    body: Vec<Statement>,
}

/// What comes after a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// The statement after it.
    Next,
    /// What follows the loop it is in: `break`.
    Break,
    /// The next pass of the loop it is in: `continue`.
    Continue,
    /// Nothing: `end`.
    End,
}

impl Evaluator {
    fn new() -> Self {
        Self {
            scopes: Scopes::new(),
            qregs: Vec::new(),
            cregs: Vec::new(),
            definitions: BTreeMap::new(),
            instructions: Vec::new(),
            has_standard_library: false,
            gate_depth: 0,
            loop_depth: 0,
            loop_passes: 0,
        }
    }

    /// Runs statements in order, until one sends the program elsewhere.
    fn run_statements(&mut self, statements: &[Statement]) -> Result<Flow> {
        for statement in statements {
            let flow = self.run_statement(statement)?;
            if flow != Flow::Next {
                return Ok(flow);
            }
        }
        Ok(Flow::Next)
    }

    fn run_statement(&mut self, statement: &Statement) -> Result<Flow> {
        let span = statement.span;
        match &statement.kind {
            StatementKind::Include { filename } => self.include(span, filename)?,
            StatementKind::QubitDeclaration { qubit, size } => {
                self.declare_qubits(qubit, size.as_ref())?;
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.declare_variable(classical_type, identifier, init_expression.as_ref())?,
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.declare_constant(classical_type, identifier, init_expression)?,
            StatementKind::ClassicalAssignment { lvalue, op, rvalue } => {
                self.assign(lvalue, *op, rvalue)?;
            }
            StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                body,
            } => self.define_gate(name, arguments, qubits, body)?,
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            } => {
                check_has_no_modifiers(span, modifiers)?;
                if duration.is_some() {
                    return refuse(span, "a gate with a duration");
                }
                self.apply_gate(span, name, arguments, qubits)?;
            }
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                ..
            } => {
                check_has_no_modifiers(span, modifiers)?;
                self.add_global_phase(span, argument)?;
            }
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.measure(span, measure, target.as_ref())?;
            }
            StatementKind::QuantumReset { qubits } => self.reset(span, qubits)?,
            StatementKind::QuantumBarrier { qubits } => self.add_barrier(span, qubits)?,
            StatementKind::ExpressionStatement { expression } => {
                self.get_value(expression)?;
            }
            StatementKind::CompoundStatement { statements } => return self.run_block(statements),
            StatementKind::Box { body, .. } => return self.run_block(body),
            StatementKind::BranchingStatement {
                condition,
                if_block,
                else_block,
            } => return self.run_if(condition, if_block, else_block),
            StatementKind::WhileLoop {
                while_condition,
                block,
            } => return self.run_while(span, while_condition, block),
            StatementKind::ForInLoop {
                classical_type,
                identifier,
                set_declaration,
                block,
            } => return self.run_for(classical_type, identifier, set_declaration, block),
            StatementKind::BreakStatement => return self.leave_loop(span, Flow::Break),
            StatementKind::ContinueStatement => return self.leave_loop(span, Flow::Continue),
            StatementKind::EndStatement => return Ok(Flow::End),
            // The tree keeps these for whoever plays pulses. To a circuit they do nothing.
            StatementKind::Pragma { .. }
            | StatementKind::QuantumNop { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::CalibrationDefinition { .. } => {}
            StatementKind::ExternDeclaration { .. } => return refuse(span, "an extern"),
            StatementKind::IODeclaration { .. } => return refuse(span, "an input or an output"),
            StatementKind::SubroutineDefinition { .. } => return refuse(span, "a subroutine"),
            StatementKind::ReturnStatement { .. } => return refuse(span, "a return"),
            StatementKind::SwitchStatement { .. } => return refuse(span, "a switch"),
            StatementKind::DelayInstruction { .. } => return refuse(span, "a delay"),
            StatementKind::AliasStatement { .. } => return refuse(span, "an alias"),
        }
        Ok(Flow::Next)
    }

    /// Declares what a statement declares, if it is a qubit, a bit or a constant.
    fn run_if_declaration(&mut self, statement: &Statement) -> Result<()> {
        match &statement.kind {
            StatementKind::QubitDeclaration { qubit, size } => {
                self.declare_qubits(qubit, size.as_ref())
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                ..
            } => self.declare_if_clbits(classical_type, identifier),
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                // A constant that is not worked out is missed only by a size that uses it, and
                // that size is then refused by name.
                let _ = self.declare_constant(classical_type, identifier, init_expression);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn include(&mut self, span: Span, filename: &str) -> Result<()> {
        if filename != STANDARD_LIBRARY {
            let message = format!(
                "the file \"{filename}\" is not read: only \"{STANDARD_LIBRARY}\" is included yet"
            );
            return Err(get_unsupported(span, message));
        }
        self.has_standard_library = true;
        Ok(())
    }

    /// Writes down an instruction as the next the program does.
    fn add(&mut self, span: Span, instruction: Instruction) -> Result<()> {
        if self.instructions.len() == MAX_INSTRUCTIONS {
            let message = format!("the program comes to more than {MAX_INSTRUCTIONS} instructions");
            return Err(get_unsupported(span, message));
        }
        self.instructions.push(instruction);
        Ok(())
    }
}

fn check_has_no_modifiers(span: Span, modifiers: &[QuantumGateModifier]) -> Result<()> {
    if modifiers.is_empty() {
        return Ok(());
    }
    refuse(span, "a gate with a modifier")
}

/// The error for a statement of the language that this evaluator does not run yet.
fn refuse<T>(span: Span, what: &str) -> Result<T> {
    Err(get_unsupported(
        span,
        format!("{what} is not evaluated yet"),
    ))
}
