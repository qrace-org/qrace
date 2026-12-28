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

//! Finds the functions a wrapper calls for its users: the ones that free a handle or a
//! text, and the ones that read the last error.

use std::collections::BTreeSet;

use super::settings::Settings;
use crate::abi::{ErrorFunctions, Function, Handle, Pass, Returns, ValueType};
use crate::error::{Error, Result};
use crate::source::Source;

const ERROR_MESSAGE_ENDING: &str = "last_error_message";
const ERROR_DETAIL_ENDING: &str = "last_error_detail";
const ERROR_LINE_ENDING: &str = "last_error_line";
const ERROR_COLUMN_ENDING: &str = "last_error_column";
const FREE_TEXT_ENDING: &str = "free_string";
/// What the name of the function that frees a handle ends with.
const FREE_ENDINGS: [&str; 3] = ["_free", "_close", "_stop"];

/// The handles the functions take or give, each with the function that frees it: the one
/// that takes only that handle, returns nothing and is named as one that frees, or the one
/// `bindings.toml` states.
pub fn find_handles(
    source: &Source,
    functions: &[Function],
    settings: &Settings,
) -> Result<Vec<Handle>> {
    let mut names = BTreeSet::new();
    for function in functions {
        for parameter in &function.parameters {
            if let ValueType::Handle(name) = &parameter.value {
                names.insert(name.clone());
            }
        }
    }
    let mut handles = Vec::new();
    for name in names {
        let docs = (source.structs.iter())
            .find(|item| item.name == name)
            .map(|item| item.docs.clone());
        handles.push(Handle {
            free: find_free_function(&name, functions, settings.free.get(&name))?,
            memory: find_memory_function(&name, functions, settings.memory.get(&name))?,
            docs: docs.unwrap_or_default(),
            is_shared: settings.shared.contains(&name),
            name,
        });
    }
    Ok(handles)
}

/// The functions that describe the last failure, by their names: `<prefix>last_error_message`,
/// which every ABI has, and `_detail`, `_line` and `_column`, which it may have.
pub fn find_error_functions(functions: &[Function], prefix: &str) -> Result<ErrorFunctions> {
    let text = Returns::Value(ValueType::Text);
    let number = Returns::Value(ValueType::U32);
    let message = find_reader(functions, prefix, ERROR_MESSAGE_ENDING, &text)?;
    let Some(message) = message else {
        return Err(Error::new(format!(
            "there is no `{prefix}{ERROR_MESSAGE_ENDING}` to read the message of a failure with"
        )));
    };
    Ok(ErrorFunctions {
        message,
        detail: find_reader(functions, prefix, ERROR_DETAIL_ENDING, &text)?,
        line: find_reader(functions, prefix, ERROR_LINE_ENDING, &number)?,
        column: find_reader(functions, prefix, ERROR_COLUMN_ENDING, &number)?,
    })
}

/// `<prefix>free_string`, the one function that takes a text the library gave away. An ABI
/// that gives no text away needs none.
pub fn find_free_text(functions: &[Function], prefix: &str) -> Result<Option<String>> {
    let free_text_name = format!("{prefix}{FREE_TEXT_ENDING}");
    let mut is_text_given = false;
    for function in functions {
        for parameter in &function.parameters {
            if parameter.value != ValueType::OwnedText {
                continue;
            }
            if parameter.pass == Pass::Out {
                is_text_given = true;
            } else if function.name != free_text_name {
                return Err(Error::new(format!(
                    "{}: `{}`: it is a `char *` that may be written to, which only \
                     `{free_text_name}` takes",
                    function.name, parameter.name
                )));
            }
        }
    }
    let free_text = functions.iter().find(|item| item.name == free_text_name);
    match free_text {
        Some(function) if is_free_of(function, &ValueType::OwnedText) => Ok(Some(free_text_name)),
        Some(_) => Err(Error::new(format!(
            "{free_text_name}: it should take one text and return nothing"
        ))),
        None if is_text_given => Err(Error::new(format!(
            "a function gives a text away, and there is no `{free_text_name}` to free it with"
        ))),
        None => Ok(None),
    }
}

fn find_free_function(
    handle: &str,
    functions: &[Function],
    stated_free: Option<&String>,
) -> Result<String> {
    let handle_type = ValueType::Handle(handle.to_owned());
    if let Some(stated_free) = stated_free {
        let stated = functions.iter().find(|item| item.name == *stated_free);
        return match stated {
            Some(function) if is_free_of(function, &handle_type) => Ok(stated_free.clone()),
            _ => Err(Error::new(format!(
                "bindings.toml: `{stated_free}` under [free] is no function that takes only a \
                 `{handle}` and returns nothing"
            ))),
        };
    }
    let mut frees = (functions.iter())
        .filter(|function| is_free_of(function, &handle_type) && is_named_as_free(function));
    match (frees.next(), frees.next()) {
        (Some(free), None) => Ok(free.name.clone()),
        (Some(first), Some(second)) => Err(Error::new(format!(
            "both `{}` and `{}` read as what frees a `{handle}`: state which does under [free] \
             in bindings.toml",
            first.name, second.name
        ))),
        (None, _) => Err(Error::new(format!(
            "nothing frees a `{handle}`: the function that does takes only it, returns nothing, \
             and has a name that ends in `_free`, `_close` or `_stop`, or is stated under \
             [free] in bindings.toml"
        ))),
    }
}

/// The function `bindings.toml` states for how many bytes a handle holds, if it states one.
fn find_memory_function(
    handle: &str,
    functions: &[Function],
    stated_memory: Option<&String>,
) -> Result<Option<String>> {
    let Some(stated_memory) = stated_memory else {
        return Ok(None);
    };
    let handle_type = ValueType::Handle(handle.to_owned());
    let stated = functions.iter().find(|item| item.name == *stated_memory);
    match stated {
        Some(function) if is_memory_of(function, &handle_type) => Ok(Some(stated_memory.clone())),
        _ => Err(Error::new(format!(
            "bindings.toml: `{stated_memory}` under [memory] is no function that takes only a \
             `{handle}` and returns a `usize`"
        ))),
    }
}

/// A function of the shape of one that frees may as well reset or flush: its name tells.
fn is_named_as_free(function: &Function) -> bool {
    (FREE_ENDINGS.iter()).any(|ending| function.name.ends_with(ending))
}

/// Whether a function takes one value of the type, and nothing else, and returns nothing.
fn is_free_of(function: &Function, value: &ValueType) -> bool {
    takes_only(function, value) && function.returns == Returns::Nothing
}

/// Whether a function takes one value of the type, and nothing else, and returns a `usize`.
fn is_memory_of(function: &Function, value: &ValueType) -> bool {
    takes_only(function, value) && function.returns == Returns::Value(ValueType::Usize)
}

fn takes_only(function: &Function, value: &ValueType) -> bool {
    match function.parameters.as_slice() {
        [only] => only.value == *value && only.pass == Pass::Value,
        _ => false,
    }
}

/// The name of the function `<prefix><ending>`, if there is one. It takes nothing and
/// returns `returns`.
fn find_reader(
    functions: &[Function],
    prefix: &str,
    ending: &str,
    returns: &Returns,
) -> Result<Option<String>> {
    let name = format!("{prefix}{ending}");
    let Some(function) = functions.iter().find(|item| item.name == name) else {
        return Ok(None);
    };
    if !function.parameters.is_empty() || function.returns != *returns {
        return Err(Error::new(format!(
            "{name}: it should take nothing, and return {}",
            match returns {
                Returns::Value(ValueType::Text) => "a text the library keeps",
                _ => "a `u32`",
            }
        )));
    }
    Ok(Some(name))
}
