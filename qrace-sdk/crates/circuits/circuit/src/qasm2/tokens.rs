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

//! The words of an OpenQASM 2 program, and where each is in its text.

use qrace_control_error::Position;

/// What kind of word a token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TokenKind {
    /// A name or a keyword: `qreg`, `q`, `pi`.
    Name,
    /// `2`, `0.5`, `.5` or `1e-3`.
    Number,
    /// `"qelib1.inc"`, with its quotes.
    Text,
    /// Any other character that is no space: `(`, `^`, `;`.
    Symbol,
}

/// One word of a program. `start` and `end` are where it is in the text, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Token<'text> {
    pub(super) kind: TokenKind,
    // `&'text str` is a piece of the program's text, borrowed and not copied: the token lasts
    // no longer than the text does.
    pub(super) text: &'text str,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) line: u32,
    pub(super) column: u32,
}

/// The tokens of a program, in order. Spaces and comments are left out.
pub(super) fn get_tokens(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut reader = Reader::new(text);
    while let Some(character) = reader.peek() {
        if character.is_whitespace() {
            reader.advance();
        } else if reader.is_at("//") {
            reader.skip_line();
        } else if reader.is_at("/*") {
            reader.skip_comment();
        } else {
            tokens.push(reader.read_token(character));
        }
    }
    tokens
}

/// Where a comment starts that the text ends in: a `/*` with no `*/` after it.
pub(super) fn find_open_comment(text: &str) -> Option<Position> {
    let mut reader = Reader::new(text);
    while let Some(character) = reader.peek() {
        let position = Position {
            line: reader.line,
            column: reader.column,
        };
        if reader.is_at("//") {
            reader.skip_line();
        } else if reader.is_at("/*") {
            if !text[reader.offset + 2..].contains("*/") {
                return Some(position);
            }
            reader.skip_comment();
        } else if character.is_whitespace() {
            reader.advance();
        } else {
            reader.read_token(character);
        }
    }
    None
}

/// A place in a text, moved forward as the text is read.
struct Reader<'text> {
    text: &'text str,
    offset: usize,
    line: u32,
    column: u32,
}

impl<'text> Reader<'text> {
    fn new(text: &'text str) -> Self {
        Self {
            text,
            offset: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.text[self.offset..].chars().next()
    }

    fn is_at(&self, start: &str) -> bool {
        self.text[self.offset..].starts_with(start)
    }

    fn advance(&mut self) {
        let Some(character) = self.peek() else {
            return;
        };
        self.offset += character.len_utf8();
        if character == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
    }

    fn skip_line(&mut self) {
        while self.peek().is_some_and(|character| character != '\n') {
            self.advance();
        }
    }

    /// Moves to after the `*/` of the `/*` that is here, or to the end of the text if there is none.
    fn skip_comment(&mut self) {
        // Past the `/*` first, as its `*` is not that of a `*/`.
        self.advance();
        self.advance();
        while self.peek().is_some() && !self.is_at("*/") {
            self.advance();
        }
        self.advance();
        self.advance();
    }

    /// Reads the token that starts here, with `first` as its first character.
    fn read_token(&mut self, first: char) -> Token<'text> {
        let (start, line, column) = (self.offset, self.line, self.column);
        let kind = if is_name_start(first) {
            self.skip_while(is_name_part);
            TokenKind::Name
        } else if first.is_ascii_digit() || self.is_at_fraction() {
            self.skip_number();
            TokenKind::Number
        } else if first == '"' || first == '\'' {
            self.advance();
            self.skip_while(|character| character != first && character != '\n');
            self.advance();
            TokenKind::Text
        } else {
            self.advance();
            TokenKind::Symbol
        };
        Token {
            kind,
            text: &self.text[start..self.offset],
            start,
            end: self.offset,
            line,
            column,
        }
    }

    /// Whether a number that starts with its point is here: `.5`
    fn is_at_fraction(&self) -> bool {
        let mut characters = self.text[self.offset..].chars();
        let is_point = characters.next() == Some('.');
        is_point
            && characters
                .next()
                .is_some_and(|digit| digit.is_ascii_digit())
    }

    /// Moves past the digits of a number, its fraction and its power of ten: `12`, `0.5`,
    /// `.5`, `1e-3`.
    fn skip_number(&mut self) {
        self.skip_while(|character| character.is_ascii_digit() || character == '.');
        if !matches!(self.peek(), Some('e' | 'E')) {
            return;
        }
        self.advance();
        if matches!(self.peek(), Some('+' | '-')) {
            self.advance();
        }
        self.skip_while(|character| character.is_ascii_digit());
    }

    // `impl Fn(char) -> bool` is any function that takes a character and says yes or no.
    fn skip_while(&mut self, is_wanted: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&is_wanted) {
            self.advance();
        }
    }
}

fn is_name_start(character: char) -> bool {
    character.is_alphabetic() || character == '_'
}

fn is_name_part(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
