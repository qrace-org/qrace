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

//! What `bindings.toml` states: the little of a C ABI its source does not show.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::abi::{ErrorClasses, InternalLayer};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// What wrappers are named after, if not the library's name without its `_ffi`.
    pub name: Option<String>,
    /// What every generated file starts with, such as a licence notice, without comment marks.
    #[serde(default)]
    pub header: String,
    /// The functions, structs and enums that wrappers leave out, by name; a `*` stands for any run of characters.
    #[serde(default)]
    pub skip: Vec<String>,
    /// The functions that may take long, by name; a `*` stands for any run of characters.
    #[serde(default)]
    pub long: Vec<String>,
    /// By function or struct, then by array: the parameter or field that is the array's
    /// length, where its name is not the array's own with `_count` or `_length`.
    #[serde(default)]
    pub arrays: BTreeMap<String, BTreeMap<String, String>>,
    /// By function or struct: the parameters or fields that are one value each, though one
    /// is a pointer and one beside it is named as a length.
    #[serde(default)]
    pub values: BTreeMap<String, Vec<String>>,
    /// By function: the parameters that point to one value which must be given, where the
    /// library refuses null.
    #[serde(default)]
    pub required: BTreeMap<String, Vec<String>>,
    /// By handle: the function that frees it, where its name does not end as one that frees.
    #[serde(default)]
    pub free: BTreeMap<String, String>,
    /// The handles that several threads may read at the same time.
    #[serde(default)]
    pub shared: Vec<String>,
    /// By handle: the function that says how many bytes one holds.
    #[serde(default)]
    pub memory: BTreeMap<String, String>,
    /// By language: the class of the wrapper that a failure is thrown as.
    #[serde(default)]
    pub errors: ErrorClasses,
    /// The languages whose layer only the wrapper it is part of can use.
    #[serde(default)]
    pub internal: Vec<InternalLayer>,
}

impl Settings {
    /// Whether wrappers leave out what has this name.
    pub fn should_skip(&self, name: &str) -> bool {
        (self.skip.iter()).any(|pattern| matches_pattern(pattern, name))
    }

    /// The members of a function or a struct that are stated to be one value each.
    pub fn get_stated_values(&self, owner: &str) -> &[String] {
        match self.values.get(owner) {
            Some(names) => names,
            None => &[],
        }
    }

    /// The parameters of a function that are stated to point to a value which must be given.
    pub fn get_required(&self, function: &str) -> &[String] {
        match self.required.get(function) {
            Some(names) => names,
            None => &[],
        }
    }
}

/// Reads the settings, or none if the file does not exist: an ABI may need none.
pub fn read_settings(path: &Path) -> Result<Settings> {
    if !path.exists() {
        return Ok(Settings::default());
    }
    let text = fs::read_to_string(path)
        .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    toml::from_str(&text).map_err(|error| Error::new(format!("{}: {error}", path.display())))
}

/// Whether a name is the pattern, each `*` of which stands for any run of characters.
pub fn matches_pattern(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == name;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    let has_ends = name.starts_with(first) && name.ends_with(last);
    if !has_ends || name.len() < first.len() + last.len() {
        return false;
    }
    let mut middle = &name[first.len()..name.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match middle.find(part) {
            Some(start) => middle = &middle[start + part.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_without_a_star_is_the_name_itself() {
        assert!(matches_pattern(
            "qrace_control_compile",
            "qrace_control_compile"
        ));
        assert!(!matches_pattern(
            "qrace_control_compile",
            "qrace_control_compile_to_device"
        ));
    }

    #[test]
    fn a_star_stands_for_any_run_of_characters() {
        assert!(matches_pattern(
            "qrace_control_qblox_*",
            "qrace_control_qblox_connect"
        ));
        assert!(matches_pattern(
            "qrace_control_*_read",
            "qrace_control_schedule_read"
        ));
        assert!(matches_pattern("*", "anything"));
        assert!(!matches_pattern(
            "qrace_control_*_read",
            "qrace_control_schedule_read_all"
        ));
        assert!(matches_pattern(
            "qrace_control_*_get_*_count",
            "qrace_control_results_get_name_count"
        ));
        assert!(!matches_pattern(
            "qrace_control_qblox_*",
            "qrace_control_spi_rack_connect"
        ));
        assert!(!matches_pattern(
            "qrace_control_*_read",
            "qrace_control_read"
        ));
    }

    #[test]
    fn a_key_the_generator_does_not_know_is_refused() {
        let settings: std::result::Result<Settings, _> = toml::from_str("lengths = []");
        assert!(settings.is_err());
    }
}
