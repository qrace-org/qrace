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

//! The emulator's assembler against the one qblox-instruments ships, on the same programs.

use std::collections::BTreeSet;

use qrace_twin::emulator::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble, get_listing, get_log};
use serde_json::Value;

const FIXTURES: &str = include_str!("../fixtures/q1asm.json");
/// A case of a line that neither assembler reads: both refuse it, each in its own words.
/// What a directive is called in a message is not always what the reference calls it.
const DIRECTIVE_MARK: &str = "directive";

type Place = (Option<u64>, Option<u64>, String);

#[test]
fn programs_are_assembled_as_the_assembler_of_qblox_instruments_assembles_them() {
    let fixtures: Vec<Value> = serde_json::from_str(FIXTURES).unwrap();
    let differences: Vec<String> = fixtures.iter().filter_map(get_difference).collect();

    assert!(differences.is_empty(), "{}", differences.join("\n"));
    assert!(fixtures.len() > 200);
}

fn get_difference(fixture: &Value) -> Option<String> {
    let name = fixture["name"].as_str().unwrap();
    let program = get_program(fixture);
    match assemble(&program, MAX_INSTRUCTION_COUNT) {
        Ok(assembled) => {
            let expected: Vec<&str> = get_strings(&fixture["listing_end"]);
            let count = fixture["instruction_count"].as_u64().unwrap() as usize;
            let whole = get_listing(&assembled);
            // A fixture keeps the end of what a long program is assembled to.
            let listing = &whole[whole.len().saturating_sub(expected.len())..];
            if !fixture["is_accepted"].as_bool().unwrap() {
                Some(format!("{name}: taken, and refused by the reference"))
            } else if listing != expected || whole.len() != count {
                let differing = listing
                    .iter()
                    .zip(&expected)
                    .find(|(ours, theirs)| ours != theirs);
                Some(format!(
                    "{name}: assembled to another program, {} instructions for {}: {differing:?}",
                    whole.len(),
                    count
                ))
            } else {
                None
            }
        }
        Err(_) if fixture["is_accepted"].as_bool().unwrap() => {
            Some(format!("{name}: refused, and taken by the reference"))
        }
        Err(errors) => {
            if let Some(log) = fixture["log"].as_str()
                && !name.contains(DIRECTIVE_MARK)
            {
                let ours = get_log(&program, &errors);
                if ours != log {
                    return Some(format!("{name}: another log:\n{ours}\n  for\n{log}"));
                }
            }
            let ours: BTreeSet<Place> = errors
                .iter()
                .map(|error| {
                    let message = error.message.lines().next().unwrap_or_default();
                    (
                        error.line.map(|line| line as u64),
                        error.column.map(|column| column as u64),
                        message.to_owned(),
                    )
                })
                .collect();
            let theirs: BTreeSet<Place> = fixture["errors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|error| {
                    (
                        error["line"].as_u64(),
                        error["column"].as_u64(),
                        error["message"].as_str().unwrap().to_owned(),
                    )
                })
                .collect();
            (ours != theirs).then(|| format!("{name}:\n  ours   {ours:?}\n  theirs {theirs:?}"))
        }
    }
}

/// The program of a fixture, whose first line is run as many times as the fixture says.
fn get_program(fixture: &Value) -> String {
    let program = fixture["program"].as_str().unwrap();
    let repeat_count = fixture["repeat_count"].as_u64().unwrap() as usize;
    let (first, rest) = program.split_once('\n').unwrap_or((program, ""));
    match repeat_count {
        1 => program.to_owned(),
        _ => format!("{first}\n").repeat(repeat_count) + rest,
    }
}

fn get_strings(value: &Value) -> Vec<&str> {
    let items = value.as_array().unwrap();
    items.iter().map(|item| item.as_str().unwrap()).collect()
}
