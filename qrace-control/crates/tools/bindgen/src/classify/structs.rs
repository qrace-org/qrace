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

//! Classifies the structs C reads the fields of, and says which way each crosses.

use std::collections::BTreeSet;

use super::members::{Place, classify_members};
use super::settings::Settings;
use super::types::Types;
use crate::abi::{Field, Function, Pass, Struct, ValueType};
use crate::error::{Error, Result};
use crate::source::{Source, SourceStruct};

/// The structs a function takes or gives, alone or inside another, sorted by name. One that
/// no function reaches is not part of the ABI, and is left out.
pub fn classify_structs(
    source: &Source,
    functions: &[Function],
    types: &Types,
    settings: &Settings,
) -> Result<Vec<Struct>> {
    let mut structs = Vec::new();
    for item in &source.structs {
        if !item.is_repr_c {
            continue;
        }
        let classified = classify_struct(item, types, settings)
            .map_err(|error| Error::new(format!("{}: {}", item.name, error.message)))?;
        structs.push(classified);
    }
    let inputs = find_structs_passed(&structs, functions, false);
    let outputs = find_structs_passed(&structs, functions, true);
    for item in &mut structs {
        item.is_input = inputs.contains(&item.name);
        item.is_output = outputs.contains(&item.name);
    }
    structs.retain(|item| item.is_input || item.is_output);
    structs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(structs)
}

fn classify_struct(item: &SourceStruct, types: &Types, settings: &Settings) -> Result<Struct> {
    let stated_lengths = settings.arrays.get(&item.name);
    let stated_values = settings.get_stated_values(&item.name);
    let classified = classify_members(
        &item.fields,
        stated_lengths,
        stated_values,
        types,
        Place::Fields,
    )?;
    let mut fields = Vec::new();
    for (member, (value, pass)) in item.fields.iter().zip(classified) {
        fields.push(Field {
            name: member.name.clone(),
            docs: member.docs.clone(),
            value,
            pass,
        });
    }
    Ok(Struct {
        name: item.name.clone(),
        docs: item.docs.clone(),
        is_input: false,
        is_output: false,
        fields,
    })
}

/// The names of the structs the functions give, if `is_output`, or take, and of the structs
/// inside those.
fn find_structs_passed(
    structs: &[Struct],
    functions: &[Function],
    is_output: bool,
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for function in functions {
        for parameter in &function.parameters {
            let is_result = matches!(parameter.pass, Pass::Out | Pass::OutArray { .. });
            if let ValueType::Struct(name) = &parameter.value
                && is_result == is_output
            {
                names.insert(name.clone());
            }
        }
    }
    // A struct inside a struct may hold a third: go on until a pass finds nothing new.
    loop {
        let count_before = names.len();
        for item in structs {
            if !names.contains(&item.name) {
                continue;
            }
            for field in &item.fields {
                if let ValueType::Struct(name) = &field.value {
                    names.insert(name.clone());
                }
            }
        }
        if names.len() == count_before {
            return names;
        }
    }
}
