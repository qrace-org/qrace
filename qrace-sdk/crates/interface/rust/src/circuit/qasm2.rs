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

//! OpenQASM 2 programs, written as OpenQASM 3.
//!
//! OpenQASM 3 keeps most of what OpenQASM 2 writes: `qreg`, `creg`, `measure q -> c`, and an
//! `if` on a register. What it does not keep is changed here, each where it is in the text, so
//! that the rest of the program stays on its lines.

mod including;
mod tokens;

use std::collections::BTreeSet;

use qrace_control::{Error, ErrorKind, Position, Result};

use crate::evaluator::get_standard_gate;

pub(crate) use crate::circuit::qasm2::including::parse_with_included;
use crate::circuit::qasm2::tokens::{Token, TokenKind, get_tokens};
use crate::circuit::sources::Rewrite;
use crate::circuit::syntax;

const VERSION_KEYWORD: &str = "OPENQASM";
/// The version is the second token of a program: `OPENQASM 2.0`.
const VERSION_INDEX: usize = 1;
/// The gates of `stdgates.inc` that `qelib1.inc` lacks: a program is free to define them.
const NEW_LIBRARY_ONLY: &[&str] = &["phase", "cphase"];
const NEW_VERSION: &str = "3.0";
const OLD_LIBRARY: &str = "qelib1.inc";
const NEW_LIBRARY: &str = "\"stdgates.inc\"";

/// The words OpenQASM 2 keeps for itself. A name of a program is none of them.
const KEYWORDS: &[&str] = &[
    "OPENQASM", "include", "qreg", "creg", "gate", "opaque", "U", "CX", "measure", "reset",
    "barrier", "if", "pi", "sin", "cos", "tan", "exp", "ln", "sqrt",
];

/// The gates of `qelib1.inc` that `stdgates.inc` lacks, each as OpenQASM 3 defines it.
///
/// The `U` of OpenQASM 3 is that of Qiskit times a phase of half its first angle, which a
/// control would turn into a turn of the control: `u` takes the phase off, and `cu3` is on
/// `cu`, which has none.
const LIBRARY_GATES: &[(&str, &str)] = &[
    ("u0", "gate u0(gamma) q { U(0, 0, 0) q; }"),
    (
        "u",
        "gate u(theta, phi, lambda) q { gphase(-theta / 2); U(theta, phi, lambda) q; }",
    ),
    ("sxdg", "gate sxdg a { inv @ sx a; }"),
    ("cu1", "gate cu1(lambda) a, b { cp(lambda) a, b; }"),
    (
        "cu3",
        "gate cu3(theta, phi, lambda) c, t { cu(theta, phi, lambda, 0) c, t; }",
    ),
    ("csx", "gate csx a, b { ctrl @ sx a, b; }"),
    (
        "rxx",
        "gate rxx(theta) a, b { h a; h b; cx a, b; rz(theta) b; cx a, b; h b; h a; }",
    ),
    (
        "rzz",
        "gate rzz(theta) a, b { cx a, b; rz(theta) b; cx a, b; }",
    ),
    (
        "rccx",
        "gate rccx a, b, c { h c; t c; cx b, c; tdg c; cx a, c; t c; cx b, c; tdg c; h c; }",
    ),
    (
        "rc3x",
        "gate rc3x a, b, c, d { h d; t d; cx c, d; tdg d; h d; cx a, d; t d; cx b, d; tdg d; \
         cx a, d; t d; cx b, d; tdg d; h d; t d; cx c, d; tdg d; h d; }",
    ),
    ("c3x", "gate c3x a, b, c, d { ctrl(3) @ x a, b, c, d; }"),
    (
        "c3sqrtx",
        "gate c3sqrtx a, b, c, d { ctrl(3) @ sx a, b, c, d; }",
    ),
    (
        "c4x",
        "gate c4x a, b, c, d, e { ctrl(4) @ x a, b, c, d, e; }",
    ),
];

/// Whether a program says that it is OpenQASM 2: `OPENQASM 2.0;`
pub(crate) fn is_of_version_2(text: &str) -> bool {
    is_version_2(&get_tokens(text))
}

/// An OpenQASM 2 program as OpenQASM 3.
///
/// The version becomes 3.0, `qelib1.inc` becomes `stdgates.inc` with definitions of the gates
/// that file lacks and the program uses, `^` becomes `**`, `ln` becomes `log`, a whole number
/// among the angles of a gate becomes a float, so that `1/2` stays a half, and a name that
/// OpenQASM 3 keeps for itself has `_` added, as have `phase` and `cphase`, which `stdgates.inc`
/// defines, and a register or a gate of the program with the name of another gate there. Every
/// statement stays on its line.
///
/// An `opaque` gate is refused: nothing says what it does.
pub fn convert_qasm2(text: &str) -> Result<String> {
    let (converted, _rewrites) = convert(text)?;
    Ok(converted)
}

/// An OpenQASM 2 program as OpenQASM 3, with each word that was written otherwise: they say
/// where a column of the new text was in the old.
pub(crate) fn convert(text: &str) -> Result<(String, Vec<Rewrite>)> {
    let tokens = get_tokens(text);
    if !is_version_2(&tokens) {
        let message = "the program does not say that it is OpenQASM 2: OPENQASM 2.0;";
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    let converter = Converter::new(&tokens);
    let mut converted = String::with_capacity(text.len());
    let mut rewrites = Vec::new();
    let mut copied_to = 0;
    for (index, token) in tokens.iter().enumerate() {
        let Some(replacement) = converter.get_replacement(index)? else {
            continue;
        };
        converted.push_str(&text[copied_to..token.start]);
        converted.push_str(&replacement);
        copied_to = token.end;
        rewrites.push(get_rewrite(token, &replacement));
    }
    converted.push_str(&text[copied_to..]);
    Ok((converted, rewrites))
}

/// What is known of a program before any of it is changed.
struct Converter<'text> {
    // `&'text [Token<'text>]` borrows the tokens, which borrow the program's text.
    tokens: &'text [Token<'text>],
    /// The names OpenQASM 3 keeps for itself, among those the program uses.
    kept_names: BTreeSet<&'text str>,
    /// Whether each token is among the angles of a gate: in brackets that are no condition.
    is_in_angles: Vec<bool>,
    /// The definitions the program needs of gates that `stdgates.inc` lacks.
    library_definitions: String,
    /// The token that ends the first `include "qelib1.inc"`, where the definitions go. A file that
    /// the program includes may have another.
    library_end: Option<usize>,
}

impl<'text> Converter<'text> {
    fn new(tokens: &'text [Token<'text>]) -> Self {
        Self {
            tokens,
            kept_names: get_kept_names(tokens),
            is_in_angles: find_angles(tokens),
            library_definitions: get_library_definitions(tokens),
            library_end: tokens
                .windows(2)
                .position(is_library_included)
                .map(|place| place + 2),
        }
    }

    /// What a token is written as in OpenQASM 3. None for a token that stays as it is.
    fn get_replacement(&self, index: usize) -> Result<Option<String>> {
        let token = &self.tokens[index];
        let replacement = match (token.kind, token.text) {
            (TokenKind::Number, _) if index == VERSION_INDEX => Some(NEW_VERSION.to_owned()),
            (TokenKind::Number, digits) if self.is_in_angles[index] && is_whole(digits) => {
                Some(format!("{digits}.0"))
            }
            (TokenKind::Text, _) if self.is_old_library(index) => Some(NEW_LIBRARY.to_owned()),
            (TokenKind::Symbol, ";") if self.library_end == Some(index) => {
                Some(format!(";{}", self.library_definitions))
            }
            (TokenKind::Symbol, "^") => Some("**".to_owned()),
            (TokenKind::Name, "ln") => Some("log".to_owned()),
            (TokenKind::Name, "opaque") => return Err(refuse_opaque(token)),
            (TokenKind::Name, name) if self.kept_names.contains(name) => Some(format!("{name}_")),
            _ => None,
        };
        Ok(replacement)
    }

    /// Whether a token is the file of `include "qelib1.inc"`.
    fn is_old_library(&self, index: usize) -> bool {
        index > 0 && is_library_included(&self.tokens[index - 1..=index])
    }
}

fn is_version_2(tokens: &[Token]) -> bool {
    match tokens {
        [keyword, version, ..] => {
            keyword.text == VERSION_KEYWORD
                && version.kind == TokenKind::Number
                && (version.text == "2" || version.text.starts_with("2."))
        }
        _ => false,
    }
}

/// The names of a program that are written with a `_` more: those that OpenQASM 3 does not let a
/// program use, as `input`, and those that it gives to something of its own while `stdgates.inc`
/// has a gate of that name, as `p`. A `p_` of the program makes way for that `p`, as `p__`.
fn get_kept_names<'text>(tokens: &[Token<'text>]) -> BTreeSet<&'text str> {
    let mut names = BTreeSet::new();
    for token in tokens {
        if token.kind == TokenKind::Name {
            names.insert(token.text);
        }
    }
    names.retain(|name| !KEYWORDS.contains(name) && !is_free_in_new_version(name));
    if includes_old_library(tokens) {
        for name in list_declared_names(tokens) {
            if get_standard_gate(name).is_some() {
                names.insert(name);
            }
        }
    }
    let mut followers = Vec::new();
    for token in tokens {
        let is_follower =
            token.text.ends_with('_') && names.contains(token.text.trim_end_matches('_'));
        if token.kind == TokenKind::Name && is_follower {
            followers.push(token.text);
        }
    }
    names.extend(followers);
    names
}

/// Whether two tokens are `include "qelib1.inc"`.
fn is_library_included(pair: &[Token]) -> bool {
    let [keyword, file] = pair else {
        return false;
    };
    let is_library = file.kind == TokenKind::Text && unquote(file.text) == OLD_LIBRARY;
    keyword.text == "include" && is_library
}

fn includes_old_library(tokens: &[Token]) -> bool {
    tokens
        .iter()
        .any(|token| token.kind == TokenKind::Text && unquote(token.text) == OLD_LIBRARY)
}

/// The names a program gives to its registers and its gates: what comes after `qreg`, `creg` or
/// `gate`.
fn list_declared_names<'text>(tokens: &[Token<'text>]) -> Vec<&'text str> {
    let mut names = Vec::new();
    // `windows(2)` gives every token with the one after it.
    for pair in tokens.windows(2) {
        if ["qreg", "creg", "gate"].contains(&pair[0].text) && pair[1].kind == TokenKind::Name {
            names.push(pair[1].text);
        }
    }
    names
}

/// Whether a program of OpenQASM 3 that includes `stdgates.inc` may give a name to a thing of
/// its own.
fn is_free_in_new_version(name: &str) -> bool {
    syntax::is_name(name) && !NEW_LIBRARY_ONLY.contains(&name)
}

/// For each token, whether it is in the brackets of a gate's angles, `rx(pi/2)`. The brackets
/// of a condition, `if (c == 1)`, hold whole numbers that stay whole.
fn find_angles(tokens: &[Token]) -> Vec<bool> {
    let mut is_in_angles = Vec::with_capacity(tokens.len());
    // For each bracket that is open, whether it is one of angles.
    let mut open_brackets = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.text {
            "(" => {
                let is_condition = index > 0 && tokens[index - 1].text == "if";
                open_brackets.push(!is_condition);
            }
            ")" => {
                open_brackets.pop();
            }
            _ => {}
        }
        is_in_angles.push(open_brackets.first().copied().unwrap_or(false));
    }
    is_in_angles
}

/// The definitions of the gates of `qelib1.inc` that a program uses and does not define, each
/// after a space.
fn get_library_definitions(tokens: &[Token]) -> String {
    let mut definitions = String::new();
    for (name, definition) in LIBRARY_GATES {
        let is_used = tokens.iter().any(|token| token.text == *name);
        if is_used && !is_defined(tokens, name) {
            definitions.push(' ');
            definitions.push_str(definition);
        }
    }
    definitions
}

/// Whether a program defines a gate of a name itself: `gate name`.
fn is_defined(tokens: &[Token], name: &str) -> bool {
    tokens
        .windows(2)
        .any(|pair| pair[0].text == "gate" && pair[1].text == name)
}

fn get_rewrite(token: &Token, replacement: &str) -> Rewrite {
    Rewrite {
        line: token.line,
        column: token.column,
        old_width: count_characters(token.text),
        new_width: count_characters(replacement),
    }
}

fn count_characters(text: &str) -> u32 {
    u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
}

fn is_whole(digits: &str) -> bool {
    digits.chars().all(|character| character.is_ascii_digit())
}

/// A text without the quotes around it.
fn unquote(text: &str) -> &str {
    text.trim_matches(|character| character == '"' || character == '\'')
}

fn refuse_opaque(token: &Token) -> Error {
    let position = Position {
        line: token.line,
        column: token.column,
    };
    let message = "an opaque gate is not converted: nothing says what it does";
    Error::at(ErrorKind::Unsupported, position, message)
}
