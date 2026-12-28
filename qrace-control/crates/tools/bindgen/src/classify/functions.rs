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

//! Classifies the functions: what each takes, gives and returns.

use std::collections::BTreeSet;

use super::members::{Place, classify_members};
use super::settings::{Settings, matches_pattern};
use super::types::{CHAR_NAME, Types, get_value_type};
use crate::abi::{Function, Parameter, Pass, Returns, ValueType};
use crate::error::{Error, Result};
use crate::source::{CType, Source, SourceFunction};

/// The enum that the functions that can fail return. There is one for the whole ABI.
pub fn find_status(source: &Source, types: &Types) -> Result<String> {
    let mut returned_enums = BTreeSet::new();
    for function in &source.functions {
        if let Some(CType::Named(name)) = &function.returns
            && types.enums.contains(name)
        {
            returned_enums.insert(name.clone());
        }
    }
    let mut returned_enums = returned_enums.into_iter();
    match (returned_enums.next(), returned_enums.next()) {
        (Some(status), None) => check_status_has_success(source, status),
        (Some(first), Some(second)) => Err(Error::new(format!(
            "functions return both `{first}` and `{second}`: one enum is the status of all"
        ))),
        (None, _) => Err(Error::new(
            "no function returns an enum, so the ABI has no status to tell a failure by",
        )),
    }
}

/// The functions, sorted by name so that moving one in the source changes nothing.
pub fn classify_functions(
    source: &Source,
    types: &Types,
    settings: &Settings,
) -> Result<Vec<Function>> {
    let mut functions = Vec::new();
    for function in &source.functions {
        let classified = classify_function(function, types, settings).map_err(|error| {
            Error::new(format!(
                "{}: {}: {}",
                function.file, function.name, error.message
            ))
        })?;
        functions.push(classified);
    }
    functions.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(functions)
}

fn check_status_has_success(source: &Source, status: String) -> Result<String> {
    let mut has_success = false;
    for item in &source.enums {
        if item.name != status {
            continue;
        }
        for variant in &item.variants {
            if variant.value == 0 {
                has_success = true;
            }
        }
    }
    if !has_success {
        return Err(Error::new(format!(
            "`{status}` is the status, and has no variant of value 0 for success"
        )));
    }
    Ok(status)
}

fn classify_function(
    function: &SourceFunction,
    types: &Types,
    settings: &Settings,
) -> Result<Function> {
    let stated_lengths = settings.arrays.get(&function.name);
    let classified = classify_members(
        &function.parameters,
        stated_lengths,
        settings.get_stated_values(&function.name),
        types,
        Place::Parameters,
    )?;
    let mut parameters = Vec::new();
    for (member, (value, pass)) in function.parameters.iter().zip(classified) {
        parameters.push(Parameter {
            name: member.name.clone(),
            value,
            pass,
        });
    }
    require_stated_parameters(&mut parameters, settings.get_required(&function.name))?;
    check_results_come_last(&parameters)?;
    let returns = classify_return(function.returns.as_ref(), types)?;
    check_value_is_the_only_result(&returns, &parameters)?;
    let is_long = (settings.long.iter()).any(|pattern| matches_pattern(pattern, &function.name));
    Ok(Function {
        name: function.name.clone(),
        docs: function.docs.clone(),
        is_long,
        returns,
        parameters,
    })
}

/// Makes each parameter that `bindings.toml` lists under [required] one that must be given. Only
/// a pointer to one value can be: a layer takes a text or a handle that may be null as it is.
fn require_stated_parameters(parameters: &mut [Parameter], required: &[String]) -> Result<()> {
    for name in required {
        let parameter = parameters.iter_mut().find(|item| item.name == *name);
        match parameter {
            Some(parameter) if parameter.pass == Pass::Optional => parameter.pass = Pass::Required,
            Some(_) => {
                return Err(Error::new(format!(
                    "`{name}`: bindings.toml lists it under [required], and it is no pointer to \
                     one value that may be left out"
                )));
            }
            None => {
                return Err(Error::new(format!(
                    "`{name}`: bindings.toml lists it under [required], and there is no `{name}`"
                )));
            }
        }
    }
    Ok(())
}

/// A function gives its results by returning one value or by writing them, and a layer
/// returns the one or the others: of both, it would drop what is written.
fn check_value_is_the_only_result(returns: &Returns, parameters: &[Parameter]) -> Result<()> {
    if !matches!(returns, Returns::Value(_)) {
        return Ok(());
    }
    for parameter in parameters {
        if is_result(&parameter.pass) {
            return Err(Error::new(format!(
                "`{}`: the function writes it and returns a value too: return a status, and \
                 write the value as one more result",
                parameter.name
            )));
        }
    }
    Ok(())
}

fn is_result(pass: &Pass) -> bool {
    matches!(pass, Pass::Out | Pass::OutArray { .. } | Pass::OutLength)
}

/// The ABI gives its results through its last parameters. A pointer that may be written and
/// has a parameter to read after it is something else, which the generator does not know.
fn check_results_come_last(parameters: &[Parameter]) -> Result<()> {
    let mut last_result = None;
    for parameter in parameters {
        match (is_result(&parameter.pass), last_result) {
            (true, _) => last_result = Some(&parameter.name),
            (false, Some(result)) => {
                return Err(Error::new(format!(
                    "`{result}`: it is a pointer the function may write to, and `{}` after it \
                     is not: results are the last parameters",
                    parameter.name
                )));
            }
            (false, None) => {}
        }
    }
    Ok(())
}

fn classify_return(returned: Option<&CType>, types: &Types) -> Result<Returns> {
    let unknown = || Error::new("it returns what is no status, number or text the library keeps");
    match returned {
        None => Ok(Returns::Nothing),
        Some(CType::Named(name)) if types.enums.contains(name) => Ok(Returns::Status),
        Some(CType::Named(name)) => match get_value_type(name, types) {
            Ok(ValueType::Struct(_)) | Err(_) => Err(unknown()),
            Ok(value) => Ok(Returns::Value(value)),
        },
        Some(CType::Pointer { is_const: true, to }) => match to.as_ref() {
            CType::Named(name) if name == CHAR_NAME => Ok(Returns::Value(ValueType::Text)),
            _ => Err(unknown()),
        },
        Some(_) => Err(unknown()),
    }
}
