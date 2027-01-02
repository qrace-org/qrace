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

//! Cuts the text of a program into tokens, as the reference's lexer does.
//!
//! Like it, the lexer reads some stretches of the text by other rules: the version after
//! `OPENQASM`, the text after `include`, the rest of the line of a pragma or an annotation,
//! the header of a `defcal`, and the body of a calibration, which it keeps as written.

use crate::error::{Error, ErrorKind, Result};

/// What a token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Openqasm,
    Include,
    Defcalgrammar,
    Def,
    Cal,
    Defcal,
    Gate,
    Extern,
    Box,
    Let,
    Break,
    Continue,
    If,
    Else,
    End,
    Return,
    For,
    While,
    In,
    Switch,
    Case,
    Default,
    Nop,
    Pragma,
    AnnotationKeyword,
    Input,
    Output,
    Const,
    Readonly,
    Mutable,
    Qreg,
    Qubit,
    Creg,
    Bool,
    Bit,
    Int,
    Uint,
    Float,
    Angle,
    Complex,
    Array,
    Void,
    Duration,
    Stretch,
    /// `port`, `frame` and `waveform`: types of OpenPulse, known only in a calibration.
    Port,
    Frame,
    Waveform,
    Gphase,
    Inv,
    Pow,
    Ctrl,
    Negctrl,
    Dim,
    Durationof,
    Delay,
    Reset,
    Measure,
    Barrier,
    BooleanLiteral,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    LParen,
    RParen,
    Colon,
    Semicolon,
    Dot,
    Comma,
    Equals,
    Arrow,
    Plus,
    DoublePlus,
    Minus,
    Asterisk,
    DoubleAsterisk,
    Slash,
    Percent,
    Pipe,
    DoublePipe,
    Ampersand,
    DoubleAmpersand,
    Caret,
    At,
    Tilde,
    ExclamationPoint,
    EqualityOperator,
    CompoundAssignmentOperator,
    ComparisonOperator,
    BitshiftOperator,
    Imag,
    ImaginaryLiteral,
    BinaryIntegerLiteral,
    OctalIntegerLiteral,
    DecimalIntegerLiteral,
    HexIntegerLiteral,
    Identifier,
    HardwareQubit,
    FloatLiteral,
    TimingLiteral,
    BitstringLiteral,
    VersionSpecifier,
    StringLiteral,
    RemainingLineContent,
    CalibrationBlock,
    /// The rest of a line that no token starts. Its text is what is wrong with it.
    Unreadable,
    Eof,
}

/// A line, from 1, and a column, from 0, in characters. One is less than another if it is before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Position {
    pub line: u32,
    pub column: u32,
}

/// A word, number or sign of a program, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub start: Position,
    /// Its last character. For the end of the program, where the text ends.
    pub end: Position,
}

/// A comment of a program, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Comment {
    /// As written, with its `//` or its `/*` and `*/`.
    pub text: String,
    pub start: Position,
    /// Its last character.
    pub end: Position,
}

/// Which rules the lexer reads by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Default,
    /// After `OPENQASM`.
    Version,
    /// After `include` or `defcalgrammar`.
    Text,
    /// After `pragma` or an annotation's keyword.
    RestOfLine,
    /// After `cal`.
    CalHeader,
    /// After `defcal`. Only what a definition's header takes is a keyword here.
    DefcalHeader,
    /// Inside the braces of a `cal` or `defcal`.
    CalBody,
}

const KEYWORDS: &[(&str, TokenKind)] = &[
    ("OPENQASM", TokenKind::Openqasm),
    ("include", TokenKind::Include),
    ("defcalgrammar", TokenKind::Defcalgrammar),
    ("def", TokenKind::Def),
    ("cal", TokenKind::Cal),
    ("defcal", TokenKind::Defcal),
    ("gate", TokenKind::Gate),
    ("extern", TokenKind::Extern),
    ("box", TokenKind::Box),
    ("let", TokenKind::Let),
    ("break", TokenKind::Break),
    ("continue", TokenKind::Continue),
    ("if", TokenKind::If),
    ("else", TokenKind::Else),
    ("end", TokenKind::End),
    ("return", TokenKind::Return),
    ("for", TokenKind::For),
    ("while", TokenKind::While),
    ("in", TokenKind::In),
    ("switch", TokenKind::Switch),
    ("case", TokenKind::Case),
    ("default", TokenKind::Default),
    ("nop", TokenKind::Nop),
    ("pragma", TokenKind::Pragma),
    ("input", TokenKind::Input),
    ("output", TokenKind::Output),
    ("const", TokenKind::Const),
    ("readonly", TokenKind::Readonly),
    ("mutable", TokenKind::Mutable),
    ("void", TokenKind::Void),
    ("stretch", TokenKind::Stretch),
    ("gphase", TokenKind::Gphase),
    ("inv", TokenKind::Inv),
    ("pow", TokenKind::Pow),
    ("ctrl", TokenKind::Ctrl),
    ("negctrl", TokenKind::Negctrl),
    ("durationof", TokenKind::Durationof),
    ("barrier", TokenKind::Barrier),
    ("true", TokenKind::BooleanLiteral),
    ("false", TokenKind::BooleanLiteral),
    ("im", TokenKind::Imag),
];

/// The keywords that are also keywords in the header of a `defcal`.
const HEADER_KEYWORDS: &[(&str, TokenKind)] = &[
    ("qreg", TokenKind::Qreg),
    ("qubit", TokenKind::Qubit),
    ("creg", TokenKind::Creg),
    ("bool", TokenKind::Bool),
    ("bit", TokenKind::Bit),
    ("int", TokenKind::Int),
    ("uint", TokenKind::Uint),
    ("angle", TokenKind::Angle),
    ("float", TokenKind::Float),
    ("complex", TokenKind::Complex),
    ("array", TokenKind::Array),
    ("duration", TokenKind::Duration),
    ("measure", TokenKind::Measure),
    ("delay", TokenKind::Delay),
    ("reset", TokenKind::Reset),
];

/// Operators, the longest of those with the same start first.
const OPERATORS: &[(&str, TokenKind)] = &[
    ("**=", TokenKind::CompoundAssignmentOperator),
    ("<<=", TokenKind::CompoundAssignmentOperator),
    (">>=", TokenKind::CompoundAssignmentOperator),
    ("+=", TokenKind::CompoundAssignmentOperator),
    ("-=", TokenKind::CompoundAssignmentOperator),
    ("*=", TokenKind::CompoundAssignmentOperator),
    ("/=", TokenKind::CompoundAssignmentOperator),
    ("&=", TokenKind::CompoundAssignmentOperator),
    ("|=", TokenKind::CompoundAssignmentOperator),
    ("^=", TokenKind::CompoundAssignmentOperator),
    ("%=", TokenKind::CompoundAssignmentOperator),
    ("==", TokenKind::EqualityOperator),
    ("!=", TokenKind::EqualityOperator),
    (">=", TokenKind::ComparisonOperator),
    ("<=", TokenKind::ComparisonOperator),
    (">>", TokenKind::BitshiftOperator),
    ("<<", TokenKind::BitshiftOperator),
    ("->", TokenKind::Arrow),
    ("++", TokenKind::DoublePlus),
    ("**", TokenKind::DoubleAsterisk),
    ("||", TokenKind::DoublePipe),
    ("&&", TokenKind::DoubleAmpersand),
    (">", TokenKind::ComparisonOperator),
    ("<", TokenKind::ComparisonOperator),
    ("[", TokenKind::LBracket),
    ("]", TokenKind::RBracket),
    ("{", TokenKind::LBrace),
    ("}", TokenKind::RBrace),
    ("(", TokenKind::LParen),
    (")", TokenKind::RParen),
    (":", TokenKind::Colon),
    (";", TokenKind::Semicolon),
    (".", TokenKind::Dot),
    (",", TokenKind::Comma),
    ("=", TokenKind::Equals),
    ("+", TokenKind::Plus),
    ("-", TokenKind::Minus),
    ("*", TokenKind::Asterisk),
    ("/", TokenKind::Slash),
    ("%", TokenKind::Percent),
    ("|", TokenKind::Pipe),
    ("&", TokenKind::Ampersand),
    ("^", TokenKind::Caret),
    ("@", TokenKind::At),
    ("~", TokenKind::Tilde),
    ("!", TokenKind::ExclamationPoint),
];

/// The operators the header of a `defcal` takes.
const HEADER_OPERATORS: &[&str] = &[
    ">>", "<<", "->", "[", "]", "{", "(", ")", ",", "+", "-", "*", "/",
];

/// Units of time, the longest of those with the same start first.
const TIME_UNITS: &[&str] = &["dt", "ns", "us", "µs", "ms", "s"];

const BYTE_ORDER_MARK: char = '\u{feff}';

/// The words that are types in a calibration and names anywhere else.
const PULSE_KEYWORDS: &[(&str, TokenKind)] = &[
    ("port", TokenKind::Port),
    ("frame", TokenKind::Frame),
    ("waveform", TokenKind::Waveform),
];

/// Cuts a program into tokens. The last is the end of the program.
pub(crate) fn get_tokens(text: &str) -> Result<Vec<Token>> {
    Ok(read_program(text)?.tokens)
}

/// Does as [`get_tokens`], with a line as `Unreadable` from where no token can be read.
pub(crate) fn get_readable_tokens(text: &str) -> Vec<Token> {
    let mut lexer = Lexer::of_program(text);
    while lexer.index < lexer.characters.len() {
        if let Err(error) = lexer.read_next() {
            lexer.skip_line(error.message);
        }
    }
    lexer.add_end();
    lexer.tokens
}

/// The tokens and the comments of a program, with those of its calibrations in place of their
/// bodies.
pub(crate) fn get_tokens_and_comments(text: &str) -> Result<(Vec<Token>, Vec<Comment>)> {
    let program = read_program(text)?;
    let mut tokens = Vec::new();
    let mut comments = program.comments;
    for token in program.tokens {
        if token.kind != TokenKind::CalibrationBlock {
            tokens.push(token);
            continue;
        }
        let mut body = read_whole(&token.text, token.start, true)?;
        // The last is the end of the body, and not of the program.
        body.tokens.pop();
        tokens.append(&mut body.tokens);
        comments.append(&mut body.comments);
    }
    comments.sort_by_key(|comment| comment.start);
    Ok((tokens, comments))
}

/// The highest `i` of a hardware qubit `$i` that a program names, in its calibrations too.
/// One too large for a `u64` is `u64::MAX`.
pub fn get_highest_hardware_qubit(text: &str) -> Result<Option<u64>> {
    let mut highest = None;
    for token in get_tokens(text)? {
        let number = match token.kind {
            TokenKind::HardwareQubit => Some(get_qubit_number(&token)),
            TokenKind::CalibrationBlock => get_highest_in_calibration(&token)?,
            _ => None,
        };
        // `None` counts as lower than any number, so a token without one changes nothing.
        highest = highest.max(number);
    }
    Ok(highest)
}

/// The tokens of the body of a calibration, which starts at `start` in its program.
pub(crate) fn get_calibration_tokens(text: &str, start: Position) -> Result<Vec<Token>> {
    Ok(read_whole(text, start, true)?.tokens)
}

/// The highest number of a hardware qubit in the body of a calibration.
fn get_highest_in_calibration(block: &Token) -> Result<Option<u64>> {
    let tokens = get_calibration_tokens(&block.text, block.start)?;
    let qubits = tokens
        .iter()
        .filter(|token| token.kind == TokenKind::HardwareQubit);
    Ok(qubits.map(get_qubit_number).max())
}

/// The `i` of the token `$i`.
fn get_qubit_number(token: &Token) -> u64 {
    token
        .text
        .trim_start_matches('$')
        .parse()
        .unwrap_or(u64::MAX)
}

fn read_program(text: &str) -> Result<Lexer> {
    Lexer::of_program(text).read_to_end()
}

/// Reads a whole program or the body of a calibration into tokens, and an end.
fn read_whole(text: &str, start: Position, is_pulse: bool) -> Result<Lexer> {
    Lexer::new(text, start, is_pulse).read_to_end()
}

/// Where the lexer is in a text, and the tokens and comments read so far.
struct Lexer {
    characters: Vec<char>,
    index: usize,
    /// Where the character at `index` is.
    position: Position,
    mode: Mode,
    /// Whether this is the body of a calibration, which has the types of OpenPulse.
    is_pulse: bool,
    tokens: Vec<Token>,
    comments: Vec<Comment>,
}

impl Lexer {
    fn of_program(text: &str) -> Self {
        // A byte order mark, which some editors start a file with, is not part of the program.
        let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
        Self::new(text, Position { line: 1, column: 0 }, false)
    }

    fn new(text: &str, start: Position, is_pulse: bool) -> Self {
        Self {
            characters: text.chars().collect(),
            index: 0,
            position: start,
            mode: Mode::Default,
            is_pulse,
            tokens: Vec::new(),
            comments: Vec::new(),
        }
    }

    fn read_to_end(mut self) -> Result<Self> {
        while self.index < self.characters.len() {
            self.read_next()?;
        }
        self.add_end();
        Ok(self)
    }

    fn add_end(&mut self) {
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            text: String::new(),
            start: self.position,
            end: self.position,
        });
    }

    /// Reads one token, or skips one stretch of blanks or one comment.
    fn read_next(&mut self) -> Result<()> {
        match self.mode {
            Mode::Default => self.read_in_program(false),
            Mode::DefcalHeader => self.read_in_program(true),
            Mode::Version => self.read_version(),
            Mode::Text => self.read_text(),
            Mode::RestOfLine => {
                self.read_rest_of_line();
                Ok(())
            }
            Mode::CalHeader => self.read_calibration_header(),
            Mode::CalBody => self.read_calibration_body(),
        }
    }

    /// Reads by the rules of a program, or of the header of a `defcal`.
    fn read_in_program(&mut self, is_header: bool) -> Result<()> {
        if self.skip_blank() || self.skip_comment()? {
            return Ok(());
        }
        let character = self.characters[self.index];
        if is_identifier_start(character) {
            self.read_word(is_header);
        } else if character.is_ascii_digit() || (character == '.' && self.is_digit_at(1)) {
            self.read_number(is_header);
        } else {
            self.read_symbol(is_header)?;
        }
        Ok(())
    }

    /// Reads a token that is neither a word nor a number.
    fn read_symbol(&mut self, is_header: bool) -> Result<()> {
        match self.characters[self.index] {
            '$' if self.is_digit_at(1) => {
                let length = 1 + self.count_while(1, |next| next.is_ascii_digit());
                self.push(TokenKind::HardwareQubit, length);
            }
            '"' => self.read_bitstring()?,
            '#' if !is_header && self.starts_with("#pragma") => {
                self.push(TokenKind::Pragma, 7);
                self.mode = Mode::RestOfLine;
            }
            '#' if !is_header && self.starts_with("#dim") => self.push(TokenKind::Dim, 4),
            '@' if !is_header && self.is_identifier_start_at(1) => self.read_annotation_keyword(),
            _ => self.read_operator(is_header)?,
        }
        Ok(())
    }

    /// Skips a space, a tab or a line break, if one is here.
    fn skip_blank(&mut self) -> bool {
        let is_blank = matches!(self.characters[self.index], ' ' | '\t' | '\r' | '\n');
        if is_blank {
            self.advance(1);
        }
        is_blank
    }

    /// Skips a comment, if one starts here.
    fn skip_comment(&mut self) -> Result<bool> {
        if self.starts_with("//") {
            let length = self.count_while(0, |character| !matches!(character, '\r' | '\n'));
            self.push_comment(length);
            return Ok(true);
        }
        if self.starts_with("/*") {
            let Some(length) = self.find("*/", 2) else {
                return Err(self.get_error("this comment has no '*/' to end it"));
            };
            self.push_comment(length + 2);
            return Ok(true);
        }
        Ok(false)
    }

    /// Reads a name: a keyword, or else an identifier.
    fn read_word(&mut self, is_header: bool) {
        let length = self.count_while(0, is_identifier_character);
        let word: String = self.characters[self.index..self.index + length]
            .iter()
            .collect();
        let kind = self.get_word_kind(&word, is_header);
        self.push(kind, length);
        self.mode = if is_header {
            Mode::DefcalHeader
        } else {
            get_mode_after(kind)
        };
    }

    /// Which keyword a word is where it stands, or that it is a name.
    fn get_word_kind(&self, word: &str, is_header: bool) -> TokenKind {
        // These are keywords everywhere.
        if let Some(kind) = find_keyword(HEADER_KEYWORDS, word) {
            return kind;
        }
        if is_header {
            return TokenKind::Identifier;
        }
        if self.is_pulse
            && let Some(kind) = find_keyword(PULSE_KEYWORDS, word)
        {
            return kind;
        }
        match find_keyword(KEYWORDS, word) {
            // OpenPulse is older than `nop`, which is a name in a calibration.
            Some(TokenKind::Nop) if self.is_pulse => TokenKind::Identifier,
            Some(kind) => kind,
            None => TokenKind::Identifier,
        }
    }

    /// Reads `@keyword`; a keyword can have dots in it. A command may follow on its line.
    ///
    /// In a calibration the keyword ends at its first dot, and what follows is the command:
    /// the reference parser of OpenPulse reads it so.
    fn read_annotation_keyword(&mut self) {
        let mut length = 1 + self.count_while(1, is_identifier_character);
        while !self.is_pulse
            && self.peek(length) == Some('.')
            && self.is_identifier_start_at(length + 1)
        {
            length += 1;
            length += self.count_while(length, is_identifier_character);
        }
        self.push(TokenKind::AnnotationKeyword, length);
        self.mode = Mode::RestOfLine;
    }

    /// Reads a number, and with it the unit of time or the `im` that follows it.
    fn read_number(&mut self, is_header: bool) {
        if let Some((kind, length)) = self.get_integer_with_base() {
            self.push(kind, length);
            return;
        }
        let (kind, length) = self.get_decimal_number();
        // The header of a `defcal` has no units of time and no `im`.
        let suffixed = if is_header {
            None
        } else {
            self.get_suffix(length)
        };
        match suffixed {
            Some((suffixed_kind, suffixed_length)) => self.push(suffixed_kind, suffixed_length),
            None => self.push(kind, length),
        }
    }

    /// The kind and length of the integer or the float that starts here.
    fn get_decimal_number(&self) -> (TokenKind, usize) {
        let mut length = self.count_digits(0);
        let mut kind = TokenKind::DecimalIntegerLiteral;
        if self.peek(length) == Some('.') && (length > 0 || self.is_digit_at(1)) {
            length += 1;
            length += self.count_digits(length);
            kind = TokenKind::FloatLiteral;
        }
        let exponent = self.count_exponent(length);
        if exponent > 0 {
            length += exponent;
            kind = TokenKind::FloatLiteral;
        }
        (kind, length)
    }

    /// An `im` or a unit of time after a number of `length` characters, blanks between
    /// them allowed: what the two together are, and their length.
    fn get_suffix(&self, length: usize) -> Option<(TokenKind, usize)> {
        let blanks = self.count_while(length, |character| matches!(character, ' ' | '\t'));
        let after_blanks = length + blanks;
        if self.starts_with_at("im", after_blanks) {
            return Some((TokenKind::ImaginaryLiteral, after_blanks + 2));
        }
        for unit in TIME_UNITS {
            if self.starts_with_at(unit, after_blanks) {
                let unit_length = unit.chars().count();
                return Some((TokenKind::TimingLiteral, after_blanks + unit_length));
            }
        }
        None
    }

    /// The kind and length of a binary, octal or hexadecimal number, if one starts here.
    fn get_integer_with_base(&self) -> Option<(TokenKind, usize)> {
        let (kind, radix) = match (self.peek(0)?, self.peek(1)?) {
            ('0', 'b' | 'B') => (TokenKind::BinaryIntegerLiteral, 2),
            ('0', 'o') => (TokenKind::OctalIntegerLiteral, 8),
            ('0', 'x' | 'X') => (TokenKind::HexIntegerLiteral, 16),
            _ => return None,
        };
        let digits = self.count_digits_of(2, radix);
        (digits > 0).then_some((kind, 2 + digits))
    }

    /// The length of the digits from `offset`. One underscore may come between two digits.
    fn count_digits(&self, offset: usize) -> usize {
        self.count_digits_of(offset, 10)
    }

    /// As [`Self::count_digits`], for digits in the base `radix`.
    fn count_digits_of(&self, offset: usize, radix: u32) -> usize {
        let is_digit = |at: usize| self.peek(at).is_some_and(|digit| digit.is_digit(radix));
        let mut length = 0;
        while is_digit(offset + length) {
            length += 1;
            if self.peek(offset + length) == Some('_') && is_digit(offset + length + 1) {
                length += 1;
            }
        }
        length
    }

    /// The length of the exponent at `offset`: `e`, a sign if any, and digits. Zero if none.
    fn count_exponent(&self, offset: usize) -> usize {
        if !matches!(self.peek(offset), Some('e' | 'E')) {
            return 0;
        }
        let sign = usize::from(matches!(self.peek(offset + 1), Some('+' | '-')));
        match self.count_digits(offset + 1 + sign) {
            0 => 0,
            digits => 1 + sign + digits,
        }
    }

    /// Reads bits in double quotes. No other text in quotes belongs in a program.
    fn read_bitstring(&mut self) -> Result<()> {
        let digits = self.count_digits_of(1, 2);
        if digits == 0 || self.peek(1 + digits) != Some('"') {
            return Err(self.get_error(
                "text in quotes that is not a string of bits; only 0, 1 and single underscores \
                 between them are allowed",
            ));
        }
        self.push(TokenKind::BitstringLiteral, digits + 2);
        Ok(())
    }

    /// Reads an operator or a bracket. A `{` in the header of a `defcal` starts its body.
    fn read_operator(&mut self, is_header: bool) -> Result<()> {
        let Some((operator, kind)) = self.find_operator(is_header) else {
            return Err(self.get_unexpected_character(is_header));
        };
        self.push(kind, operator.len());
        if is_header && kind == TokenKind::LBrace {
            self.mode = Mode::CalBody;
        }
        Ok(())
    }

    /// The first operator of the table, and so the longest, that starts here.
    fn find_operator(&self, is_header: bool) -> Option<(&'static str, TokenKind)> {
        for &(operator, kind) in OPERATORS {
            let is_allowed = !is_header || HEADER_OPERATORS.contains(&operator);
            if is_allowed && self.starts_with(operator) {
                return Some((operator, kind));
            }
        }
        None
    }

    /// The error for a character that starts no token here.
    fn get_unexpected_character(&self, is_header: bool) -> Error {
        let character = get_shown_character(self.characters[self.index]);
        let place = if is_header {
            " in the header of a 'defcal'"
        } else {
            ""
        };
        self.get_error(&format!("unexpected character {character}{place}"))
    }

    /// Reads the version after `OPENQASM`.
    fn read_version(&mut self) -> Result<()> {
        if self.skip_blank() {
            return Ok(());
        }
        let mut length = self.count_while(0, |character| character.is_ascii_digit());
        if length == 0 {
            return Err(self.get_error("expected a version after 'OPENQASM', such as 3 or 3.0"));
        }
        if self.peek(length) == Some('.') && self.is_digit_at(length + 1) {
            length += 1;
            length += self.count_while(length, |character| character.is_ascii_digit());
        }
        self.push(TokenKind::VersionSpecifier, length);
        self.mode = Mode::Default;
        Ok(())
    }

    /// Reads text in single or double quotes, on one line and not empty.
    fn read_text(&mut self) -> Result<()> {
        if self.skip_blank() {
            return Ok(());
        }
        let quote = self.characters[self.index];
        if !matches!(quote, '"' | '\'') {
            return Err(self.get_error("expected text in quotes"));
        }
        let inside = self.count_while(1, |character| {
            character != quote && !matches!(character, '\r' | '\t' | '\n')
        });
        if inside == 0 || self.peek(1 + inside) != Some(quote) {
            return Err(self.get_error(
                "text in quotes must not be empty, and must end on the line it starts on",
            ));
        }
        self.push(TokenKind::StringLiteral, inside + 2);
        self.mode = Mode::Default;
        Ok(())
    }

    /// Makes what is left of the line one token that says what is wrong with it.
    fn skip_line(&mut self, message: String) {
        let start = self.position;
        let length = self.count_while(0, |character| character != '\n');
        self.advance(length);
        self.tokens.push(Token {
            kind: TokenKind::Unreadable,
            text: message,
            start,
            end: self.position,
        });
        self.mode = Mode::Default;
    }

    /// Reads what is left of a line as one token, from its first character that is not blank.
    fn read_rest_of_line(&mut self) {
        match self.characters[self.index] {
            ' ' | '\t' => self.advance(1),
            '\r' | '\n' => {
                self.advance(1);
                self.mode = Mode::Default;
            }
            _ => {
                let length = self.count_while(0, |character| !matches!(character, '\r' | '\n'));
                self.push(TokenKind::RemainingLineContent, length);
            }
        }
    }

    /// Reads up to the brace that opens the body of a `cal`.
    fn read_calibration_header(&mut self) -> Result<()> {
        if self.skip_blank() || self.skip_comment()? {
            return Ok(());
        }
        let character = self.characters[self.index];
        if character != '{' {
            return Err(self.get_error(&format!("expected '{{' after 'cal', found '{character}'")));
        }
        self.push(TokenKind::LBrace, 1);
        self.mode = Mode::CalBody;
        Ok(())
    }

    /// Reads the body of a calibration, up to the brace that closes it, as one token.
    fn read_calibration_body(&mut self) -> Result<()> {
        if self.characters[self.index] == '}' {
            self.push(TokenKind::RBrace, 1);
            self.mode = Mode::Default;
            return Ok(());
        }
        let Some(length) = self.find_closing_brace() else {
            return Err(self.get_error("this calibration has no '}' to end it"));
        };
        self.push(TokenKind::CalibrationBlock, length);
        Ok(())
    }

    /// How far from here the brace is that closes the braces the lexer is inside.
    fn find_closing_brace(&self) -> Option<usize> {
        let mut depth = 0_usize;
        let mut length = 0;
        while let Some(character) = self.peek(length) {
            match character {
                '{' => depth += 1,
                '}' if depth == 0 => return Some(length),
                '}' => depth -= 1,
                _ => {}
            }
            length += 1;
        }
        None
    }

    /// Adds the token of `length` characters that starts here, and moves past it.
    fn push(&mut self, kind: TokenKind, length: usize) {
        let (text, start, end) = self.take(length);
        self.tokens.push(Token {
            kind,
            text,
            start,
            end,
        });
    }

    fn push_comment(&mut self, length: usize) {
        let (text, start, end) = self.take(length);
        self.comments.push(Comment { text, start, end });
    }

    /// The next characters, at least one, and where the first and the last of them are.
    fn take(&mut self, length: usize) -> (String, Position, Position) {
        let start = self.position;
        let text = self.characters[self.index..self.index + length]
            .iter()
            .collect();
        self.advance(length - 1);
        let end = self.position;
        self.advance(1);
        (text, start, end)
    }

    fn advance(&mut self, length: usize) {
        for character in &self.characters[self.index..self.index + length] {
            if *character == '\n' {
                self.position.line += 1;
                self.position.column = 0;
            } else {
                self.position.column += 1;
            }
        }
        self.index += length;
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.characters.get(self.index + offset).copied()
    }

    fn is_digit_at(&self, offset: usize) -> bool {
        self.peek(offset).is_some_and(|next| next.is_ascii_digit())
    }

    fn is_identifier_start_at(&self, offset: usize) -> bool {
        self.peek(offset).is_some_and(is_identifier_start)
    }

    fn starts_with(&self, text: &str) -> bool {
        self.starts_with_at(text, 0)
    }

    fn starts_with_at(&self, text: &str, offset: usize) -> bool {
        text.chars()
            .enumerate()
            .all(|(index, character)| self.peek(offset + index) == Some(character))
    }

    /// How many characters from `offset` on pass the test, up to the first that does not.
    // `impl Fn(char) -> bool` is any function or closure of that shape.
    fn count_while(&self, offset: usize, test: impl Fn(char) -> bool) -> usize {
        self.characters[self.index + offset..]
            .iter()
            .take_while(|character| test(**character))
            .count()
    }

    /// How far from here `text` first starts, looking from `offset` on.
    fn find(&self, text: &str, offset: usize) -> Option<usize> {
        (offset..self.characters.len() - self.index).find(|at| self.starts_with_at(text, *at))
    }

    fn get_error(&self, message: &str) -> Error {
        get_error_at(self.position, message)
    }
}

/// The rules that the text after a keyword is read by: some keywords change them.
fn get_mode_after(keyword: TokenKind) -> Mode {
    match keyword {
        TokenKind::Openqasm => Mode::Version,
        TokenKind::Include | TokenKind::Defcalgrammar => Mode::Text,
        TokenKind::Pragma => Mode::RestOfLine,
        TokenKind::Cal => Mode::CalHeader,
        TokenKind::Defcal => Mode::DefcalHeader,
        _ => Mode::Default,
    }
}

/// The keyword of a table that a word is, if it is one.
fn find_keyword(keywords: &[(&str, TokenKind)], word: &str) -> Option<TokenKind> {
    for (keyword, kind) in keywords {
        if *keyword == word {
            return Some(*kind);
        }
    }
    None
}

/// A character as an error names it: in quotes, or by its number if it would not show.
fn get_shown_character(character: char) -> String {
    let is_hidden = character.is_control()
        || matches!(character, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202f}' | '\u{2060}'..='\u{206f}' | BYTE_ORDER_MARK);
    if is_hidden {
        format!("U+{:04X}, which does not show", u32::from(character))
    } else {
        format!("'{character}'")
    }
}

/// An error that says where in the text it is. Columns count from 1 here, as editors show them.
pub(crate) fn get_error_at(position: Position, message: &str) -> Error {
    Error::at(
        ErrorKind::InvalidInput,
        get_shown_position(position),
        message,
    )
}

/// A position as an error has it: its column counts from 1.
pub(crate) fn get_shown_position(position: Position) -> crate::error::Position {
    crate::error::Position {
        line: position.line,
        column: position.column + 1,
    }
}

fn is_identifier_start(character: char) -> bool {
    character == '_' || character.is_alphabetic()
}

fn is_identifier_character(character: char) -> bool {
    is_identifier_start(character) || character.is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_kinds_and_texts(text: &str) -> Vec<(TokenKind, String)> {
        let mut tokens = get_tokens(text).unwrap();
        assert_eq!(tokens.pop().unwrap().kind, TokenKind::Eof);
        tokens
            .into_iter()
            .map(|token| (token.kind, token.text))
            .collect()
    }

    fn get_texts(text: &str) -> Vec<String> {
        get_kinds_and_texts(text)
            .into_iter()
            .map(|(_, text)| text)
            .collect()
    }

    fn get_kinds(text: &str) -> Vec<TokenKind> {
        get_kinds_and_texts(text)
            .into_iter()
            .map(|(kind, _)| kind)
            .collect()
    }

    #[test]
    fn blanks_and_comments_are_skipped() {
        let texts = get_texts("x q; // a gate\n/* and\n another */ y q;");

        assert_eq!(texts, ["x", "q", ";", "y", "q", ";"]);
    }

    #[test]
    fn a_token_knows_its_first_and_last_character() {
        let tokens = get_tokens("qubit q;\n  delay[10 ns] q;").unwrap();

        let delay = &tokens[3];
        let duration = &tokens[5];
        assert_eq!(delay.start, Position { line: 2, column: 2 });
        assert_eq!(delay.end, Position { line: 2, column: 6 });
        assert_eq!(duration.text, "10 ns");
        assert_eq!(duration.start, Position { line: 2, column: 8 });
        assert_eq!(
            duration.end,
            Position {
                line: 2,
                column: 12
            }
        );
        assert_eq!(tokens.last().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn numbers_are_told_apart() {
        use TokenKind::{
            BinaryIntegerLiteral, DecimalIntegerLiteral, FloatLiteral, HexIntegerLiteral,
            ImaginaryLiteral, OctalIntegerLiteral, TimingLiteral,
        };
        let cases = [
            ("12", DecimalIntegerLiteral),
            ("1_000", DecimalIntegerLiteral),
            ("0b1_01", BinaryIntegerLiteral),
            ("0B11", BinaryIntegerLiteral),
            ("0o17", OctalIntegerLiteral),
            ("0xfF", HexIntegerLiteral),
            ("1.", FloatLiteral),
            (".5", FloatLiteral),
            ("1.5e-3", FloatLiteral),
            ("1E5", FloatLiteral),
            ("1.e3", FloatLiteral),
            ("2im", ImaginaryLiteral),
            ("2.5 im", ImaginaryLiteral),
            ("10ns", TimingLiteral),
            ("10 \tdt", TimingLiteral),
            ("1.5µs", TimingLiteral),
            ("3us", TimingLiteral),
            ("2ms", TimingLiteral),
            ("1s", TimingLiteral),
        ];

        for (text, kind) in cases {
            assert_eq!(get_kinds_and_texts(text), [(kind, text.to_owned())]);
        }
    }

    #[test]
    fn a_number_ends_where_the_reference_ends_it() {
        assert_eq!(get_texts("1__0"), ["1", "__0"]);
        assert_eq!(get_texts("1e"), ["1", "e"]);
        assert_eq!(get_texts("0b2"), ["0", "b2"]);
        assert_eq!(get_texts("0O7"), ["0", "O7"]);
        assert_eq!(get_texts("2 sx"), ["2 s", "x"]);
        assert_eq!(get_texts("1 msec"), ["1 ms", "ec"]);
        assert_eq!(get_texts("a.5"), ["a", ".5"]);
        assert_eq!(get_texts("[0:1]"), ["[", "0", ":", "1", "]"]);
    }

    #[test]
    fn operators_are_the_longest_that_fit() {
        let texts = get_texts("a **= b ** c >>= d >> e >= f -> g ++ h += i != !j");

        assert_eq!(
            texts,
            [
                "a", "**=", "b", "**", "c", ">>=", "d", ">>", "e", ">=", "f", "->", "g", "++", "h",
                "+=", "i", "!=", "!", "j"
            ]
        );
    }

    #[test]
    fn keywords_and_names_are_told_apart() {
        use TokenKind::{BooleanLiteral, Identifier, Imag, Int, Measure};

        assert_eq!(
            get_kinds("int integer measure true im π _a1 Ünï"),
            [
                Int,
                Identifier,
                Measure,
                BooleanLiteral,
                Imag,
                Identifier,
                Identifier,
                Identifier
            ]
        );
    }

    #[test]
    fn a_hardware_qubit_and_a_string_of_bits_are_tokens() {
        use TokenKind::{BitstringLiteral, HardwareQubit};

        assert_eq!(
            get_kinds_and_texts("$12 \"01_10\""),
            [
                (HardwareQubit, "$12".to_owned()),
                (BitstringLiteral, "\"01_10\"".to_owned())
            ]
        );
    }

    #[test]
    fn the_version_and_included_files_are_read_by_their_own_rules() {
        use TokenKind::{Include, Openqasm, Semicolon, StringLiteral, VersionSpecifier};

        assert_eq!(
            get_kinds_and_texts("OPENQASM 3.0;\ninclude 'std gates.inc';"),
            [
                (Openqasm, "OPENQASM".to_owned()),
                (VersionSpecifier, "3.0".to_owned()),
                (Semicolon, ";".to_owned()),
                (Include, "include".to_owned()),
                (StringLiteral, "'std gates.inc'".to_owned()),
                (Semicolon, ";".to_owned()),
            ]
        );
    }

    #[test]
    fn a_pragma_takes_the_rest_of_its_line_comments_included() {
        use TokenKind::{Identifier, Pragma, RemainingLineContent};

        assert_eq!(
            get_kinds_and_texts("#pragma  a b // c  \nx"),
            [
                (Pragma, "#pragma".to_owned()),
                (RemainingLineContent, "a b // c  ".to_owned()),
                (Identifier, "x".to_owned()),
            ]
        );
        assert_eq!(get_kinds("pragma\nx"), [Pragma, Identifier]);
    }

    #[test]
    fn an_annotation_is_an_at_sign_with_a_name_right_after_it() {
        use TokenKind::{AnnotationKeyword, At, Identifier, Inv, RemainingLineContent};

        assert_eq!(
            get_kinds_and_texts("@a.b c d\nx"),
            [
                (AnnotationKeyword, "@a.b".to_owned()),
                (RemainingLineContent, "c d".to_owned()),
                (Identifier, "x".to_owned()),
            ]
        );
        assert_eq!(get_kinds("inv @ x"), [Inv, At, Identifier]);
        assert_eq!(get_kinds("@a\nx"), [AnnotationKeyword, Identifier]);
    }

    #[test]
    fn a_calibration_body_is_kept_as_written() {
        use TokenKind::{Cal, CalibrationBlock, Identifier, LBrace, RBrace};

        assert_eq!(
            get_kinds_and_texts("cal /* c */ { a { b } \n c }\nx"),
            [
                (Cal, "cal".to_owned()),
                (LBrace, "{".to_owned()),
                (CalibrationBlock, " a { b } \n c ".to_owned()),
                (RBrace, "}".to_owned()),
                (Identifier, "x".to_owned()),
            ]
        );
        assert_eq!(get_kinds("cal {}"), [Cal, LBrace, RBrace]);
    }

    #[test]
    fn only_what_a_defcal_header_takes_is_a_keyword_there() {
        use TokenKind::{
            Angle, Arrow, Bit, CalibrationBlock, DecimalIntegerLiteral, Defcal, HardwareQubit,
            Identifier, LBrace, LBracket, LParen, RBrace, RBracket, RParen,
        };

        assert_eq!(
            get_kinds("defcal inv(angle[20] true) $0 -> bit { play(d0, 10ns); }"),
            [
                Defcal,
                Identifier,
                LParen,
                Angle,
                LBracket,
                DecimalIntegerLiteral,
                RBracket,
                Identifier,
                RParen,
                HardwareQubit,
                Arrow,
                Bit,
                LBrace,
                CalibrationBlock,
                RBrace
            ]
        );
        assert_eq!(get_texts("defcal x(10ns) $0 {}")[3..5], ["10", "ns"]);
    }

    #[test]
    fn a_byte_order_mark_at_the_start_is_not_part_of_the_program() {
        let tokens = get_tokens("\u{feff}x q;").unwrap();

        assert_eq!(tokens[0].text, "x");
        assert_eq!(tokens[0].start, Position { line: 1, column: 0 });
    }

    #[test]
    fn what_no_rule_reads_is_an_error_that_says_where() {
        let cases = [
            ("x q;\n  ?", "line 2, column 3: unexpected character '?'"),
            ("a = \"ab\";", "line 1, column 5: text in quotes"),
            (
                "x q; /* no end",
                "line 1, column 6: this comment has no '*/'",
            ),
            ("OPENQASM three;", "line 1, column 10: expected a version"),
            (
                "include \"\";",
                "line 1, column 9: text in quotes must not be empty",
            ),
            ("include a;", "line 1, column 9: expected text in quotes"),
            (
                "cal x {}",
                "line 1, column 5: expected '{' after 'cal', found 'x'",
            ),
            (
                "cal { a { b }",
                "line 1, column 6: this calibration has no '}'",
            ),
            (
                "defcal x $0 : {}",
                "unexpected character ':' in the header of a 'defcal'",
            ),
            ("$a", "line 1, column 1: unexpected character '$'"),
            (
                "x q;\u{feff}",
                "line 1, column 5: unexpected character U+FEFF, which does not show",
            ),
            (
                "x\0 q;",
                "line 1, column 2: unexpected character U+0000, which does not show",
            ),
        ];

        for (text, message) in cases {
            let error = get_tokens(text).unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{text}");
            assert!(error.to_string().contains(message), "{text}: {error}");
        }
    }
}
