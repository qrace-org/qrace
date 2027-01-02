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

//! What an editor offers to finish a word with.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::document::Document;
use crate::names::SymbolKind;
use crate::text::{Lines, Place};
use crate::words::{CONSTANTS, FUNCTIONS, GATES, KEYWORDS, PULSE_WORDS, TYPES};

// What the protocol numbers.
const FUNCTION: u8 = 3;
const VARIABLE: u8 = 6;
const KEYWORD: u8 = 14;
const CONSTANT: u8 = 21;
const TYPE: u8 = 25;

const COMMENT: &str = "//";
/// What a program with calibrations in OpenPulse has.
const CALIBRATION_GRAMMAR: &str = "defcalgrammar";

/// Every word that a program may have at a place. The editor picks those that start as what is
/// typed does.
pub(crate) fn get_completions(document: &Document, place: Place) -> Value {
    let lines = Lines::of_text(&document.text);
    if lines.get_text_before(place).contains(COMMENT) {
        return json!([]);
    }
    // By its name, so that one the program declares takes the place of one every program has.
    let mut items = BTreeMap::new();
    add_words(&mut items, KEYWORDS, KEYWORD);
    add_words(&mut items, TYPES, TYPE);
    add_words(&mut items, CONSTANTS, CONSTANT);
    if document.text.contains(CALIBRATION_GRAMMAR) {
        add_words(&mut items, PULSE_WORDS, FUNCTION);
    }
    for built_in in GATES.iter().chain(FUNCTIONS) {
        let mut item = get_item(built_in.name, FUNCTION, built_in.declaration);
        item["documentation"] = json!({"kind": "markdown", "value": built_in.description});
        items.insert(built_in.name, item);
    }
    for symbol in document.get_known_symbols() {
        let name = symbol.name.name.as_str();
        let kind = match symbol.kind {
            SymbolKind::Constant => CONSTANT,
            SymbolKind::Function | SymbolKind::Gate(_) => FUNCTION,
            SymbolKind::Variable => VARIABLE,
        };
        items.insert(name, get_item(name, kind, &symbol.declaration));
    }
    items.into_values().collect()
}

fn add_words(items: &mut BTreeMap<&str, Value>, words: &'static str, kind: u8) {
    for word in words.split(' ') {
        items.insert(word, json!({"label": word, "kind": kind}));
    }
}

fn get_item(name: &str, kind: u8, declaration: &str) -> Value {
    json!({"label": name, "kind": kind, "detail": declaration})
}
