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

//! Control flow: conditions, loops, switches, returns and the statements that leave a loop.

use rfqontrol_error::Result;

use crate::ast::{CompoundStatement, Expression, SetDeclaration, StatementKind};
use crate::lexer::TokenKind;
use crate::parser::{Base, Parser};

impl Parser {
    /// `return;` or `return value;`
    pub(super) fn parse_return(&mut self) -> Result<StatementKind> {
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
    pub(super) fn parse_if(&mut self) -> Result<StatementKind> {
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
    pub(super) fn parse_while(&mut self) -> Result<StatementKind> {
        self.take();
        let while_condition = self.parse_condition("while")?;
        let block = self.parse_body(true)?;
        Ok(StatementKind::WhileLoop {
            while_condition,
            block,
        })
    }

    /// `(expression)` after `keyword`.
    pub(super) fn parse_condition(&mut self, keyword: &str) -> Result<Expression> {
        self.expect(TokenKind::LParen, &format!("'(' after '{keyword}'"))?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RParen, "')'")?;
        Ok(condition)
    }

    /// `for type name in values body`
    pub(super) fn parse_for(&mut self) -> Result<StatementKind> {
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
    pub(super) fn parse_switch(&mut self) -> Result<StatementKind> {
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
    pub(super) fn parse_compound_statement(&mut self) -> Result<CompoundStatement> {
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

    /// `break;` or `continue;`
    pub(super) fn parse_loop_exit(&mut self) -> Result<StatementKind> {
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
}
