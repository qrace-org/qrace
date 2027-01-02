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

//! How the parser goes on after a statement that does not parse, if it is asked to.

use crate::error::{Error, Result};

use crate::qasm::ast::Statement;
use crate::qasm::lexer::{Token, TokenKind};
use crate::qasm::parser::{Parser, Unparsed};

impl Parser {
    /// Adds the next statement to those before it. One that does not parse is an error, or is
    /// passed over if the parser is partial.
    pub(in crate::qasm::parser) fn parse_next(
        &mut self,
        statements: &mut Vec<Statement>,
    ) -> Result<()> {
        let start = self.index;
        let depth = self.depth;
        let num_contexts = self.contexts.len();
        let context = *self.get_context();
        match self.parse_statement_or_scope() {
            Ok(statement) => statements.push(statement),
            Err(error) if self.is_partial => {
                // It is because of Yahweh's loving kindnesses that we are not consumed, because his
                // compassion doesn't fail. (Lamentations 3:22)
                self.depth = depth;
                self.contexts.truncate(num_contexts);
                *self.get_context() = context;
                self.pass_over(start, error);
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    /// Notes that the block at `start` has no end. What is wrong inside it is forgotten, as most
    /// of that is only wrong for being inside.
    pub(super) fn pass_over_unclosed(&mut self, start: usize, num_unparsed: usize) {
        self.unparsed.truncate(num_unparsed);
        self.unparsed.push(Unparsed {
            span: self.get_span_from(start),
            error: self.get_unexpected("'}'"),
        });
    }

    /// Notes the statement at `start`, and moves to the next.
    pub(in crate::qasm::parser) fn pass_over(&mut self, start: usize, error: Error) {
        self.index = self.find_next_statement(start);
        self.unparsed.push(Unparsed {
            span: self.get_span_from(start),
            error,
        });
    }

    /// Where the statement after the one at `start` starts, whose mistake is at this token: after
    /// its semicolon or its block, or at a line that starts with a word, as the semicolon before
    /// it is what may be missing.
    fn find_next_statement(&self, start: usize) -> usize {
        let mut index = self.index;
        loop {
            let token = &self.tokens[index];
            match token.kind {
                TokenKind::Eof => return index,
                TokenKind::Semicolon => return index + 1,
                // It closes the block around the statement, or is itself one too many.
                TokenKind::RBrace if index > start => return index,
                TokenKind::RBrace => return index + 1,
                TokenKind::LBrace => {
                    index = self.skip_group(index);
                    if self.tokens[index].kind != TokenKind::Else {
                        return index;
                    }
                    index += 1;
                }
                _ if index > start && starts_line(&self.tokens[index - 1], token) => return index,
                _ => index += 1,
            }
        }
    }
}

/// Whether a token is a word, and the first of its line.
fn starts_line(before: &Token, token: &Token) -> bool {
    let is_word = token
        .text
        .starts_with(|character: char| character.is_alphabetic() || character == '_');
    is_word && before.end.line < token.start.line
}
