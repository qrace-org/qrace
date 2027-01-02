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

//! Calibrations: their grammars, definitions and bodies.

use crate::error::Result;

use crate::qasm::ast::{
    CalibrationArgument, Identifier, Statement, StatementKind, SubroutineArgument,
};
use crate::qasm::lexer::{Token, TokenKind, get_calibration_tokens};
use crate::qasm::parser::types::is_type_start;
use crate::qasm::parser::{Base, Context, Parser, get_identifier};

impl Parser {
    /// `cal { body }`
    pub(super) fn parse_calibration(&mut self) -> Result<StatementKind> {
        self.take();
        self.expect(TokenKind::LBrace, "'{'")?;
        let body = self.parse_calibration_body(Base::Calibration)?;
        Ok(StatementKind::CalibrationStatement { body })
    }

    /// The statements of the body of a calibration, which the lexer kept as written, and the
    /// brace that closes it.
    pub(super) fn parse_calibration_body(&mut self, base: Base) -> Result<Vec<Statement>> {
        let mut statements = Vec::new();
        if self.kind() == TokenKind::CalibrationBlock {
            let block = self.take();
            statements = self.parse_calibration_block(&block, base)?;
        }
        self.expect(TokenKind::RBrace, "'}'")?;
        Ok(statements)
    }

    /// The statements of a body kept as written, read by a parser of its own.
    fn parse_calibration_block(&self, block: &Token, base: Base) -> Result<Vec<Statement>> {
        let mut body = Parser {
            tokens: get_calibration_tokens(&block.text, block.start)?,
            index: 0,
            contexts: vec![Context::new(base)],
            // The depth carries on, for the limit to count what is around the body too.
            depth: self.depth,
            end: "the end of the calibration",
            is_pulse: true,
            is_partial: false,
            unparsed: Vec::new(),
        };
        let mut statements = Vec::new();
        while body.kind() != TokenKind::Eof {
            if body.kind() == TokenKind::LBrace {
                return Err(body.get_unexpected("a statement of a calibration"));
            }
            statements.push(body.parse_statement()?);
        }
        Ok(statements)
    }

    /// `defcal name(arguments) qubits -> type { body }`
    pub(super) fn parse_calibration_definition(&mut self) -> Result<StatementKind> {
        self.take();
        let name = self.parse_calibration_name()?;
        let arguments = self.parse_calibration_arguments()?;
        let qubits = self.parse_calibration_qubits()?;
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

    /// The name of a `defcal`, which may be `measure`, `reset` or `delay`.
    fn parse_calibration_name(&mut self) -> Result<Identifier> {
        let is_name = matches!(
            self.kind(),
            TokenKind::Identifier | TokenKind::Measure | TokenKind::Reset | TokenKind::Delay
        );
        if !is_name {
            return Err(self.get_unexpected("the name of what the 'defcal' defines"));
        }
        Ok(get_identifier(self.take()))
    }

    /// `(a, b)` of a `defcal`, if it is there; its arguments.
    fn parse_calibration_arguments(&mut self) -> Result<Vec<CalibrationArgument>> {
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
        Ok(arguments)
    }

    /// The one or more qubits of a `defcal`. A comma may follow the last.
    fn parse_calibration_qubits(&mut self) -> Result<Vec<Identifier>> {
        let mut qubits = Vec::new();
        loop {
            if !self.is_operand_start() {
                return Err(self.get_unexpected("a qubit the 'defcal' is for"));
            }
            qubits.push(get_identifier(self.take()));
            let is_more = self.accept(TokenKind::Comma) && self.is_operand_start();
            if !is_more {
                return Ok(qubits);
            }
        }
    }

    /// An argument of a `defcal`: a parameter with its type, or a value.
    pub(super) fn parse_calibration_argument(&mut self) -> Result<CalibrationArgument> {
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
    pub(super) fn parse_named_text(&mut self) -> Result<StatementKind> {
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
}
