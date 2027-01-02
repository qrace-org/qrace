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

//! What a program declares, read without converting it.

use std::collections::BTreeMap;

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{
    self, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Operand,
    Program, Span, Statement, StatementKind,
};
use crate::qasm::{get_highest_hardware_qubit, parse};
use serde::Serialize;

use super::calibrations::is_of_calibration;
use super::definitions::get_names;
use super::options::get_error_in_file;
use super::options::{Trees, get_too_many_includes, get_tree, parse_includes};
use super::values::{Value, Variables};
use super::{GATE_LIBRARIES, MAX_DEPTH, MAX_INCLUDES, MAX_LEVELS, get_error, get_too_deep};

/// What a program declares.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ProgramSummary {
    /// The qubit registers, `qubit` and `qreg`, in the order they are declared in.
    pub qubit_registers: Vec<RegisterSummary>,
    /// The bit registers, `bit` and `creg`, inputs and outputs among them, in the order they
    /// are declared in.
    pub bit_registers: Vec<RegisterSummary>,
    /// The highest `i` of a hardware qubit `$i` that is named anywhere.
    pub highest_hardware_qubit: Option<u64>,
    /// The `defcal`s, in the order they are defined in.
    pub calibrations: Vec<CalibrationSummary>,
    /// The `extern` declarations, in the order they are in.
    pub externs: Vec<ExternSummary>,
    /// The frames that `cal`s and `defcal`s name, in the order they are first named:
    /// what they play on, change, read, capture on, delay or bar. Whether a device or the
    /// program has them is not looked at.
    pub frames: Vec<String>,
}

/// A register a program declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegisterSummary {
    pub name: String,
    /// How many it has: 1 if it is declared without a size.
    pub size: u64,
    /// Whether it is declared outside every block.
    pub is_global: bool,
}

/// A `defcal` of a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CalibrationSummary {
    /// The gate, `measure`, `reset` or `delay`.
    pub name: String,
    /// What it is defined on, as written: `$0`, or a name that stands for any qubit.
    pub qubits: Vec<String>,
    pub argument_count: u64,
    /// Whether it returns something, as a `defcal measure` does.
    pub has_result: bool,
}

/// An `extern` declaration of a program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExternSummary {
    pub name: String,
    pub argument_count: u64,
}

/// What has been read so far of a program and its files.
// `'a`: the files are borrowed from the caller rather than copied.
struct Inspection<'a> {
    includes: &'a BTreeMap<String, String>,
    /// The files that are included, parsed.
    trees: Trees,
    constants: Variables,
    summary: ProgramSummary,
    included: Vec<String>,
    /// How many times files have been included, those that are done among them.
    include_count: usize,
    depth: usize,
    /// How many blocks and files are inside one another.
    levels: usize,
    /// Why each constant that could not be worked out could not, by its name.
    failed: BTreeMap<String, Error>,
    /// The text of the file that is read.
    text: String,
    /// Inside a calibration, the names that stand for its qubits, which are no frames.
    calibration: Option<Vec<String>>,
}

/// Reads what a program, and the files it includes, declare. Nothing is converted, so
/// registers of any size are reported, and what a conversion would refuse is not looked for.
///
/// It fails with `InvalidInput` if the text or a file it includes does not parse, if a file
/// was not given, or if the size of a register is not a whole number known from constants.
pub fn inspect_program(
    program: &str,
    includes: &BTreeMap<String, String>,
) -> Result<ProgramSummary> {
    // What does not parse is said before what a file that it includes is wrong with.
    let tree = parse(program)?;
    let mut inspection = Inspection {
        includes,
        trees: parse_includes(&tree.statements, includes),
        constants: Variables::default(),
        summary: ProgramSummary::default(),
        included: Vec::new(),
        include_count: 0,
        depth: 0,
        levels: 0,
        failed: BTreeMap::new(),
        text: String::new(),
        calibration: None,
    };
    inspection.add_tree(program, &tree)?;
    Ok(inspection.summary)
}

impl<'a> Inspection<'a> {
    /// Reads the text of a program or of a file, and the tree it was parsed into.
    fn add_tree(&mut self, text: &str, tree: &Program) -> Result<()> {
        let highest = get_highest_hardware_qubit(text)?;
        self.summary.highest_hardware_qubit = self.summary.highest_hardware_qubit.max(highest);
        let outer = std::mem::replace(&mut self.text, text.to_owned());
        let result = self.add_statements(&tree.statements);
        self.text = outer;
        result
    }

    /// Reads the statements of a block, which is a level further in.
    fn add_block(&mut self, statements: &[Statement]) -> Result<()> {
        let Some(first) = statements.first() else {
            return Ok(());
        };
        if self.levels >= MAX_LEVELS {
            return Err(get_too_deep(first.span));
        }
        self.levels += 1;
        self.constants.open_block();
        self.depth += 1;
        let result = self.add_statements(statements);
        self.depth -= 1;
        self.constants.close_block();
        self.levels -= 1;
        result
    }

    /// Reads statements one after the other.
    fn add_statements(&mut self, statements: &[Statement]) -> Result<()> {
        for statement in statements {
            self.add_statement(statement)?;
        }
        Ok(())
    }

    /// Reads the body of a `cal` or of a `defcal` on those qubits.
    fn add_calibration(&mut self, qubits: Vec<String>, body: &[Statement]) -> Result<()> {
        let outer = self.calibration.replace(qubits);
        let result = self.add_block(body);
        self.calibration = outer;
        result
    }

    /// Notes a frame, unless it was named before.
    fn add_frame(&mut self, name: &str) {
        if !self.summary.frames.iter().any(|frame| frame == name) {
            self.summary.frames.push(name.to_owned());
        }
    }

    /// The frames of the calls in an expression of a calibration.
    fn add_frames_of(&mut self, expression: &Expression) {
        match &expression.kind {
            ExpressionKind::FunctionCall { name, arguments } => {
                if is_of_calibration(&name.name)
                    && name.name != "newframe"
                    && let Some(ExpressionKind::Identifier { name }) =
                        arguments.first().map(|argument| &argument.kind)
                {
                    self.add_frame(name);
                }
                for argument in arguments {
                    self.add_frames_of(argument);
                }
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.add_frames_of(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. } => {
                self.add_frames_of(lhs);
                self.add_frames_of(rhs);
            }
            ExpressionKind::Cast { argument, .. } => self.add_frames_of(argument),
            _ => {}
        }
    }

    /// The frames that a statement of a calibration names.
    fn add_frames(&mut self, statement: &StatementKind) {
        let Some(qubits) = self.calibration.clone() else {
            return;
        };
        match statement {
            StatementKind::ExpressionStatement { expression }
            | StatementKind::ClassicalAssignment {
                rvalue: expression, ..
            }
            | StatementKind::ReturnStatement {
                expression: Some(ast::Value::Expression(expression)),
            }
            | StatementKind::ClassicalDeclaration {
                init_expression: Some(ast::Value::Expression(expression)),
                ..
            } => self.add_frames_of(expression),
            StatementKind::DelayInstruction {
                qubits: operands, ..
            }
            | StatementKind::QuantumBarrier { qubits: operands } => {
                self.add_frame_operands(operands, &qubits);
            }
            _ => {}
        }
    }

    /// The operands of a `delay` or a `barrier` of a calibration that are no qubits.
    fn add_frame_operands(&mut self, operands: &[Operand], qubits: &[String]) {
        for operand in operands {
            let Operand::Identifier(identifier) = operand else {
                continue;
            };
            let name = &identifier.name;
            let is_qubit = name.starts_with('$')
                || qubits.contains(name)
                || (self.summary.qubit_registers.iter()).any(|register| register.name == *name);
            if !is_qubit {
                self.add_frame(name);
            }
        }
    }

    /// Notes what a statement declares, and reads what is inside it.
    fn add_statement(&mut self, statement: &Statement) -> Result<()> {
        self.add_frames(&statement.kind);
        match &statement.kind {
            StatementKind::Include { filename } => self.add_include(statement.span, filename)?,
            StatementKind::QubitDeclaration { qubit, size } => {
                let register = self.get_register(&qubit.name, size.as_ref())?;
                self.summary.qubit_registers.push(register);
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                ..
            }
            | StatementKind::IODeclaration {
                classical_type,
                identifier,
                ..
            } => self.add_bits(classical_type, &identifier.name)?,
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression: ast::Value::Expression(value),
            } => self.add_constant(classical_type, identifier, value),
            StatementKind::ExternDeclaration {
                name, arguments, ..
            } => self.summary.externs.push(ExternSummary {
                name: name.name.clone(),
                argument_count: arguments.len() as u64,
            }),
            StatementKind::CalibrationDefinition {
                name,
                arguments,
                qubits,
                return_type,
                body,
            } => {
                self.add_defcal_summary(name, qubits, arguments.len(), return_type.is_some());
                self.add_calibration(get_names(qubits), body)?;
            }
            StatementKind::CalibrationStatement { body } => {
                self.add_calibration(Vec::new(), body)?;
            }
            StatementKind::CompoundStatement { statements: body }
            | StatementKind::Box { body, .. }
            | StatementKind::SubroutineDefinition { body, .. }
            | StatementKind::WhileLoop { block: body, .. }
            | StatementKind::ForInLoop { block: body, .. } => self.add_block(body)?,
            StatementKind::BranchingStatement {
                if_block,
                else_block,
                ..
            } => {
                self.add_block(if_block)?;
                self.add_block(else_block)?;
            }
            StatementKind::SwitchStatement { cases, default, .. } => {
                for (_, case) in cases {
                    self.add_block(&case.statements)?;
                }
                if let Some(default) = default {
                    self.add_block(&default.statements)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Notes a `const`, for the sizes that are written with it.
    fn add_constant(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: &Expression,
    ) {
        // One that cannot be worked out matters only if a size is written with it, which
        // then fails.
        let added = (self.constants).add_constant(classical_type, identifier, value);
        if let Err(error) = added {
            self.failed.insert(identifier.name.clone(), error);
        }
    }

    /// Notes what a `defcal` is defined as.
    fn add_defcal_summary(
        &mut self,
        name: &Identifier,
        qubits: &[Identifier],
        argument_count: usize,
        has_result: bool,
    ) {
        self.summary.calibrations.push(CalibrationSummary {
            name: name.name.clone(),
            qubits: get_names(qubits),
            argument_count: argument_count as u64,
            has_result,
        });
    }

    /// Reads a file that is included at `span`.
    fn add_include(&mut self, span: Span, filename: &str) -> Result<()> {
        if GATE_LIBRARIES.contains(&filename) {
            return Ok(());
        }
        let text = self.get_included_text(span, filename)?;
        self.check_can_include(span, filename)?;
        self.levels += 1;
        self.included.push(filename.to_owned());
        self.include_count += 1;
        let result = match get_tree(&self.trees, filename) {
            Ok(tree) => self.add_tree(text, &tree),
            Err(error) => Err(error),
        };
        self.levels -= 1;
        self.included.pop();
        result.map_err(|error: Error| get_error_in_file(error, Some(filename), span))
    }

    /// The text of a file that is included, which the caller has to have given.
    fn get_included_text(&self, span: Span, filename: &str) -> Result<&'a String> {
        if let Some(text) = self.includes.get(filename) {
            return Ok(text);
        }
        let message = format!(
            "the file '{filename}' is included and was not given: the files of a program are \
             given with it, by name"
        );
        let detail = Detail::MissingInclude {
            file: filename.to_owned(),
        };
        Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail))
    }

    /// Refuses a file that is included from inside itself, too deep, or after too many others.
    fn check_can_include(&self, span: Span, filename: &str) -> Result<()> {
        if self.included.iter().any(|open| open == filename) || self.included.len() >= MAX_DEPTH {
            let message =
                format!("the file '{filename}' is included from inside itself, or too deep");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        if self.levels >= MAX_LEVELS {
            return Err(get_too_deep(span));
        }
        if self.include_count >= MAX_INCLUDES {
            return Err(get_too_many_includes(span));
        }
        Ok(())
    }

    /// Notes a declaration of bits; one of another type declares no register.
    fn add_bits(&mut self, classical_type: &ClassicalType, name: &str) -> Result<()> {
        if let ClassicalTypeKind::BitType { size } = &classical_type.kind {
            let register = self.get_register(name, size.as_deref())?;
            self.summary.bit_registers.push(register);
        }
        Ok(())
    }

    /// What a size comes to: one written with a constant that could not be worked out
    /// fails as the constant did.
    fn get_size_value(&self, expression: &Expression) -> Result<Value> {
        let error = match self.constants.get_value(expression) {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        if let Some(Detail::UnknownValue { name, .. }) = error.detail.as_deref()
            && let Some(failed) = self.failed.get(name)
        {
            return Err(failed.clone());
        }
        Err(error)
    }

    /// A register of the name and of the size written, if one is.
    fn get_register(&self, name: &str, size: Option<&Expression>) -> Result<RegisterSummary> {
        let size = match size {
            None => 1,
            Some(expression) => match self.get_size_value(expression)? {
                Value::Integer(size) if size >= 0 => size.unsigned_abs(),
                _ => return Err(self.get_size_error(name, expression.span)),
            },
        };
        Ok(RegisterSummary {
            name: name.to_owned(),
            size,
            is_global: self.depth == 0,
        })
    }

    /// The error of a register whose size, written at `span`, is no whole number.
    fn get_size_error(&self, name: &str, span: Span) -> Error {
        let message = format!("the size of '{name}' is a whole number, 0 or more");
        // The span of a size is from its bracket.
        let written = get_written(&self.text, span);
        let written = written
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim()
            .to_owned();
        let detail = Detail::RegisterSize {
            name: name.to_owned(),
            written,
        };
        get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
    }
}

/// The text of a program that a span is of, from its first character to its last.
fn get_written(text: &str, span: Span) -> String {
    let mut written = String::new();
    for (index, content) in text.split('\n').enumerate() {
        let line = u32::try_from(index).unwrap_or(u32::MAX) + 1;
        if !(span.start_line..=span.end_line).contains(&line) {
            continue;
        }
        let from = if line == span.start_line {
            span.start_column as usize
        } else {
            0
        };
        let to = if line == span.end_line {
            span.end_column as usize
        } else {
            content.chars().count()
        };
        written.extend(content.chars().take(to).skip(from));
    }
    written
}
