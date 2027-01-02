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

//! Statements.

mod calibrations;
mod declarations;
mod flow;
mod partial;
mod quantum;

use crate::error::Result;

use super::types::is_type_start;
use super::{Base, Context, Parser};
use crate::qasm::ast::{Annotation, AssignmentOperator, Statement, StatementKind, Value};
use crate::qasm::lexer::TokenKind;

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
        let start = self.index;
        let num_unparsed = self.unparsed.len();
        self.expect(TokenKind::LBrace, "'{'")?;
        let mut statements = Vec::new();
        while !matches!(self.kind(), TokenKind::RBrace | TokenKind::Eof) {
            self.parse_next(&mut statements)?;
        }
        if self.is_partial && self.kind() == TokenKind::Eof {
            self.pass_over_unclosed(start, num_unparsed);
            return Ok(statements);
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
        let added_loops = usize::from(is_loop);
        self.get_context().bodies += 1;
        self.get_context().loops += added_loops;
        let statement = self.parse_statement_or_scope()?;
        self.get_context().bodies -= 1;
        self.get_context().loops -= added_loops;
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

    /// A statement with the annotations before it, or a pragma.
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

    /// `expression;`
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
        let duration = self.parse_optional_designator()?;
        let body = self.parse_block()?;
        Ok(StatementKind::Box { duration, body })
    }

    /// `end;`
    fn parse_end(&mut self) -> Result<StatementKind> {
        self.take();
        self.end_statement("'end'")?;
        Ok(StatementKind::EndStatement)
    }

    /// Takes the `;` that ends `what`.
    fn end_statement(&mut self, what: &str) -> Result<()> {
        self.expect(TokenKind::Semicolon, &format!("';' after {what}"))?;
        Ok(())
    }

    /// `target = value;`, or with another assignment operator. A value that is measured makes
    /// it a measurement.
    fn parse_assignment(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let lvalue = self.parse_indexed_identifier()?;
        let op = get_assignment_operator(&self.take().text);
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

    /// Whether a name here, with any indices, has an assignment operator after it.
    fn is_assignment_ahead(&self) -> bool {
        let mut index = self.index + 1;
        // A name can have several indices: `a[0][1]`.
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
        let after_arguments = self.skip_optional_group(self.index + 1, TokenKind::LParen);
        let after_duration = self.skip_optional_group(after_arguments, TokenKind::LBracket);
        matches!(
            self.tokens[after_duration].kind,
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// Whether a name here has qubits after its arguments, where a value is expected.
    fn is_quantum_call_ahead(&self) -> bool {
        let after_arguments = self.skip_optional_group(self.index + 1, TokenKind::LParen);
        matches!(
            self.tokens[after_arguments].kind,
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// Whether the type here is the start of a cast, `int[8](x)`, not of a declaration.
    pub(super) fn is_cast_ahead(&self) -> bool {
        let after_size = self.skip_optional_group(self.index + 1, TokenKind::LBracket);
        self.tokens[after_size].kind == TokenKind::LParen
    }

    /// The index after the group in brackets that `opening` starts at `index`, or `index` if
    /// none starts there.
    fn skip_optional_group(&self, index: usize, opening: TokenKind) -> usize {
        if self.tokens[index].kind == opening {
            self.skip_group(index)
        } else {
            index
        }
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

/// The operator of an assignment token, written as `text`.
fn get_assignment_operator(text: &str) -> AssignmentOperator {
    match text {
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
        // The only one left is `**=`.
        _ => AssignmentOperator::Power,
    }
}
