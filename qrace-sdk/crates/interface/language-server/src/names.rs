// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The names of a program: where each is declared and used, and what is wrong with any.

use std::collections::HashMap;

use qrace_control::qasm::Program;
use qrace_control::qasm::ast::{
    ArrayReferenceDimensions, CalibrationArgument, ClassicalType, ClassicalTypeKind,
    CompoundStatement, DiscreteSet, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, Measurement, Operand, QuantumGateModifier, RangeDefinition, SetDeclaration, Span,
    Statement, StatementKind, SubroutineArgument, Value,
};

use crate::words::{count_gate_operands, is_constant, is_function};

const STANDARD_LIBRARY: &str = "stdgates.inc";
/// What a hardware qubit starts with, as `$0`: it is used without being declared.
const HARDWARE_PREFIX: char = '$';

#[derive(Default)]
pub(crate) struct Names {
    pub(crate) symbols: Vec<Symbol>,
    pub(crate) mistakes: Vec<Mistake>,
}

/// A name that the program declares.
pub(crate) struct Symbol {
    pub(crate) name: Identifier,
    pub(crate) kind: SymbolKind,
    /// The declaration without its body, as `gate bell a, b`.
    pub(crate) declaration: String,
    /// The whole of the declaration.
    pub(crate) span: Span,
    pub(crate) uses: Vec<Identifier>,
    /// Whether it is inside a definition or a block, and not seen from the rest of the program.
    pub(crate) is_local: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SymbolKind {
    Constant,
    Function,
    /// How many angles and qubits it takes, where that is known.
    Gate(Option<(usize, usize)>),
    Variable,
}

/// What is wrong with a name.
pub(crate) struct Mistake {
    pub(crate) name: Identifier,
    pub(crate) message: String,
}

/// Finds the names of a program, in the order they are declared.
pub(crate) fn find_names(program: &Program) -> Names {
    let mut finder = Finder {
        names: Names::default(),
        scopes: vec![Scope::new()],
        calibration_scope: Scope::new(),
        is_in_calibration: false,
        has_other_includes: has_other_includes(program),
    };
    finder.read_statements(&program.statements);
    finder.names
}

/// The symbols of a block, as places in the list of all, by their names.
type Scope = HashMap<String, usize>;

/// What a name is used as.
#[derive(Clone, Copy)]
enum Role {
    Function,
    Gate,
    Variable,
}

/// Goes through a program from its start to its end, as it would run.
struct Finder {
    names: Names,
    /// That of the program, and inside it those of the blocks that are being read.
    scopes: Vec<Scope>,
    /// What a `cal` declares, which the calibrations after it have and the circuit has not.
    calibration_scope: Scope,
    is_in_calibration: bool,
    /// Whether the program includes files of its own, which may declare any name.
    has_other_includes: bool,
}

impl Finder {
    fn read_statements(&mut self, statements: &[Statement]) {
        for statement in statements {
            self.read_statement(statement);
        }
    }

    /// Reads statements whose declarations end with them.
    fn read_block(&mut self, statements: &[Statement]) {
        self.scopes.push(Scope::new());
        self.read_statements(statements);
        self.scopes.pop();
    }

    fn read_statement(&mut self, statement: &Statement) {
        let span = statement.span;
        match &statement.kind {
            StatementKind::Pragma { .. }
            | StatementKind::Include { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::BreakStatement
            | StatementKind::ContinueStatement
            | StatementKind::EndStatement => {}
            StatementKind::CompoundStatement { statements } => self.read_block(statements),
            StatementKind::ExpressionStatement { expression } => self.read_expression(expression),
            StatementKind::QubitDeclaration { qubit, size } => {
                self.read_optional(size.as_ref());
                self.declare(qubit, SymbolKind::Variable, get_first_line(statement), span);
            }
            StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                body,
            } => {
                self.scopes.push(Scope::new());
                for argument in arguments {
                    let declaration = format!("angle {}", argument.name);
                    self.declare(argument, SymbolKind::Variable, declaration, argument.span);
                }
                for qubit in qubits {
                    let declaration = format!("qubit {}", qubit.name);
                    self.declare(qubit, SymbolKind::Variable, declaration, qubit.span);
                }
                self.read_block(body);
                self.scopes.pop();
                let kind = SymbolKind::Gate(Some((arguments.len(), qubits.len())));
                self.declare(name, kind, get_first_line(statement), span);
            }
            StatementKind::ExternDeclaration {
                name,
                arguments,
                return_type,
            } => {
                for argument in arguments {
                    self.read_type(&argument.classical_type);
                }
                self.read_optional_type(return_type.as_ref());
                self.declare(name, SymbolKind::Function, get_first_line(statement), span);
            }
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            } => {
                self.read_modifiers(modifiers);
                self.read_expressions(arguments);
                self.read_optional(duration.as_ref());
                self.read_operands(qubits);
                self.use_name(name, Role::Gate);
                // A modifier may add qubits, as many as its argument comes to.
                if modifiers.is_empty() {
                    self.check_operands(name, arguments.len(), qubits.len());
                }
            }
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                qubits,
            } => {
                self.read_modifiers(modifiers);
                self.read_expression(argument);
                self.read_operands(qubits);
            }
            StatementKind::QuantumNop { operands } => self.read_operands(operands),
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.read_measurement(measure);
                if let Some(target) = target {
                    self.read_operand(target);
                }
            }
            StatementKind::QuantumBarrier { qubits } => self.read_operands(qubits),
            StatementKind::QuantumReset { qubits } => self.read_operand(qubits),
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                self.read_type(classical_type);
                if let Some(value) = init_expression {
                    self.read_value(value);
                }
                let declaration = format!("{classical_type} {}", identifier.name);
                self.declare(identifier, SymbolKind::Variable, declaration, span);
            }
            StatementKind::IODeclaration {
                classical_type,
                identifier,
                ..
            } => {
                self.read_type(classical_type);
                let declaration = get_first_line(statement);
                self.declare(identifier, SymbolKind::Variable, declaration, span);
            }
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                self.read_type(classical_type);
                self.read_value(init_expression);
                let declaration = get_first_line(statement);
                self.declare(identifier, SymbolKind::Constant, declaration, span);
            }
            StatementKind::CalibrationStatement { body } => {
                self.start_calibration();
                self.read_statements(body);
                self.end_calibration();
            }
            StatementKind::CalibrationDefinition {
                name,
                arguments,
                qubits,
                return_type,
                body,
            } => {
                self.start_calibration();
                self.scopes.push(Scope::new());
                for argument in arguments {
                    self.read_calibration_argument(argument);
                }
                for qubit in qubits {
                    let declaration = format!("qubit {}", qubit.name);
                    self.declare(qubit, SymbolKind::Variable, declaration, qubit.span);
                }
                self.read_optional_type(return_type.as_ref());
                self.read_block(body);
                self.scopes.pop();
                self.end_calibration();
                self.declare_calibrated_gate(name, statement);
            }
            StatementKind::SubroutineDefinition {
                name,
                arguments,
                body,
                return_type,
            } => {
                // It is declared before its body, which may call it.
                self.declare(name, SymbolKind::Function, get_first_line(statement), span);
                self.scopes.push(Scope::new());
                for argument in arguments {
                    self.declare_argument(argument);
                }
                self.read_optional_type(return_type.as_ref());
                self.read_block(body);
                self.scopes.pop();
            }
            StatementKind::ReturnStatement { expression } => {
                if let Some(value) = expression {
                    self.read_value(value);
                }
            }
            StatementKind::BranchingStatement {
                condition,
                if_block,
                else_block,
            } => {
                self.read_expression(condition);
                self.read_block(if_block);
                self.read_block(else_block);
            }
            StatementKind::WhileLoop {
                while_condition,
                block,
            } => {
                self.read_expression(while_condition);
                self.read_block(block);
            }
            StatementKind::ForInLoop {
                classical_type,
                identifier,
                set_declaration,
                block,
            } => {
                self.read_type(classical_type);
                self.read_set(set_declaration);
                self.scopes.push(Scope::new());
                let declaration = format!("{classical_type} {}", identifier.name);
                self.declare(
                    identifier,
                    SymbolKind::Variable,
                    declaration,
                    identifier.span,
                );
                self.read_block(block);
                self.scopes.pop();
            }
            StatementKind::SwitchStatement {
                target,
                cases,
                default,
            } => {
                self.read_expression(target);
                for (values, body) in cases {
                    self.read_expressions(values);
                    self.read_case(body);
                }
                if let Some(body) = default {
                    self.read_case(body);
                }
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                self.read_expression(duration);
                self.read_operands(qubits);
            }
            StatementKind::Box { duration, body } => {
                self.read_optional(duration.as_ref());
                self.read_block(body);
            }
            StatementKind::AliasStatement { target, value } => {
                self.read_expression(value);
                self.declare(
                    target,
                    SymbolKind::Variable,
                    get_first_line(statement),
                    span,
                );
            }
            StatementKind::ClassicalAssignment { lvalue, rvalue, .. } => {
                self.read_expression(rvalue);
                self.read_operand(lvalue);
            }
        }
    }

    fn read_case(&mut self, body: &CompoundStatement) {
        self.read_block(&body.statements);
    }

    fn start_calibration(&mut self) {
        // `take` leaves an empty scope in its place, until the calibration ends.
        self.scopes
            .push(std::mem::take(&mut self.calibration_scope));
        self.is_in_calibration = true;
    }

    fn end_calibration(&mut self) {
        self.calibration_scope = self.scopes.pop().unwrap_or_default();
        self.is_in_calibration = false;
    }

    /// A gate may be known by its `defcal` alone. One that is `measure`, `reset` or `delay` is a
    /// word of the language.
    fn declare_calibrated_gate(&mut self, name: &Identifier, statement: &Statement) {
        let is_of_language = matches!(name.name.as_str(), "measure" | "reset" | "delay");
        if is_of_language || count_gate_operands(&name.name).is_some() {
            return;
        }
        if let Some(index) = self.find_symbol(&name.name) {
            self.names.symbols[index].uses.push(name.clone());
            return;
        }
        let kind = SymbolKind::Gate(None);
        self.declare(name, kind, get_first_line(statement), statement.span);
    }

    fn read_calibration_argument(&mut self, argument: &CalibrationArgument) {
        match argument {
            CalibrationArgument::Classical(argument) => {
                self.declare_typed(&argument.classical_type, &argument.name);
            }
            CalibrationArgument::Quantum(argument) => {
                self.declare_qubits(&argument.name, argument.size.as_ref());
            }
            CalibrationArgument::Expression(expression) => self.read_expression(expression),
        }
    }

    fn declare_argument(&mut self, argument: &SubroutineArgument) {
        match argument {
            SubroutineArgument::Classical(argument) => {
                self.declare_typed(&argument.classical_type, &argument.name);
            }
            SubroutineArgument::Quantum(argument) => {
                self.declare_qubits(&argument.name, argument.size.as_ref());
            }
        }
    }

    fn declare_typed(&mut self, classical_type: &ClassicalType, name: &Identifier) {
        self.read_type(classical_type);
        let declaration = format!("{classical_type} {}", name.name);
        self.declare(name, SymbolKind::Variable, declaration, name.span);
    }

    fn declare_qubits(&mut self, name: &Identifier, size: Option<&Expression>) {
        self.read_optional(size);
        let declaration = match size {
            Some(size) => format!("qubit[{size}] {}", name.name),
            None => format!("qubit {}", name.name),
        };
        self.declare(name, SymbolKind::Variable, declaration, name.span);
    }

    fn declare(&mut self, name: &Identifier, kind: SymbolKind, declaration: String, span: Span) {
        if name.name.starts_with(HARDWARE_PREFIX) {
            return;
        }
        let index = self.names.symbols.len();
        let is_local = self.scopes.len() > 1;
        // There is always the scope of the program.
        let scope = self.scopes.last_mut().expect("a scope");
        if scope.insert(name.name.clone(), index).is_some() {
            self.add_mistake(name, format!("'{}' is declared already", name.name));
        }
        self.names.symbols.push(Symbol {
            name: name.clone(),
            kind,
            declaration,
            span,
            uses: Vec::new(),
            is_local,
        });
    }

    fn use_name(&mut self, name: &Identifier, role: Role) {
        if name.name.starts_with(HARDWARE_PREFIX) {
            return;
        }
        if let Some(index) = self.find_symbol(&name.name) {
            self.names.symbols[index].uses.push(name.clone());
            return;
        }
        // A calibration may use what the runner of the chip declares, as its ports.
        if is_known_as(&name.name, role) || self.is_in_calibration || self.has_other_includes {
            return;
        }
        let what = match role {
            Role::Function => "function",
            Role::Gate => "gate",
            Role::Variable => "variable",
        };
        self.add_mistake(name, format!("there is no {what} named '{}'", name.name));
    }

    /// The symbol a name is of: that of the innermost block which declares it.
    fn find_symbol(&self, name: &str) -> Option<usize> {
        let mut scopes = self.scopes.iter().rev();
        scopes.find_map(|scope| scope.get(name).copied())
    }

    fn check_operands(&mut self, name: &Identifier, num_angles: usize, num_qubits: usize) {
        let taken = match self.find_symbol(&name.name) {
            Some(index) => match self.names.symbols[index].kind {
                SymbolKind::Gate(operands) => operands,
                _ => None,
            },
            None => count_gate_operands(&name.name),
        };
        if let Some(taken) = taken
            && taken != (num_angles, num_qubits)
        {
            let message = format!(
                "the gate '{}' takes {} and {}, and is given {num_angles} and {num_qubits}",
                name.name,
                count(taken.0, "angle"),
                count(taken.1, "qubit"),
            );
            self.add_mistake(name, message);
        }
    }

    fn add_mistake(&mut self, name: &Identifier, message: String) {
        self.names.mistakes.push(Mistake {
            name: name.clone(),
            message,
        });
    }

    fn read_modifiers(&mut self, modifiers: &[QuantumGateModifier]) {
        for modifier in modifiers {
            self.read_optional(modifier.argument.as_ref());
        }
    }

    fn read_value(&mut self, value: &Value) {
        match value {
            Value::Expression(expression) => self.read_expression(expression),
            Value::Measurement(measurement) => self.read_measurement(measurement),
        }
    }

    fn read_measurement(&mut self, measurement: &Measurement) {
        match measurement {
            Measurement::QuantumMeasurement(measurement) => self.read_operand(&measurement.qubit),
            Measurement::QuantumCallExpression(call) => {
                self.read_expressions(&call.arguments);
                self.read_operands(&call.qubits);
                self.use_name(&call.name, Role::Function);
            }
        }
    }

    fn read_operands(&mut self, operands: &[Operand]) {
        for operand in operands {
            self.read_operand(operand);
        }
    }

    fn read_operand(&mut self, operand: &Operand) {
        match operand {
            Operand::Identifier(name) => self.use_name(name, Role::Variable),
            Operand::IndexedIdentifier(indexed) => {
                self.use_name(&indexed.name, Role::Variable);
                for index in &indexed.indices {
                    self.read_index(index);
                }
            }
        }
    }

    fn read_index(&mut self, index: &IndexElement) {
        match index {
            IndexElement::DiscreteSet(DiscreteSet { values, .. }) => self.read_expressions(values),
            IndexElement::Items(items) => {
                for item in items {
                    match item {
                        IndexItem::Expression(expression) => self.read_expression(expression),
                        IndexItem::RangeDefinition(range) => self.read_range(range),
                    }
                }
            }
        }
    }

    fn read_range(&mut self, range: &RangeDefinition) {
        for end in [&range.start, &range.step, &range.end] {
            self.read_optional(end.as_ref());
        }
    }

    fn read_set(&mut self, set: &SetDeclaration) {
        match set {
            SetDeclaration::RangeDefinition(range) => self.read_range(range),
            SetDeclaration::DiscreteSet(set) => self.read_expressions(&set.values),
            SetDeclaration::Expression(expression) => self.read_expression(expression),
        }
    }

    fn read_optional(&mut self, expression: Option<&Expression>) {
        if let Some(expression) = expression {
            self.read_expression(expression);
        }
    }

    fn read_expressions(&mut self, expressions: &[Expression]) {
        for expression in expressions {
            self.read_expression(expression);
        }
    }

    fn read_expression(&mut self, expression: &Expression) {
        match &expression.kind {
            ExpressionKind::IntegerLiteral { .. }
            | ExpressionKind::FloatLiteral { .. }
            | ExpressionKind::ImaginaryLiteral { .. }
            | ExpressionKind::BooleanLiteral { .. }
            | ExpressionKind::BitstringLiteral { .. }
            | ExpressionKind::DurationLiteral { .. } => {}
            ExpressionKind::Identifier { name } => {
                let name = Identifier {
                    span: expression.span,
                    name: name.clone(),
                };
                self.use_name(&name, Role::Variable);
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.read_expression(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => {
                self.read_expression(lhs);
                self.read_expression(rhs);
            }
            ExpressionKind::ArrayLiteral { values } => self.read_expressions(values),
            ExpressionKind::FunctionCall { name, arguments } => {
                self.read_expressions(arguments);
                self.use_name(name, Role::Function);
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => {
                self.read_type(classical_type);
                self.read_expression(argument);
            }
            ExpressionKind::IndexExpression { collection, index } => {
                self.read_expression(collection);
                self.read_index(index);
            }
            ExpressionKind::DurationOf { target } => self.read_block(target),
            ExpressionKind::SizeOf { target, index } => {
                self.read_expression(target);
                self.read_optional(index.as_deref());
            }
        }
    }

    fn read_optional_type(&mut self, classical_type: Option<&ClassicalType>) {
        if let Some(classical_type) = classical_type {
            self.read_type(classical_type);
        }
    }

    /// Reads the names in a type, as that of a constant which is its size.
    fn read_type(&mut self, classical_type: &ClassicalType) {
        match &classical_type.kind {
            ClassicalTypeKind::IntType { size }
            | ClassicalTypeKind::UintType { size }
            | ClassicalTypeKind::FloatType { size }
            | ClassicalTypeKind::AngleType { size }
            | ClassicalTypeKind::BitType { size } => self.read_optional(size.as_deref()),
            ClassicalTypeKind::ComplexType { base_type } => {
                self.read_optional_type(base_type.as_deref());
            }
            ClassicalTypeKind::ArrayType {
                base_type,
                dimensions,
            } => {
                self.read_type(base_type);
                self.read_expressions(dimensions);
            }
            ClassicalTypeKind::ArrayReferenceType {
                base_type,
                dimensions,
            } => {
                self.read_type(base_type);
                match dimensions {
                    ArrayReferenceDimensions::Count(count) => self.read_expression(count),
                    ArrayReferenceDimensions::Sizes(sizes) => self.read_expressions(sizes),
                }
            }
            ClassicalTypeKind::BoolType
            | ClassicalTypeKind::DurationType
            | ClassicalTypeKind::StretchType
            | ClassicalTypeKind::PortType
            | ClassicalTypeKind::FrameType
            | ClassicalTypeKind::WaveformType => {}
        }
    }
}

fn has_other_includes(program: &Program) -> bool {
    program.statements.iter().any(|statement| {
        matches!(&statement.kind, StatementKind::Include { filename } if filename != STANDARD_LIBRARY)
    })
}

fn is_known_as(name: &str, role: Role) -> bool {
    match role {
        Role::Function => is_function(name),
        Role::Gate => count_gate_operands(name).is_some(),
        Role::Variable => is_constant(name),
    }
}

/// A declaration without its annotations, the block after it and its semicolon.
fn get_first_line(statement: &Statement) -> String {
    let text = statement.to_string();
    let mut lines = text.lines().skip_while(|line| line.starts_with('@'));
    let line = lines.next().unwrap_or_default();
    line.trim_end_matches([';', '{', '}', ' ']).to_owned()
}

fn count(number: usize, noun: &str) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{plural}")
}
