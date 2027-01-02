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

//! Builds the syntax tree from the tokens, by recursive descent.
//!
//! It takes what the reference's grammar takes, and refuses what the reference refuses after
//! parsing: a `measure` in a gate, a `break` outside a loop, and the like.

mod expressions;
mod statements;
mod types;

use crate::error::{Error, ErrorKind, Result};

use crate::qasm::ast::{Identifier, Program, Span};
use crate::qasm::lexer::{
    Token, TokenKind, get_error_at, get_readable_tokens, get_shown_position, get_tokens,
};

/// How deep statements and expressions may nest. It keeps the parser, and whoever walks the
/// tree after it, within a small stack: a wrapper may call from a thread with 512 KiB, and at
/// this depth a release build parses and writes a tree in under 200 KiB.
const MAX_DEPTH: usize = 64;
/// The most characters of a token that an error quotes.
const LONGEST_QUOTE: usize = 24;

/// Parses the text of an OpenQASM 3 program.
///
/// An error is `InvalidInput` and starts with its line and column, `Unsupported` for a version
/// other than 3.0 and 3.1.
pub fn parse(text: &str) -> Result<Program> {
    Parser::of_program(get_tokens(text)?).parse_program()
}

/// Parses what it can of a program, as an editor needs while it is being typed: the statements
/// that parse, and those that do not. [`parse`] takes a program if none is left unparsed.
pub fn parse_partly(text: &str) -> (Program, Vec<Unparsed>) {
    let mut parser = Parser::of_program(get_readable_tokens(text));
    parser.is_partial = true;
    let program = parser.parse_program().unwrap_or_else(|error| {
        let span = parser.get_program_span();
        parser.unparsed.push(Unparsed { span, error });
        Program {
            span,
            statements: Vec::new(),
            version: None,
        }
    });
    (program, parser.unparsed)
}

/// A statement that does not parse.
#[derive(Debug, Clone)]
pub struct Unparsed {
    /// From its start to where the next statement is taken to start.
    pub span: Span,
    pub error: Error,
}

/// The tokens of a program, and where in them and in the tree the parser is.
struct Parser {
    /// The last token is the end of the program.
    tokens: Vec<Token>,
    index: usize,
    /// The program, and inside it the gate or subroutine being defined.
    contexts: Vec<Context>,
    depth: usize,
    /// What the last token is the end of, for an error that meets it.
    end: &'static str,
    /// Whether this is the body of a calibration, which is in OpenPulse.
    is_pulse: bool,
    /// Whether a statement that does not parse is passed over, and added to `unparsed`.
    is_partial: bool,
    unparsed: Vec<Unparsed>,
}

/// What some statements are only allowed in, or out of.
#[derive(Clone, Copy)]
struct Context {
    base: Base,
    /// How many bodies, of an `if`, a loop, a box or a definition, the parser is inside.
    bodies: usize,
    loops: usize,
}

/// What kind of thing a context is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Base {
    Program,
    Gate,
    Subroutine,
    /// The body of a `cal`.
    Calibration,
    /// The body of a `defcal`, which may return a value.
    CalibrationDefinition,
}

impl Context {
    fn new(base: Base) -> Self {
        Self {
            base,
            bodies: 0,
            loops: 0,
        }
    }
}

impl Parser {
    fn of_program(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            index: 0,
            contexts: vec![Context::new(Base::Program)],
            depth: 0,
            end: "the end of the program",
            is_pulse: false,
            is_partial: false,
            unparsed: Vec::new(),
        }
    }

    fn parse_program(&mut self) -> Result<Program> {
        let version = match self.parse_version() {
            Ok(version) => version,
            Err(error) if self.is_partial && error.kind != ErrorKind::Unsupported => {
                self.pass_over(0, error);
                None
            }
            Err(error) => return Err(error),
        };
        let mut statements = Vec::new();
        while self.kind() != TokenKind::Eof {
            self.parse_next(&mut statements)?;
        }
        Ok(Program {
            span: self.get_program_span(),
            statements,
            version,
        })
    }

    /// From the first token to the last. A program without any is an empty span at its start.
    fn get_program_span(&self) -> Span {
        if self.index > 0 {
            return self.get_span_from(0);
        }
        Span {
            start_line: 1,
            start_column: 0,
            end_line: 1,
            end_column: 0,
        }
    }

    /// `OPENQASM 3.0;`, which only the start of a program can have.
    fn parse_version(&mut self) -> Result<Option<String>> {
        if !self.accept(TokenKind::Openqasm) {
            return Ok(None);
        }
        let version = self.expect(TokenKind::VersionSpecifier, "a version")?;
        self.expect(TokenKind::Semicolon, "';' after the version")?;
        if !is_supported_version(&version.text) {
            return Err(Error::at(
                ErrorKind::Unsupported,
                get_shown_position(version.start),
                format!(
                    "OpenQASM {} is not supported; versions 3.0 and 3.1 are",
                    version.text
                ),
            ));
        }
        Ok(Some(version.text))
    }

    /// The kind of the token the parser is at.
    fn kind(&self) -> TokenKind {
        self.tokens[self.index].kind
    }

    /// The kind of the token `offset` after this one; past the end, the end of the program.
    fn kind_at(&self, offset: usize) -> TokenKind {
        let last = self.tokens.len() - 1;
        self.tokens[(self.index + offset).min(last)].kind
    }

    /// Returns this token and moves to the next. The end of the program is never moved past.
    fn take(&mut self) -> Token {
        let token = self.tokens[self.index].clone();
        if token.kind != TokenKind::Eof {
            self.index += 1;
        }
        token
    }

    /// Moves past this token if it is of the kind given.
    fn accept(&mut self, kind: TokenKind) -> bool {
        let is_accepted = self.kind() == kind;
        if is_accepted {
            self.take();
        }
        is_accepted
    }

    /// Takes a token of the kind given. `what` names it in the error if another is there.
    fn expect(&mut self, kind: TokenKind, what: &str) -> Result<Token> {
        if self.kind() != kind {
            return Err(self.get_unexpected(what));
        }
        Ok(self.take())
    }

    /// Takes a name. `what` names it in the error if something else is there.
    fn parse_identifier(&mut self, what: &str) -> Result<Identifier> {
        let token = self.expect(TokenKind::Identifier, what)?;
        Ok(get_identifier(token))
    }

    /// The span from the token at `start` to the last one taken.
    fn get_span_from(&self, start: usize) -> Span {
        let end = self.index.saturating_sub(1).max(start);
        get_span(&self.tokens[start], &self.tokens[end])
    }

    /// An error that says what was expected where this token is.
    fn get_unexpected(&self, what: &str) -> Error {
        let token = &self.tokens[self.index];
        if token.kind == TokenKind::Unreadable {
            return get_error_at(token.start, &token.text);
        }
        let found = self.quote_token(token);
        get_error_at(token.start, &format!("expected {what}, found {found}"))
    }

    /// A token as an error names it: in quotes, cut short if it is long.
    fn quote_token(&self, token: &Token) -> String {
        if token.kind == TokenKind::Eof {
            return self.end.to_owned();
        }
        if token.text.chars().count() > LONGEST_QUOTE {
            let start: String = token.text.chars().take(LONGEST_QUOTE).collect();
            return format!("'{start}...'");
        }
        format!("'{}'", token.text)
    }

    /// An error at the start of the token at `index`.
    fn get_error(&self, index: usize, message: &str) -> Error {
        get_error_at(self.tokens[index].start, message)
    }

    /// Goes one level deeper into a nested statement or expression.
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        self.check_depth(0)
    }

    /// Comes back out of what [`Self::enter`] went into.
    fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Refuses a tree deeper than the limit. `links` counts what a chain such as `a + b + c`
    /// adds to it: it nests in the tree, though not in the text.
    fn check_depth(&self, links: usize) -> Result<()> {
        if self.depth + links > MAX_DEPTH {
            return Err(self.get_error(
                self.index.min(self.tokens.len() - 1),
                &format!("nested more than {MAX_DEPTH} deep"),
            ));
        }
        Ok(())
    }

    /// The innermost context, to change.
    // `&mut Context` lends the context itself rather than a copy of it.
    fn get_context(&mut self) -> &mut Context {
        self.contexts
            .last_mut()
            .expect("the program is always a context")
    }

    /// Not in a gate, a subroutine, or the body of an `if`, a loop or a box.
    fn is_global(&self) -> bool {
        self.contexts.len() == 1 && self.contexts[0].bodies == 0
    }

    /// Refuses what the grammar of OpenPulse leaves out of the body of a calibration.
    fn check_is_for_calibration(&self) -> Result<()> {
        let is_calibration = matches!(
            self.contexts[0].base,
            Base::Calibration | Base::CalibrationDefinition
        );
        if !is_calibration {
            return Ok(());
        }
        let is_refused = match self.kind() {
            TokenKind::Cal | TokenKind::Defcal | TokenKind::Defcalgrammar | TokenKind::Openqasm => {
                true
            }
            TokenKind::Gate | TokenKind::Creg | TokenKind::Qreg | TokenKind::Measure => {
                self.is_global()
            }
            _ => false,
        };
        if is_refused {
            return Err(self.get_unexpected("a statement of a calibration"));
        }
        Ok(())
    }

    /// Whether the innermost context is of this kind.
    fn is_in(&self, base: Base) -> bool {
        self.contexts
            .last()
            .is_some_and(|context| context.base == base)
    }

    /// Whether a loop is around, inside the innermost context.
    fn is_in_loop(&self) -> bool {
        self.contexts
            .last()
            .is_some_and(|context| context.loops > 0)
    }

    /// The index after the bracket that closes the one at `index`, of any kind of bracket.
    fn skip_group(&self, index: usize) -> usize {
        let mut depth = 0_usize;
        for (offset, token) in self.tokens[index..].iter().enumerate() {
            match token.kind {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return index + offset + 1;
                    }
                }
                TokenKind::Eof => return index + offset,
                _ => {}
            }
        }
        self.tokens.len() - 1
    }
}

/// Whether the parser reads this version of OpenQASM: 3, 3.0 or 3.1.
fn is_supported_version(version: &str) -> bool {
    let mut parts = version.split('.').map(str::parse::<u32>);
    let major = parts.next();
    let minor = parts.next();
    major == Some(Ok(3)) && matches!(minor, None | Some(Ok(0 | 1))) && parts.next().is_none()
}

/// The name that a token is.
fn get_identifier(token: Token) -> Identifier {
    Identifier {
        span: get_span(&token, &token),
        name: token.text,
    }
}

/// The span from the start of one token to the end of another.
fn get_span(first: &Token, last: &Token) -> Span {
    Span {
        start_line: first.start.line,
        start_column: first.start.column,
        end_line: last.end.line,
        end_column: last.end.column,
    }
}

/// The span from the start of one to the end of another.
fn get_joined_span(first: Span, last: Span) -> Span {
    Span {
        end_line: last.end_line,
        end_column: last.end_column,
        // The other fields are those of `first`.
        ..first
    }
}
