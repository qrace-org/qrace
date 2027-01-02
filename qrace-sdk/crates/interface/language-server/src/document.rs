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

//! A program that is open in an editor, and what the editor asks about it.

use std::collections::HashSet;

use qrace::QuantumCircuit;
use qrace::evaluator::find_mistakes;
use qrace_control::qasm::ast::{Identifier, Statement};
use qrace_control::qasm::{self, Program, Unparsed};
use qrace_control::{Error, ErrorKind};
use serde_json::{Value, json};

use crate::drawing::{Page, draw};
use crate::names::{Names, Symbol, SymbolKind, find_names};
use crate::text::{Lines, Place, Range};
use crate::words::{find_built_in, is_built_in};

// What the protocol numbers.
const ERROR: u8 = 1;
const CONSTANT_SYMBOL: u8 = 14;
const FUNCTION_SYMBOL: u8 = 12;
const VARIABLE_SYMBOL: u8 = 13;

const INCLUDE: &str = "include";
/// The most statements that do not parse which are shown at once, and the most wrong names.
const MAX_SHOWN: usize = 100;

#[derive(Default)]
pub(crate) struct Document {
    pub(crate) text: String,
    names: Names,
    /// Those of the last text that parsed whole. What is half typed does not take them away.
    earlier_names: Names,
    unparsed: Vec<Unparsed>,
    /// What running the program meets that is wrong.
    mistakes: Vec<Error>,
}

impl Document {
    /// Takes the text the editor has now.
    pub(crate) fn set_text(&mut self, text: String) {
        if self.unparsed.is_empty() {
            self.earlier_names = std::mem::take(&mut self.names);
        }
        let (program, unparsed) = qasm::parse_partly(&text);
        self.text = text;
        if let [only] = unparsed.as_slice()
            && only.error.kind == ErrorKind::Unsupported
        {
            self.set_older_program(&program);
            return;
        }
        self.names = find_names(&program);
        self.unparsed = unparsed;
        self.mistakes = find_mistakes(&self.get_whole_start(program));
    }

    /// The statements before the first that does not parse. What is after it may depend on it.
    fn get_whole_start(&self, mut program: Program) -> Program {
        if let Some(Unparsed { span, .. }) = self.unparsed.first() {
            let start = (span.start_line, span.start_column);
            let statements = &mut program.statements;
            statements.retain(|Statement { span, .. }| (span.end_line, span.end_column) < start);
        }
        program
    }

    /// Takes a program of another version. One in OpenQASM 2 is read, and its names are not
    /// looked for.
    fn set_older_program(&mut self, program: &Program) {
        let error = QuantumCircuit::from_qasm(&self.text).err();
        let span = program.span;
        *self = Self {
            text: std::mem::take(&mut self.text),
            unparsed: error
                .map(|error| Unparsed { span, error })
                .into_iter()
                .collect(),
            ..Self::default()
        };
    }

    /// Every name that the program declares, as far as it is known. Of two that are the same, the
    /// later is the one the text has now.
    pub(crate) fn get_known_symbols(&self) -> impl Iterator<Item = &Symbol> {
        let earlier = if self.unparsed.is_empty() {
            &[]
        } else {
            self.earlier_names.symbols.as_slice()
        };
        earlier.iter().chain(&self.names.symbols)
    }

    /// What is wrong with the program: the statements that do not parse, the mistakes in names,
    /// and what running it meets.
    pub(crate) fn get_diagnostics(&self) -> Vec<Value> {
        let lines = Lines::of_text(&self.text);
        let mut diagnostics = Vec::new();
        for Unparsed { error, .. } in self.unparsed.iter().take(MAX_SHOWN) {
            diagnostics.push(get_diagnostic_of_error(&lines, error));
        }
        let unread_words = self.get_unread_words(&lines);
        // Running the program meets the same mistakes, and says them in other words.
        let mut lines_with_mistake = HashSet::new();
        for mistake in self.names.mistakes.iter().take(MAX_SHOWN) {
            let range = lines.get_range_of_name(&mistake.name);
            lines_with_mistake.insert(range.start.line + 1);
            // What is not read may declare the name.
            if !unread_words.contains(mistake.name.name.as_str()) && !unread_words.contains(INCLUDE)
            {
                diagnostics.push(get_diagnostic(range, &mistake.message));
            }
        }
        for error in &self.mistakes {
            let line = error.position.map(|position| position.line);
            if line.is_none_or(|line| !lines_with_mistake.contains(&line)) {
                diagnostics.push(get_diagnostic_of_error(&lines, error));
            }
        }
        diagnostics
    }

    /// The words of the statements that do not parse.
    fn get_unread_words<'a>(&self, lines: &Lines<'a>) -> HashSet<&'a str> {
        let mut words = HashSet::new();
        for Unparsed { span, .. } in &self.unparsed {
            words.extend(lines.get_words(*span));
        }
        words
    }

    /// How the name at a place is declared, and what it does if every program has it.
    pub(crate) fn get_hover(&self, place: Place) -> Value {
        let lines = Lines::of_text(&self.text);
        let Some(word) = lines.get_word(place) else {
            return Value::Null;
        };
        let text = match self.find_symbol(&lines, place) {
            Some(symbol) => write_code(&symbol.declaration),
            None => {
                let Some(built_in) = find_built_in(&word) else {
                    return Value::Null;
                };
                format!(
                    "{}\n\n{}",
                    write_code(built_in.declaration),
                    built_in.description
                )
            }
        };
        json!({"contents": {"kind": "markdown", "value": text}})
    }

    /// Where the name at a place is declared.
    pub(crate) fn get_definition(&self, uri: &str, place: Place) -> Value {
        let lines = Lines::of_text(&self.text);
        match self.find_symbol(&lines, place) {
            Some(symbol) => get_location(uri, lines.get_range_of_name(&symbol.name)),
            None => Value::Null,
        }
    }

    /// Where the name at a place is used.
    pub(crate) fn get_references(&self, uri: &str, place: Place, with_declaration: bool) -> Value {
        let lines = Lines::of_text(&self.text);
        let Some(symbol) = self.find_symbol(&lines, place) else {
            return Value::Null;
        };
        let mut locations = Vec::new();
        if with_declaration {
            locations.push(get_location(uri, lines.get_range_of_name(&symbol.name)));
        }
        for name in &symbol.uses {
            locations.push(get_location(uri, lines.get_range_of_name(name)));
        }
        Value::Array(locations)
    }

    /// The edits that give the name at a place another one, or why it cannot have it.
    pub(crate) fn rename(
        &self,
        uri: &str,
        place: Place,
        new_name: &str,
    ) -> Result<Value, &'static str> {
        if !self.unparsed.is_empty() {
            return Err("the program has a mistake, which is mended first");
        }
        if !is_name(new_name) {
            return Err("this is not a name that a program may have");
        }
        if is_built_in(new_name) || self.is_declared(new_name) {
            return Err("the program has something of this name");
        }
        let lines = Lines::of_text(&self.text);
        let Some(symbol) = self.find_symbol(&lines, place) else {
            return Err("the program declares no such name");
        };
        let mut edits = vec![get_edit(lines.get_range_of_name(&symbol.name), new_name)];
        for name in &symbol.uses {
            edits.push(get_edit(lines.get_range_of_name(name), new_name));
        }
        Ok(json!({"changes": {uri: edits}}))
    }

    fn is_declared(&self, name: &str) -> bool {
        let mut symbols = self.names.symbols.iter();
        symbols.any(|symbol| symbol.name.name == name)
    }

    /// The declarations of the program, those inside others left out.
    pub(crate) fn get_symbols(&self) -> Value {
        let lines = Lines::of_text(&self.text);
        let mut symbols = Vec::new();
        for symbol in &self.names.symbols {
            if symbol.is_local {
                continue;
            }
            symbols.push(json!({
                "name": symbol.name.name,
                "detail": symbol.declaration,
                "kind": match symbol.kind {
                    SymbolKind::Constant => CONSTANT_SYMBOL,
                    SymbolKind::Function | SymbolKind::Gate(_) => FUNCTION_SYMBOL,
                    SymbolKind::Variable => VARIABLE_SYMBOL,
                },
                "range": lines.get_range_of_span(symbol.span),
                "selectionRange": lines.get_range_of_name(&symbol.name),
            }));
        }
        Value::Array(symbols)
    }

    /// The edit that writes the program as `qrace fmt` does. None for one with a mistake in it.
    pub(crate) fn format(&self) -> Vec<Value> {
        match qrace::format_qasm(&self.text) {
            Ok(formatted) if formatted != self.text => {
                let range = Lines::of_text(&self.text).get_range();
                vec![get_edit(range, &formatted)]
            }
            _ => Vec::new(),
        }
    }

    /// The circuit of the program as `svg`, or the `reason` why there is none.
    pub(crate) fn draw(&self, page: Page, width: Option<f64>) -> Value {
        match draw(&self.text, page, width) {
            Ok(svg) => json!({"svg": svg}),
            Err(reason) => json!({"reason": reason}),
        }
    }

    /// The symbol whose name a place is in, where it is declared or used. In a statement that does
    /// not parse, it is the one declared last of those with that name.
    fn find_symbol(&self, lines: &Lines, place: Place) -> Option<&Symbol> {
        let is_there = |name: &Identifier| lines.get_range_of_name(name).touches(place);
        let mut symbols = self.names.symbols.iter();
        let symbol =
            symbols.find(|symbol| is_there(&symbol.name) || symbol.uses.iter().any(is_there));
        let mut unparsed = self.unparsed.iter();
        if symbol.is_some()
            || !unparsed.any(|part| lines.get_range_of_span(part.span).touches(place))
        {
            return symbol;
        }
        let word = lines.get_word(place)?;
        let mut symbols = self.names.symbols.iter();
        symbols.rfind(|symbol| symbol.name.name == word)
    }
}

/// Whether a text is a name and nothing else: a program that declares it parses.
fn is_name(text: &str) -> bool {
    let is_word = text
        .chars()
        .all(|character| character.is_alphanumeric() || character == '_');
    is_word && qasm::parse(&format!("bit {text};")).is_ok()
}

fn get_diagnostic_of_error(lines: &Lines, error: &Error) -> Value {
    let range = match error.position {
        Some(position) => lines.get_range_of_mistake(position),
        None => lines.get_range(),
    };
    get_diagnostic(range, &error.message)
}

fn get_diagnostic(range: Range, message: &str) -> Value {
    json!({"range": range, "severity": ERROR, "source": "qrace", "message": message})
}

fn get_location(uri: &str, range: Range) -> Value {
    json!({"uri": uri, "range": range})
}

fn get_edit(range: Range, text: &str) -> Value {
    json!({"range": range, "newText": text})
}

fn write_code(declaration: &str) -> String {
    format!("```openqasm\n{declaration}\n```")
}
