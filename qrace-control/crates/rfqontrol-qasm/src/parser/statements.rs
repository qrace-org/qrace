// This code is part of rfqontrol.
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

//! Statements.

use rfqontrol_error::Result;

use super::types::is_type_start;
use super::{Base, Context, Parser, get_span};
use crate::ast::{
    Annotation, AssignmentOperator, CalibrationArgument, ClassicalArgument, ClassicalType,
    ClassicalTypeKind, CompoundStatement, Expression, ExternArgument, GateModifierName, IOKeyword,
    Identifier, IndexedIdentifier, Measurement, Operand, QuantumArgument, QuantumCallExpression,
    QuantumGateModifier, QuantumMeasurement, SetDeclaration, Statement, StatementKind,
    SubroutineArgument, Value,
};
use crate::lexer::TokenKind;

impl Parser {
    /// A statement, or statements in braces.
    pub(super) fn parse_statement_or_scope(&mut self) -> Result<Statement> {
        self.enter()?;
        let statement = if self.kind() == TokenKind::LBrace {
            let start = self.index;
            let statements = self.parse_scope()?;
            Statement {
                span: self.get_span_from(start),
                annotations: Vec::new(),
                kind: StatementKind::CompoundStatement { statements },
            }
        } else {
            self.parse_statement()?
        };
        self.leave();
        Ok(statement)
    }

    /// `{ statements }`
    fn parse_scope(&mut self) -> Result<Vec<Statement>> {
        self.expect(TokenKind::LBrace, "'{'")?;
        let mut statements = Vec::new();
        while !matches!(self.kind(), TokenKind::RBrace | TokenKind::Eof) {
            statements.push(self.parse_statement_or_scope()?);
        }
        self.expect(TokenKind::RBrace, "'}'")?;
        Ok(statements)
    }

    /// The statements of a body in braces: of a gate, a subroutine, a box or a `durationof`.
    pub(super) fn parse_block(&mut self) -> Result<Vec<Statement>> {
        if self.kind() != TokenKind::LBrace {
            return Err(self.get_unexpected("'{'"));
        }
        self.parse_body(false)
    }

    /// The statements of the body of an `if` or a loop: those in its braces, or its one
    /// statement.
    fn parse_body(&mut self, is_loop: bool) -> Result<Vec<Statement>> {
        let loops = usize::from(is_loop);
        self.get_context().bodies += 1;
        self.get_context().loops += loops;
        let statement = self.parse_statement_or_scope()?;
        self.get_context().bodies -= 1;
        self.get_context().loops -= loops;
        Ok(match statement.kind {
            StatementKind::CompoundStatement { statements } => statements,
            _ => vec![statement],
        })
    }

    /// The body of a gate or a subroutine, which is a context of its own.
    fn parse_definition_body(&mut self, base: Base) -> Result<Vec<Statement>> {
        self.contexts.push(Context::new(base));
        let body = self.parse_block()?;
        self.contexts.pop();
        Ok(body)
    }

    fn parse_statement(&mut self) -> Result<Statement> {
        let start = self.index;
        if self.kind() == TokenKind::Pragma {
            return self.parse_pragma();
        }
        let annotations = self.parse_annotations()?;
        let kind = self.parse_statement_kind(!annotations.is_empty())?;
        Ok(Statement {
            span: self.get_span_from(start),
            annotations,
            kind,
        })
    }

    /// `pragma` and the rest of its line.
    fn parse_pragma(&mut self) -> Result<Statement> {
        let start = self.index;
        self.take();
        if self.kind() != TokenKind::RemainingLineContent {
            return Err(self.get_error(start, "a pragma with nothing after it on its line"));
        }
        let command = self.take().text;
        self.check_is_global(start, "a pragma")?;
        Ok(Statement {
            span: self.get_span_from(start),
            annotations: Vec::new(),
            kind: StatementKind::Pragma { command },
        })
    }

    /// `@keyword command` lines, before a statement.
    fn parse_annotations(&mut self) -> Result<Vec<Annotation>> {
        let mut annotations = Vec::new();
        while self.kind() == TokenKind::AnnotationKeyword {
            let start = self.index;
            let keyword = self.take().text[1..].to_owned();
            let command = match self.kind() {
                TokenKind::RemainingLineContent => Some(self.take().text),
                _ => None,
            };
            annotations.push(Annotation {
                span: self.get_span_from(start),
                keyword,
                command,
            });
        }
        Ok(annotations)
    }

    /// Picks the function that parses the statement that starts here, and calls it. The
    /// choice is made apart from the call so that this function, which every nested statement
    /// goes through, keeps a small frame on the stack.
    fn parse_statement_kind(&mut self, is_annotated: bool) -> Result<StatementKind> {
        self.check_is_for_calibration()?;
        let parse: fn(&mut Self) -> Result<StatementKind> = match self.kind() {
            TokenKind::Let => Self::parse_alias,
            TokenKind::Barrier => Self::parse_barrier,
            TokenKind::Nop => Self::parse_nop,
            TokenKind::Box => Self::parse_box,
            TokenKind::Break | TokenKind::Continue => Self::parse_loop_exit,
            TokenKind::End => Self::parse_end,
            TokenKind::Cal => Self::parse_calibration,
            TokenKind::Defcal => Self::parse_calibration_definition,
            TokenKind::Defcalgrammar | TokenKind::Include => Self::parse_named_text,
            TokenKind::Const => Self::parse_constant,
            TokenKind::Input | TokenKind::Output => Self::parse_io_declaration,
            TokenKind::Creg | TokenKind::Qreg => Self::parse_register,
            TokenKind::Qubit => Self::parse_qubit_declaration,
            TokenKind::Def => Self::parse_subroutine,
            TokenKind::Extern => Self::parse_extern,
            TokenKind::Gate => Self::parse_gate_definition,
            TokenKind::Delay => Self::parse_delay,
            TokenKind::Reset => Self::parse_reset,
            TokenKind::Measure => Self::parse_measure_statement,
            TokenKind::Return => Self::parse_return,
            TokenKind::If => Self::parse_if,
            TokenKind::While => Self::parse_while,
            TokenKind::For => Self::parse_for,
            TokenKind::Switch => Self::parse_switch,
            TokenKind::Inv
            | TokenKind::Pow
            | TokenKind::Ctrl
            | TokenKind::Negctrl
            | TokenKind::Gphase => Self::parse_gate_call,
            TokenKind::Identifier if self.is_assignment_ahead() => Self::parse_assignment,
            TokenKind::Identifier if self.is_gate_call_ahead() => Self::parse_gate_call,
            kind if is_type_start(kind) && !self.is_cast_ahead() => Self::parse_declaration,
            _ if self.is_expression_start() => Self::parse_expression_statement,
            _ if is_annotated => {
                return Err(self.get_unexpected("a statement after an annotation"));
            }
            _ => return Err(self.get_unexpected("a statement")),
        };
        parse(self)
    }

    fn parse_expression_statement(&mut self) -> Result<StatementKind> {
        let expression = self.parse_expression()?;
        self.end_statement("an expression")?;
        Ok(StatementKind::ExpressionStatement { expression })
    }

    /// `barrier qubits;`
    fn parse_barrier(&mut self) -> Result<StatementKind> {
        self.take();
        let qubits = self.parse_optional_operands()?;
        self.end_statement("a barrier")?;
        Ok(StatementKind::QuantumBarrier { qubits })
    }

    /// `nop qubits;`
    fn parse_nop(&mut self) -> Result<StatementKind> {
        self.take();
        let operands = self.parse_optional_operands()?;
        self.end_statement("a 'nop'")?;
        Ok(StatementKind::QuantumNop { operands })
    }

    /// `box[duration] { body }`
    fn parse_box(&mut self) -> Result<StatementKind> {
        self.take();
        let duration = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        let body = self.parse_block()?;
        Ok(StatementKind::Box { duration, body })
    }

    /// `end;`
    fn parse_end(&mut self) -> Result<StatementKind> {
        self.take();
        self.end_statement("'end'")?;
        Ok(StatementKind::EndStatement)
    }

    fn end_statement(&mut self, what: &str) -> Result<()> {
        self.expect(TokenKind::Semicolon, &format!("';' after {what}"))?;
        Ok(())
    }

    /// `let target = a ++ b;`
    fn parse_alias(&mut self) -> Result<StatementKind> {
        self.take();
        let target = self.parse_identifier("a name for the alias")?;
        self.expect(TokenKind::Equals, "'='")?;
        let value = self.parse_alias_expression()?;
        self.end_statement("an alias")?;
        Ok(StatementKind::AliasStatement { target, value })
    }

    /// `break;` or `continue;`
    fn parse_loop_exit(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let token = self.take();
        self.end_statement(&format!("'{}'", token.text))?;
        if !self.is_in_loop() {
            return Err(self.get_error(start, &format!("'{}' outside a loop", token.text)));
        }
        Ok(match token.kind {
            TokenKind::Break => StatementKind::BreakStatement,
            _ => StatementKind::ContinueStatement,
        })
    }

    /// `cal { body }`
    fn parse_calibration(&mut self) -> Result<StatementKind> {
        self.take();
        self.expect(TokenKind::LBrace, "'{'")?;
        let body = self.parse_calibration_body(Base::Calibration)?;
        Ok(StatementKind::CalibrationStatement { body })
    }

    /// The statements of the body of a calibration, which the lexer kept as written, and the
    /// brace that closes it.
    fn parse_calibration_body(&mut self, base: Base) -> Result<Vec<Statement>> {
        let mut statements = Vec::new();
        if self.kind() == TokenKind::CalibrationBlock {
            let block = self.take();
            let mut body = Parser {
                tokens: crate::lexer::get_calibration_tokens(&block.text, block.start)?,
                index: 0,
                contexts: vec![Context::new(base)],
                depth: self.depth,
                end: "the end of the calibration",
                is_pulse: true,
            };
            while body.kind() != TokenKind::Eof {
                if body.kind() == TokenKind::LBrace {
                    return Err(body.get_unexpected("a statement of a calibration"));
                }
                statements.push(body.parse_statement()?);
            }
        }
        self.expect(TokenKind::RBrace, "'}'")?;
        Ok(statements)
    }

    /// `defcal name(arguments) qubits -> type { body }`
    fn parse_calibration_definition(&mut self) -> Result<StatementKind> {
        self.take();
        let is_name = matches!(
            self.kind(),
            TokenKind::Identifier | TokenKind::Measure | TokenKind::Reset | TokenKind::Delay
        );
        if !is_name {
            return Err(self.get_unexpected("the name of what the 'defcal' defines"));
        }
        let token = self.take();
        let name = Identifier {
            span: get_span(&token, &token),
            name: token.text,
        };

        let mut arguments = Vec::new();
        if self.accept(TokenKind::LParen) {
            while self.kind() != TokenKind::RParen {
                arguments.push(self.parse_calibration_argument()?);
                if !self.accept(TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "')'")?;
        }

        let mut qubits = Vec::new();
        loop {
            if !matches!(
                self.kind(),
                TokenKind::Identifier | TokenKind::HardwareQubit
            ) {
                return Err(self.get_unexpected("a qubit the 'defcal' is for"));
            }
            let token = self.take();
            qubits.push(Identifier {
                span: get_span(&token, &token),
                name: token.text,
            });
            let is_more = self.accept(TokenKind::Comma)
                && matches!(
                    self.kind(),
                    TokenKind::Identifier | TokenKind::HardwareQubit
                );
            if !is_more {
                break;
            }
        }

        let return_type = self.parse_return_signature()?;
        self.expect(TokenKind::LBrace, "'{' and the body of the 'defcal'")?;
        let body = self.parse_calibration_body(Base::CalibrationDefinition)?;
        Ok(StatementKind::CalibrationDefinition {
            name,
            arguments,
            qubits,
            return_type,
            body,
        })
    }

    /// An argument of a `defcal`: a parameter with its type, or a value.
    fn parse_calibration_argument(&mut self) -> Result<CalibrationArgument> {
        let kind = self.kind();
        let is_parameter = matches!(kind, TokenKind::Qubit | TokenKind::Creg | TokenKind::Qreg)
            || (is_type_start(kind) && !self.is_cast_ahead());
        if !is_parameter {
            return Ok(CalibrationArgument::Expression(self.parse_expression()?));
        }
        Ok(match self.parse_argument()? {
            SubroutineArgument::Classical(argument) => CalibrationArgument::Classical(argument),
            SubroutineArgument::Quantum(argument) => CalibrationArgument::Quantum(argument),
        })
    }

    /// `include "file";` or `defcalgrammar "name";`
    fn parse_named_text(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let keyword = self.take();
        let text = self
            .expect(TokenKind::StringLiteral, "text in quotes")?
            .text;
        let text = text[1..text.len() - 1].to_owned();
        self.end_statement(&format!("'{}'", keyword.text))?;
        self.check_is_global(start, &format!("'{}'", keyword.text))?;
        Ok(match keyword.kind {
            TokenKind::Include => StatementKind::Include { filename: text },
            _ => StatementKind::CalibrationGrammarDeclaration { name: text },
        })
    }

    /// `type name;` or `type name = value;`
    fn parse_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let classical_type = self.parse_type()?;
        let identifier = self.parse_identifier("a name for the variable")?;
        let init_expression = match self.accept(TokenKind::Equals) {
            true => Some(self.parse_value()?),
            false => None,
        };
        self.end_statement("a declaration")?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a variable is declared in a gate"));
        }
        let is_array = matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. });
        if is_array && !self.is_global() {
            return Err(self.get_error(
                start,
                "an array is declared in a block; arrays are declared at the top of a program",
            ));
        }
        Ok(StatementKind::ClassicalDeclaration {
            classical_type,
            identifier,
            init_expression,
        })
    }

    /// `const type name = value;`
    fn parse_constant(&mut self) -> Result<StatementKind> {
        self.take();
        let classical_type = self.parse_scalar_type()?;
        let identifier = self.parse_identifier("a name for the constant")?;
        self.expect(TokenKind::Equals, "'=' and the value of the constant")?;
        let init_expression = self.parse_value()?;
        self.end_statement("a constant")?;
        Ok(StatementKind::ConstantDeclaration {
            classical_type,
            identifier,
            init_expression,
        })
    }

    /// `input type name;` or `output type name;`
    fn parse_io_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let keyword = self.take();
        let classical_type = self.parse_type()?;
        let identifier = self.parse_identifier("a name for the variable")?;
        self.end_statement("a declaration")?;
        self.check_is_global(start, &format!("an '{}' declaration", keyword.text))?;
        Ok(StatementKind::IODeclaration {
            io_identifier: match keyword.kind {
                TokenKind::Input => IOKeyword::Input,
                _ => IOKeyword::Output,
            },
            classical_type,
            identifier,
        })
    }

    /// `qreg name[size];` or `creg name[size];`, as OpenQASM 2 has them.
    fn parse_register(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let keyword = self.take();
        let identifier = self.parse_identifier("a name for the register")?;
        let size_start = self.index;
        let size = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        if let Some(size) = &size {
            self.check_size_is_positive(size, size_start, &keyword.text)?;
        }
        self.end_statement("a declaration")?;
        if keyword.kind == TokenKind::Qreg {
            self.check_is_global(start, "a declaration of qubits")?;
            return Ok(StatementKind::QubitDeclaration {
                qubit: identifier,
                size,
            });
        }
        Ok(StatementKind::ClassicalDeclaration {
            classical_type: get_bits_of_register(&keyword, size),
            identifier,
            init_expression: None,
        })
    }

    /// `qubit[size] name;`
    fn parse_qubit_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let size = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        let qubit = self.parse_identifier("a name for the qubits")?;
        self.end_statement("a declaration")?;
        self.check_is_global(start, "a declaration of qubits")?;
        Ok(StatementKind::QubitDeclaration { qubit, size })
    }

    /// `def name(arguments) -> type { body }`
    fn parse_subroutine(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the subroutine")?;
        self.expect(TokenKind::LParen, "'('")?;
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen, "')'")?;
        let return_type = self.parse_return_signature()?;
        self.check_is_global(start, "the definition of a subroutine")?;
        let body = self.parse_definition_body(Base::Subroutine)?;
        Ok(StatementKind::SubroutineDefinition {
            name,
            arguments,
            body,
            return_type,
        })
    }

    /// An argument in the definition of a subroutine: classical, or qubits.
    fn parse_argument(&mut self) -> Result<SubroutineArgument> {
        let start = self.index;
        let (classical_type, access) = match self.kind() {
            TokenKind::Qubit => {
                self.take();
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                let name = self.parse_identifier("a name for the argument")?;
                return Ok(SubroutineArgument::Quantum(QuantumArgument {
                    span: self.get_span_from(start),
                    name,
                    size,
                }));
            }
            TokenKind::Qreg | TokenKind::Creg => {
                let keyword = self.take();
                let name = self.parse_identifier("a name for the argument")?;
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                let span = self.get_span_from(start);
                return Ok(match keyword.kind {
                    TokenKind::Qreg => {
                        SubroutineArgument::Quantum(QuantumArgument { span, name, size })
                    }
                    _ => SubroutineArgument::Classical(ClassicalArgument {
                        span,
                        classical_type: get_bits_of_register(&keyword, size),
                        name,
                        access: None,
                    }),
                });
            }
            TokenKind::Readonly | TokenKind::Mutable => {
                let (array, access) = self.parse_array_reference_type()?;
                (array, Some(access))
            }
            _ => (self.parse_scalar_type()?, None),
        };
        let name = self.parse_identifier("a name for the argument")?;
        Ok(SubroutineArgument::Classical(ClassicalArgument {
            span: self.get_span_from(start),
            classical_type,
            name,
            access,
        }))
    }

    /// `-> type`, if it is there.
    fn parse_return_signature(&mut self) -> Result<Option<ClassicalType>> {
        match self.accept(TokenKind::Arrow) {
            true => Ok(Some(self.parse_scalar_type()?)),
            false => Ok(None),
        }
    }

    /// `extern name(types) -> type;`
    fn parse_extern(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the function")?;
        self.expect(TokenKind::LParen, "'('")?;
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_extern_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen, "')'")?;
        let return_type = self.parse_return_signature()?;
        self.end_statement("an 'extern'")?;
        self.check_is_global(start, "an 'extern'")?;
        Ok(StatementKind::ExternDeclaration {
            name,
            arguments,
            return_type,
        })
    }

    /// The type of an argument of an `extern`.
    fn parse_extern_argument(&mut self) -> Result<ExternArgument> {
        let start = self.index;
        let (classical_type, access) = match self.kind() {
            TokenKind::Creg => {
                let keyword = self.take();
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                (get_bits_of_register(&keyword, size), None)
            }
            TokenKind::Readonly | TokenKind::Mutable => {
                let (array, access) = self.parse_array_reference_type()?;
                (array, Some(access))
            }
            _ => (self.parse_scalar_type()?, None),
        };
        Ok(ExternArgument {
            span: self.get_span_from(start),
            classical_type,
            access,
        })
    }

    /// `gate name(parameters) qubits { body }`
    fn parse_gate_definition(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the gate")?;
        let mut arguments = Vec::new();
        if self.accept(TokenKind::LParen) {
            if self.kind() != TokenKind::RParen {
                arguments = self.parse_identifiers("a parameter of the gate")?;
            }
            self.expect(TokenKind::RParen, "')'")?;
        }
        let qubits = self.parse_identifiers("a qubit of the gate")?;
        self.check_is_global(start, "the definition of a gate")?;
        let body = self.parse_definition_body(Base::Gate)?;
        Ok(StatementKind::QuantumGateDefinition {
            name,
            arguments,
            qubits,
            body,
        })
    }

    /// One or more names with commas between them. A comma may follow the last.
    fn parse_identifiers(&mut self, what: &str) -> Result<Vec<Identifier>> {
        let mut identifiers = vec![self.parse_identifier(what)?];
        while self.accept(TokenKind::Comma) && self.kind() == TokenKind::Identifier {
            identifiers.push(self.parse_identifier(what)?);
        }
        Ok(identifiers)
    }

    /// `delay[duration] qubits;`
    fn parse_delay(&mut self) -> Result<StatementKind> {
        self.take();
        if self.kind() != TokenKind::LBracket {
            return Err(self.get_unexpected("'[' and the duration of the delay"));
        }
        let duration = self.parse_designator()?;
        let qubits = self.parse_optional_operands()?;
        self.end_statement("a delay")?;
        Ok(StatementKind::DelayInstruction { duration, qubits })
    }

    /// `reset qubit;`
    fn parse_reset(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        if !self.is_operand_start() {
            return Err(self.get_unexpected("the qubits to reset"));
        }
        let qubits = self.parse_operand()?;
        self.end_statement("a reset")?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a 'reset' in a gate"));
        }
        Ok(StatementKind::QuantumReset { qubits })
    }

    /// `measure qubit;` or `measure qubit -> bit;`
    fn parse_measure_statement(&mut self) -> Result<StatementKind> {
        let measure = Measurement::QuantumMeasurement(self.parse_measurement()?);
        let target = match self.accept(TokenKind::Arrow) {
            true => Some(self.parse_indexed_identifier()?),
            false => None,
        };
        self.end_statement("a measurement")?;
        Ok(StatementKind::QuantumMeasurementStatement { measure, target })
    }

    /// `measure qubit`
    fn parse_measurement(&mut self) -> Result<QuantumMeasurement> {
        let start = self.index;
        self.take();
        if !self.is_operand_start() {
            return Err(self.get_unexpected("the qubits to measure"));
        }
        let qubit = self.parse_operand()?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a 'measure' in a gate"));
        }
        Ok(QuantumMeasurement {
            span: self.get_span_from(start),
            qubit,
        })
    }

    /// `name(arguments) qubits`, where a value is taken from it as from a `measure`.
    fn parse_quantum_call(&mut self) -> Result<QuantumCallExpression> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let arguments = self.parse_optional_arguments()?;
        let qubits = self.parse_operands()?;
        self.check_measures_outside_a_gate(start)?;
        Ok(QuantumCallExpression {
            span: self.get_span_from(start),
            name,
            arguments,
            qubits,
        })
    }

    fn check_measures_outside_a_gate(&self, start: usize) -> Result<()> {
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a call that measures, in a gate"));
        }
        Ok(())
    }

    /// What a declaration, an assignment or a `return` takes its value from.
    fn parse_value(&mut self) -> Result<Value> {
        Ok(match self.kind() {
            TokenKind::LBrace => Value::Expression(self.parse_array_literal()?),
            TokenKind::Measure => {
                Value::Measurement(Measurement::QuantumMeasurement(self.parse_measurement()?))
            }
            TokenKind::Identifier if self.is_quantum_call_ahead() => Value::Measurement(
                Measurement::QuantumCallExpression(self.parse_quantum_call()?),
            ),
            _ => Value::Expression(self.parse_expression()?),
        })
    }

    /// `return;` or `return value;`
    fn parse_return(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let expression = match self.kind() {
            TokenKind::Semicolon => None,
            TokenKind::LBrace => return Err(self.get_unexpected("a value to return")),
            _ => Some(self.parse_value()?),
        };
        self.end_statement("a 'return'")?;
        if !self.is_in(Base::Subroutine) && !self.is_in(Base::CalibrationDefinition) {
            return Err(self.get_error(start, "'return' outside a subroutine or a 'defcal'"));
        }
        Ok(StatementKind::ReturnStatement { expression })
    }

    /// `if (condition) body else body`
    fn parse_if(&mut self) -> Result<StatementKind> {
        self.take();
        let condition = self.parse_condition("if")?;
        let if_block = self.parse_body(false)?;
        let else_block = match self.accept(TokenKind::Else) {
            true => self.parse_body(false)?,
            false => Vec::new(),
        };
        Ok(StatementKind::BranchingStatement {
            condition,
            if_block,
            else_block,
        })
    }

    /// `while (condition) body`
    fn parse_while(&mut self) -> Result<StatementKind> {
        self.take();
        let while_condition = self.parse_condition("while")?;
        let block = self.parse_body(true)?;
        Ok(StatementKind::WhileLoop {
            while_condition,
            block,
        })
    }

    /// `(expression)` after `keyword`.
    fn parse_condition(&mut self, keyword: &str) -> Result<Expression> {
        self.expect(TokenKind::LParen, &format!("'(' after '{keyword}'"))?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RParen, "')'")?;
        Ok(condition)
    }

    /// `for type name in values body`
    fn parse_for(&mut self) -> Result<StatementKind> {
        self.take();
        let classical_type = self.parse_scalar_type()?;
        let identifier = self.parse_identifier("a name for the loop's variable")?;
        self.expect(TokenKind::In, "'in'")?;
        let set_declaration = match self.kind() {
            TokenKind::LBrace => SetDeclaration::DiscreteSet(self.parse_discrete_set()?),
            TokenKind::LBracket => {
                self.take();
                let start = self.index;
                let first = match self.kind() {
                    TokenKind::Colon => None,
                    _ => Some(self.parse_expression()?),
                };
                let range = self.parse_range(start, first)?;
                self.expect(TokenKind::RBracket, "']'")?;
                SetDeclaration::RangeDefinition(range)
            }
            _ => SetDeclaration::Expression(self.parse_expression()?),
        };
        let block = self.parse_body(true)?;
        Ok(StatementKind::ForInLoop {
            classical_type,
            identifier,
            set_declaration,
            block,
        })
    }

    /// `switch (target) { case values { statements } default { statements } }`
    fn parse_switch(&mut self) -> Result<StatementKind> {
        self.take();
        let target = self.parse_condition("switch")?;
        self.expect(TokenKind::LBrace, "'{'")?;
        let mut cases = Vec::new();
        let mut default = None;
        loop {
            let start = self.index;
            match self.kind() {
                TokenKind::Case if default.is_some() => {
                    return Err(self.get_error(start, "a 'case' after the 'default'"));
                }
                TokenKind::Case => {
                    self.take();
                    let values = self.parse_expressions()?;
                    cases.push((values, self.parse_compound_statement()?));
                }
                TokenKind::Default if default.is_some() => {
                    return Err(self.get_error(start, "a second 'default'"));
                }
                TokenKind::Default => {
                    self.take();
                    default = Some(self.parse_compound_statement()?);
                }
                _ => break,
            }
        }
        self.expect(TokenKind::RBrace, "'case', 'default' or '}'")?;
        Ok(StatementKind::SwitchStatement {
            target,
            cases,
            default,
        })
    }

    /// The statements in braces of one case of a `switch`.
    fn parse_compound_statement(&mut self) -> Result<CompoundStatement> {
        self.enter()?;
        let start = self.index;
        let statements = self.parse_scope()?;
        self.leave();
        Ok(CompoundStatement {
            span: self.get_span_from(start),
            annotations: Vec::new(),
            statements,
        })
    }

    /// `modifiers name(arguments)[duration] qubits;`, or the same with `gphase` for the name.
    /// With `-> target` after it, it is a call that measures.
    fn parse_gate_call(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let modifiers = self.parse_modifiers()?;
        if self.accept(TokenKind::Gphase) {
            let mut arguments = self.parse_optional_arguments()?;
            let qubits = self.parse_optional_operands()?;
            self.end_statement("a 'gphase'")?;
            if arguments.len() != 1 {
                return Err(self.get_error(start, "'gphase' takes one argument, the phase"));
            }
            return Ok(StatementKind::QuantumPhase {
                modifiers,
                argument: arguments.remove(0),
                qubits,
            });
        }

        let name_start = self.index;
        let name = self.parse_identifier("the name of a gate")?;
        let arguments = self.parse_optional_arguments()?;
        let duration = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        if !self.is_operand_start() {
            return Err(self.get_unexpected(&format!("the qubits '{}' acts on", name.name)));
        }
        let qubits = self.parse_operands()?;
        if self.kind() != TokenKind::Arrow {
            self.end_statement("a gate")?;
            return Ok(StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            });
        }

        if !modifiers.is_empty() || duration.is_some() {
            return Err(self.get_unexpected("';' after a gate"));
        }
        let measure = Measurement::QuantumCallExpression(QuantumCallExpression {
            span: self.get_span_from(name_start),
            name,
            arguments,
            qubits,
        });
        self.take();
        let target = Some(self.parse_indexed_identifier()?);
        self.end_statement("a measurement")?;
        self.check_measures_outside_a_gate(start)?;
        Ok(StatementKind::QuantumMeasurementStatement { measure, target })
    }

    /// `inv @`, `pow(power) @`, `ctrl(count) @` and `negctrl(count) @`, before a gate.
    fn parse_modifiers(&mut self) -> Result<Vec<QuantumGateModifier>> {
        let mut modifiers = Vec::new();
        loop {
            let start = self.index;
            let modifier = match self.kind() {
                TokenKind::Inv => GateModifierName::Inv,
                TokenKind::Pow => GateModifierName::Pow,
                TokenKind::Ctrl => GateModifierName::Ctrl,
                TokenKind::Negctrl => GateModifierName::Negctrl,
                _ => return Ok(modifiers),
            };
            let keyword = self.take().text;
            let takes_argument = match modifier {
                GateModifierName::Inv => false,
                GateModifierName::Pow => true,
                _ => self.kind() == TokenKind::LParen,
            };
            let argument = match takes_argument {
                true => {
                    self.expect(TokenKind::LParen, &format!("'(' after '{keyword}'"))?;
                    let argument = self.parse_expression()?;
                    self.expect(TokenKind::RParen, "')'")?;
                    Some(argument)
                }
                false => None,
            };
            self.expect(TokenKind::At, &format!("'@' after '{keyword}'"))?;
            modifiers.push(QuantumGateModifier {
                span: self.get_span_from(start),
                modifier,
                argument,
            });
        }
    }

    /// `target = value;`, or with another assignment operator. A value that is measured makes
    /// it a measurement.
    fn parse_assignment(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let lvalue = self.parse_indexed_identifier()?;
        let op = match self.take().text.as_str() {
            "=" => AssignmentOperator::Assign,
            "+=" => AssignmentOperator::Add,
            "-=" => AssignmentOperator::Subtract,
            "*=" => AssignmentOperator::Multiply,
            "/=" => AssignmentOperator::Divide,
            "&=" => AssignmentOperator::BitAnd,
            "|=" => AssignmentOperator::BitOr,
            "^=" => AssignmentOperator::BitXor,
            "<<=" => AssignmentOperator::ShiftLeft,
            ">>=" => AssignmentOperator::ShiftRight,
            "%=" => AssignmentOperator::Modulo,
            _ => AssignmentOperator::Power,
        };
        if self.kind() == TokenKind::LBrace {
            return Err(self.get_unexpected("a value to assign"));
        }
        let value = self.parse_value()?;
        self.end_statement("an assignment")?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "an assignment in a gate"));
        }
        Ok(match value {
            Value::Expression(rvalue) => StatementKind::ClassicalAssignment { lvalue, op, rvalue },
            Value::Measurement(measure) => StatementKind::QuantumMeasurementStatement {
                measure,
                target: Some(lvalue),
            },
        })
    }

    fn is_operand_start(&self) -> bool {
        matches!(
            self.kind(),
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// One or more qubits with commas between them. A comma may follow the last.
    fn parse_operands(&mut self) -> Result<Vec<Operand>> {
        if !self.is_operand_start() {
            return Err(self.get_unexpected("a qubit"));
        }
        let mut operands = vec![self.parse_operand()?];
        while self.accept(TokenKind::Comma) && self.is_operand_start() {
            operands.push(self.parse_operand()?);
        }
        Ok(operands)
    }

    fn parse_optional_operands(&mut self) -> Result<Vec<Operand>> {
        match self.is_operand_start() {
            true => self.parse_operands(),
            false => Ok(Vec::new()),
        }
    }

    /// A qubit or a register of them: `q`, `q[0]` or `$0`.
    fn parse_operand(&mut self) -> Result<Operand> {
        if self.kind() != TokenKind::HardwareQubit {
            return self.parse_indexed_identifier();
        }
        let token = self.take();
        Ok(Operand::Identifier(Identifier {
            span: get_span(&token, &token),
            name: token.text,
        }))
    }

    /// A name, with its indices if it has any.
    fn parse_indexed_identifier(&mut self) -> Result<Operand> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let mut indices = Vec::new();
        while self.kind() == TokenKind::LBracket {
            indices.push(self.parse_index_operator()?);
        }
        if indices.is_empty() {
            return Ok(Operand::Identifier(name));
        }
        Ok(Operand::IndexedIdentifier(IndexedIdentifier {
            span: self.get_span_from(start),
            name,
            indices,
        }))
    }

    /// Whether a name here, with any indices, has an assignment operator after it.
    fn is_assignment_ahead(&self) -> bool {
        let mut index = self.index + 1;
        while self.tokens[index].kind == TokenKind::LBracket {
            index = self.skip_group(index);
        }
        matches!(
            self.tokens[index].kind,
            TokenKind::Equals | TokenKind::CompoundAssignmentOperator
        )
    }

    /// Whether a name here has qubits after its arguments and duration, as a gate has.
    fn is_gate_call_ahead(&self) -> bool {
        let mut index = self.index + 1;
        if self.tokens[index].kind == TokenKind::LParen {
            index = self.skip_group(index);
        }
        if self.tokens[index].kind == TokenKind::LBracket {
            index = self.skip_group(index);
        }
        matches!(
            self.tokens[index].kind,
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// Whether a name here has qubits after its arguments, where a value is expected.
    fn is_quantum_call_ahead(&self) -> bool {
        let mut index = self.index + 1;
        if self.tokens[index].kind == TokenKind::LParen {
            index = self.skip_group(index);
        }
        matches!(
            self.tokens[index].kind,
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// Whether the type here is the start of a cast, `int[8](x)`, not of a declaration.
    pub(super) fn is_cast_ahead(&self) -> bool {
        let mut index = self.index + 1;
        if self.tokens[index].kind == TokenKind::LBracket {
            index = self.skip_group(index);
        }
        self.tokens[index].kind == TokenKind::LParen
    }

    /// Refuses `what` anywhere but at the top of the program. `start` is where it is.
    fn check_is_global(&self, start: usize, what: &str) -> Result<()> {
        if !self.is_global() {
            return Err(self.get_error(
                start,
                &format!(
                    "{what} belongs at the top of a program, outside every block and definition"
                ),
            ));
        }
        Ok(())
    }
}

/// The type of `creg name[size]`: bits.
fn get_bits_of_register(keyword: &crate::lexer::Token, size: Option<Expression>) -> ClassicalType {
    let mut span = get_span(keyword, keyword);
    if let Some(size) = &size {
        span.end_line = size.span.end_line;
        span.end_column = size.span.end_column;
    }
    ClassicalType {
        span,
        kind: ClassicalTypeKind::BitType {
            size: size.map(Box::new),
        },
    }
}
