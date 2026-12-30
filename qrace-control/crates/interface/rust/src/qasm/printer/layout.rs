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

//! What the text of a program has and its tree does not: comments, blank lines and where its
//! blocks end.

use std::collections::VecDeque;

use crate::error::Result;

use super::Printer;
use crate::qasm::ast::Statement;
use crate::qasm::lexer::{Comment, Position, Token, TokenKind, get_tokens_and_comments};

/// The layout of a program as it is being written. It is empty if only the tree is known, and
/// then nothing has a place.
#[derive(Default)]
pub(super) struct Layout {
    /// Those not written yet.
    comments: VecDeque<Comment>,
    tokens: Vec<Token>,
    /// The token that the last statement begun starts with, or that the last block ends with.
    index: usize,
    /// The last line, in the text read, of what was written last. None at the start of a block.
    last_line: Option<u32>,
}

/// Where something is in the text read: its first character and its last.
#[derive(Clone, Copy)]
pub(super) struct Place {
    start: Position,
    end: Position,
}

/// The tokens that are the braces of a block.
#[derive(Clone, Copy)]
pub(super) struct Braces {
    pub(super) start: usize,
    pub(super) end: usize,
}

impl Layout {
    /// The layout of a program that parses.
    pub(super) fn read(text: &str) -> Result<Self> {
        let (tokens, comments) = get_tokens_and_comments(text)?;
        Ok(Self {
            comments: comments.into(),
            tokens,
            index: 0,
            last_line: None,
        })
    }

    /// Where `OPENQASM 3.0;` is, in a program that starts with it.
    pub(super) fn get_version_place(&self) -> Option<Place> {
        let end = self
            .tokens
            .iter()
            .find(|token| token.kind == TokenKind::Semicolon)?;
        Some(Place {
            start: self.tokens[0].start,
            end: end.end,
        })
    }

    /// Where a statement is that is about to be written.
    pub(super) fn begin_statement(&mut self, statement: &Statement) -> Option<Place> {
        let place = get_place(statement);
        self.index = self.find_token_at(place.start)?;
        Some(place)
    }

    /// Where the braces are of a block about to be written. None if the text has none around it, as
    /// in `if (c) x q;`.
    pub(super) fn find_braces(&self, statements: &[Statement]) -> Option<Braces> {
        let (start, end) = match (statements.first(), statements.last()) {
            (Some(first), Some(last)) => {
                let start = self.find_token_at(get_place(first).start)?.checked_sub(1)?;
                (start, self.find_token_from(get_place(last).end)? + 1)
            }
            _ => self.find_empty_block()?,
        };
        let has_braces =
            self.is_kind(start, TokenKind::LBrace) && self.is_kind(end, TokenKind::RBrace);
        has_braces.then_some(Braces { start, end })
    }

    /// The token that is the next `case` or `default` of a switch being written.
    pub(super) fn find_next_case(&self) -> Option<usize> {
        let rest = self.tokens.get(self.index..)?;
        let before = (rest.iter())
            .position(|token| matches!(token.kind, TokenKind::Case | TokenKind::Default))?;
        Some(self.index + before)
    }

    /// Moves to the `else` of an `if` whose block was written last, if the text has one: an
    /// `else` of an `if` within that block may have been left out before it.
    pub(super) fn begin_else(&mut self, if_block: &[Statement]) {
        let after = self.find_token_after(if_block);
        if let Some(index) = after.filter(|index| self.is_kind(*index, TokenKind::Else)) {
            self.index = index;
        }
    }

    /// Whether the `else` begun has a comment in its braces, and no statement.
    pub(super) fn has_comment_in_else(&self) -> bool {
        let index = self.index;
        let is_empty_else = self.is_kind(index, TokenKind::Else)
            && self.is_kind(index + 1, TokenKind::LBrace)
            && self.is_kind(index + 2, TokenKind::RBrace);
        if !is_empty_else {
            return false;
        }
        let (open, close) = (self.tokens[index + 1].start, self.tokens[index + 2].start);
        (self.comments.iter()).any(|comment| open < comment.start && comment.start < close)
    }

    /// Where the block written last ends, at its brace.
    pub(super) fn get_block_end(&self) -> Option<Place> {
        self.get_token_place(self.index)
    }

    /// The token after the block written last.
    pub(super) fn find_next_token(&self) -> Option<usize> {
        let index = self.index + 1;
        (index < self.tokens.len()).then_some(index)
    }

    pub(super) fn get_token_place(&self, index: usize) -> Option<Place> {
        let token = self.tokens.get(index)?;
        Some(Place {
            start: token.start,
            end: token.end,
        })
    }

    /// The token after a block that was written last: after its closing brace, or after its
    /// last statement if it has no braces.
    fn find_token_after(&self, block: &[Statement]) -> Option<usize> {
        let Some(last) = block.last() else {
            return Some(self.index + 1);
        };
        let end = match self.find_braces(block) {
            Some(braces) => braces.end,
            None => self.find_token_from(get_place(last).end)?,
        };
        Some(end + 1)
    }

    fn is_kind(&self, index: usize, kind: TokenKind) -> bool {
        self.tokens
            .get(index)
            .is_some_and(|token| token.kind == kind)
    }

    /// The first token that starts at a position or after it.
    fn find_token_at(&self, position: Position) -> Option<usize> {
        let index = (self.tokens).partition_point(|token| token.start < position);
        (index < self.tokens.len()).then_some(index)
    }

    /// The first token that ends at a position or after it.
    fn find_token_from(&self, position: Position) -> Option<usize> {
        let index = self.tokens.partition_point(|token| token.end < position);
        (index < self.tokens.len()).then_some(index)
    }

    /// The braces of the next block with nothing in it.
    fn find_empty_block(&self) -> Option<(usize, usize)> {
        let pairs = self.tokens.get(self.index..)?.windows(2);
        let before = pairs.into_iter().position(|pair| {
            pair[0].kind == TokenKind::LBrace && pair[1].kind == TokenKind::RBrace
        })?;
        let start = self.index + before;
        Some((start, start + 1))
    }

    /// The next comment, if it is before a position.
    fn take_comment_before(&mut self, position: Position) -> Option<Comment> {
        let is_before = self.comments.front()?.start < position;
        if is_before {
            self.comments.pop_front()
        } else {
            None
        }
    }

    /// The next comment, if it is within what is at a place, or follows it on its last line.
    fn take_comment_beside(&mut self, place: Place) -> Option<Comment> {
        let start = self.comments.front()?.start;
        let next_token = self.find_token_from(place.end)? + 1;
        let is_next = self
            .tokens
            .get(next_token)
            .is_none_or(|token| start < token.start);
        let is_beside = start < place.end || (start.line == place.end.line && is_next);
        if is_beside {
            self.comments.pop_front()
        } else {
            None
        }
    }
}

/// Where a statement is in the text read.
fn get_place(statement: &Statement) -> Place {
    let span = statement.span;
    Place {
        start: Position {
            line: span.start_line,
            column: span.start_column,
        },
        end: Position {
            line: span.end_line,
            column: span.end_column,
        },
    }
}

impl Printer {
    /// Starts what is after a brace, with the comments that are before the brace.
    pub(super) fn open_brace(&mut self, brace: Option<usize>) {
        // No blank line is the first of a block.
        self.layout.last_line = None;
        self.write_comments_before_token(brace);
        self.layout.last_line = None;
    }

    /// Ends what is before a brace, with the comments that are left there.
    pub(super) fn close_brace(&mut self, brace: Option<usize>) {
        self.write_comments_before_token(brace);
        if let Some(index) = brace {
            self.layout.index = index;
        }
    }

    /// Writes what is above something in the text read: comments and a blank line.
    pub(super) fn start_line(&mut self, place: Option<Place>) {
        if let Some(place) = place {
            self.write_comments_before(place.start);
            self.write_blank_line_before(place.start.line);
        }
    }

    /// Ends the line of what is at a place, with the comments within and beside it.
    pub(super) fn end_line(&mut self, place: Option<Place>) {
        if let Some(place) = place {
            self.write_comments_beside(place);
        }
        self.write("\n");
    }

    fn write_comments_before_token(&mut self, index: Option<usize>) {
        if let Some(place) = index.and_then(|index| self.layout.get_token_place(index)) {
            self.write_comments_before(place.start);
        }
    }

    /// Writes the comments that are before a position, a line each.
    fn write_comments_before(&mut self, position: Position) {
        while let Some(comment) = self.layout.take_comment_before(position) {
            self.write_comment_line(&comment);
        }
    }

    /// Writes the comments that are left, a line each.
    pub(super) fn write_last_comments(&mut self) {
        while let Some(comment) = self.layout.comments.pop_front() {
            self.write_comment_line(&comment);
        }
    }

    fn write_comment_line(&mut self, comment: &Comment) {
        self.write_blank_line_before(comment.start.line);
        self.write_indent();
        self.write(comment.text.trim_end());
        self.write("\n");
        self.layout.last_line = Some(comment.end.line);
    }

    /// Writes a blank line if the text read has any between the last line written and this one.
    fn write_blank_line_before(&mut self, line: u32) {
        let last_line = self.layout.last_line;
        if last_line.is_some_and(|last_line| line > last_line + 1) {
            self.write("\n");
        }
    }

    fn write_comments_beside(&mut self, place: Place) {
        let mut last_line = place.end.line;
        // Nothing can follow a `//` on its line. What follows a comment on another line than the
        // statement is on a line of its own when this is read again.
        let mut is_line_taken = false;
        while let Some(comment) = self.layout.take_comment_beside(place) {
            if is_line_taken {
                self.write("\n");
                self.write_indent();
            } else {
                self.write(" ");
            }
            self.write(comment.text.trim_end());
            is_line_taken |=
                comment.text.starts_with("//") || comment.end.line > comment.start.line;
            last_line = last_line.max(comment.end.line);
        }
        self.layout.last_line = Some(last_line);
    }
}
