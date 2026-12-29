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

//! Turns what a crate's source declares into the ABI wrappers are written from, and refuses
//! a function or a struct it cannot say how to wrap.

mod functions;
mod members;
mod plumbing;
mod settings;
mod structs;
mod types;

pub use settings::{Settings, matches_pattern, read_settings};

use crate::abi::{Abi, Enum, ErrorClasses, InternalLayer};
use crate::error::{Error, Result};
use crate::source::{Manifest, Source};

/// What the name of a library ends with, which a wrapper's name leaves out.
const LIBRARY_ENDING: &str = "_ffi";
/// The name, after the prefix, that every layer gives the version of the source it was
/// generated from.
const VERSION_NAME: &str = "version";

/// Classifies every function, struct, enum and handle of a crate's source.
///
/// `prefix` is what the name of each of its functions starts with, such as `qrace_control_`.
pub fn classify(
    source: &Source,
    manifest: &Manifest,
    prefix: &str,
    settings: &Settings,
) -> Result<Abi> {
    check_skip_names_what_exists(source, settings)?;
    let source = &leave_out_skipped(source, settings);
    check_functions_start_with_prefix(source, prefix)?;
    check_no_function_is_named_as_the_version(source, prefix)?;
    check_settings_name_what_exists(source, settings)?;
    check_errors_name_classes(&settings.errors)?;
    check_internal_layers_throw_a_public_class(settings)?;
    let types = types::get_types(source);

    let status = functions::find_status(source, &types)?;
    let functions = functions::classify_functions(source, &types, settings)?;
    let structs = structs::classify_structs(source, &functions, &types, settings)?;
    let handles = plumbing::find_handles(source, &functions, settings)?;
    let errors = plumbing::find_error_functions(&functions, prefix)?;
    let free_text = plumbing::find_free_text(&functions, prefix)?;

    let library_stem = manifest.library.strip_suffix(LIBRARY_ENDING);
    let default_name = library_stem.unwrap_or(&manifest.library);
    let mut constants = source.constants.clone();
    constants.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Abi {
        name: settings.name.clone().unwrap_or(default_name.to_owned()),
        library: manifest.library.clone(),
        package: manifest.package.clone(),
        version: manifest.version.clone(),
        prefix: prefix.to_owned(),
        header: settings.header.trim().to_owned(),
        status,
        errors,
        error_classes: settings.errors.clone(),
        internal: settings.internal.clone(),
        free_text,
        constants,
        enums: get_enums(source),
        structs,
        handles,
        functions,
    })
}

fn check_skip_names_what_exists(source: &Source, settings: &Settings) -> Result<()> {
    let functions = source.functions.iter().map(|function| &function.name);
    let structs = source.structs.iter().map(|item| &item.name);
    let enums = source.enums.iter().map(|item| &item.name);
    let names: Vec<&String> = functions.chain(structs).chain(enums).collect();
    for pattern in &settings.skip {
        if !names.iter().any(|name| matches_pattern(pattern, name)) {
            return Err(Error::new(format!(
                "bindings.toml: `{pattern}` under `skip` names nothing in the source"
            )));
        }
    }
    Ok(())
}

/// The source without what the settings leave out. A struct or a handle that only those reach is
/// left out for want of a function that reaches it.
fn leave_out_skipped(source: &Source, settings: &Settings) -> Source {
    let mut kept = source.clone();
    kept.functions
        .retain(|function| !settings.should_skip(&function.name));
    kept.structs
        .retain(|item| !settings.should_skip(&item.name));
    kept.enums.retain(|item| !settings.should_skip(&item.name));
    kept
}

/// Checks that a program can catch by type what an internal layer throws: its own exception is as
/// internal as the rest of it.
fn check_internal_layers_throw_a_public_class(settings: &Settings) -> Result<()> {
    for layer in &settings.internal {
        let (language, class) = match layer {
            InternalLayer::Csharp => ("csharp", &settings.errors.csharp),
            InternalLayer::Java => ("java", &settings.errors.java),
        };
        if class.is_none() {
            return Err(Error::new(format!(
                "bindings.toml: `internal` has {language}, so `{language}` under [errors] must name a \
                 class that a program can catch"
            )));
        }
    }
    Ok(())
}

fn check_functions_start_with_prefix(source: &Source, prefix: &str) -> Result<()> {
    for function in &source.functions {
        if !function.name.starts_with(prefix) {
            return Err(Error::new(format!(
                "{}: {}: its name does not start with `{prefix}`",
                function.file, function.name
            )));
        }
    }
    Ok(())
}

/// `<prefix>version` would have, in every layer, the name of the constant that is the
/// version of the source the layer was generated from.
fn check_no_function_is_named_as_the_version(source: &Source, prefix: &str) -> Result<()> {
    let version_name = format!("{prefix}{VERSION_NAME}");
    for function in &source.functions {
        if function.name == version_name {
            return Err(Error::new(format!(
                "{}: {version_name}: every layer has a constant of this name, the version of \
                 the source it was generated from, and the generator knows no function for the \
                 version of the library that is loaded: name it otherwise until it does",
                function.file
            )));
        }
    }
    Ok(())
}

/// A setting that names nothing is one the source has moved away from: it is refused, so
/// that `bindings.toml` cannot keep saying what no longer holds.
fn check_settings_name_what_exists(source: &Source, settings: &Settings) -> Result<()> {
    for pattern in &settings.long {
        let names_one =
            (source.functions.iter()).any(|function| matches_pattern(pattern, &function.name));
        if !names_one {
            return Err(Error::new(format!(
                "bindings.toml: `{pattern}` under `long` names no function"
            )));
        }
    }
    for name in settings.arrays.keys() {
        check_names_function_or_struct(source, "arrays", name)?;
    }
    for name in settings.values.keys() {
        check_names_function_or_struct(source, "values", name)?;
    }
    for name in settings.required.keys() {
        check_names_function(source, "required", name)?;
    }
    for name in settings.free.keys() {
        check_names_handle(source, "[free]", name)?;
    }
    for name in &settings.shared {
        check_names_handle(source, "`shared`", name)?;
    }
    for name in settings.memory.keys() {
        check_names_handle(source, "[memory]", name)?;
    }
    Ok(())
}

fn check_names_handle(source: &Source, table: &str, name: &str) -> Result<()> {
    let is_handle = (source.structs.iter()).any(|item| item.name == name && !item.is_repr_c);
    if !is_handle {
        return Err(Error::new(format!(
            "bindings.toml: `{name}` under {table} names no handle"
        )));
    }
    Ok(())
}

/// The names are written into code, so each is only what the language takes there.
fn check_errors_name_classes(errors: &ErrorClasses) -> Result<()> {
    for class_name in [&errors.csharp, &errors.java].into_iter().flatten() {
        if !class_name.split('.').all(is_identifier) {
            return Err(Error::new(format!(
                "bindings.toml: `{class_name}` under [errors] is no name of a class"
            )));
        }
    }
    if let Some(class_name) = &errors.ruby
        && !class_name.split("::").all(is_identifier)
    {
        return Err(Error::new(format!(
            "bindings.toml: `{class_name}` under [errors] is no name of a class"
        )));
    }
    if let Some(class) = &errors.python {
        match class.split_once('#') {
            Some((module, name)) if is_python_module(module) && is_identifier(name) => {}
            _ => {
                return Err(Error::new(format!(
                    "bindings.toml: `{class}` under [errors] is no module, `#` and class, as in \
                     `..errors#AbcError`"
                )));
            }
        }
    }
    if let Some(package) = &errors.go
        && !is_import_path(package)
    {
        return Err(Error::new(format!(
            "bindings.toml: `{package}` under [errors] is no path of a package of Go"
        )));
    }
    for class in [&errors.dart, &errors.javascript].into_iter().flatten() {
        match class.split_once('#') {
            Some((module, name)) if is_module_path(module) && is_identifier(name) => {}
            _ => {
                return Err(Error::new(format!(
                    "bindings.toml: `{class}` under [errors] is no module, `#` and class, as in \
                     `../errors.js#AbcError`"
                )));
            }
        }
    }
    Ok(())
}

fn is_identifier(name: &str) -> bool {
    let starts_as_one = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_');
    starts_as_one && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_module_path(path: &str) -> bool {
    !path.is_empty() && !path.contains(|c: char| c == '\'' || c == '\\' || c.is_control())
}

/// Whether Python could import from it: `abc.errors`, or `..errors` from where `api.py` is.
fn is_python_module(module: &str) -> bool {
    let name = module.trim_start_matches('.');
    let is_folder = name.is_empty() && !module.is_empty();
    is_folder || name.split('.').all(is_identifier)
}

fn is_import_path(path: &str) -> bool {
    let is_allowed = |c: char| c.is_ascii_alphanumeric() || "-._~/".contains(c);
    !path.is_empty() && path.chars().all(is_allowed)
}

fn check_names_function(source: &Source, table: &str, name: &str) -> Result<()> {
    if !source.functions.iter().any(|item| item.name == name) {
        return Err(Error::new(format!(
            "bindings.toml: `{name}` under [{table}] names no function"
        )));
    }
    Ok(())
}

fn check_names_function_or_struct(source: &Source, table: &str, name: &str) -> Result<()> {
    let is_function = source.functions.iter().any(|item| item.name == name);
    let is_struct = source.structs.iter().any(|item| item.name == name);
    if !is_function && !is_struct {
        return Err(Error::new(format!(
            "bindings.toml: `{name}` under [{table}] names no function or struct"
        )));
    }
    Ok(())
}

fn get_enums(source: &Source) -> Vec<Enum> {
    let mut enums = Vec::new();
    for item in &source.enums {
        enums.push(Enum {
            name: item.name.clone(),
            docs: item.docs.clone(),
            variants: item.variants.clone(),
        });
    }
    enums.sort_by(|a, b| a.name.cmp(&b.name));
    enums
}

#[cfg(test)]
mod tests;
