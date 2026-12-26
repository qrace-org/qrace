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

//! What a wrapper's function takes and gives, worked out from the parameters C takes.

use crate::abi::{Field, Function, Parameter, Pass, ValueType};

/// The parameters of a function, by what a wrapper does with each. It points to them where
/// they are, in the function: `'a` is how long the function is there.
pub struct Plan<'a> {
    /// What the caller of the wrapper passes: values, values that may be left out, arrays.
    pub inputs: Vec<&'a Parameter>,
    /// What the caller gets back.
    pub results: Vec<&'a Parameter>,
    /// The lengths the wrapper works out from the arrays it is given.
    pub lengths: Vec<&'a Parameter>,
}

/// Sorts the parameters of a function by what a wrapper does with each.
pub fn get_plan(function: &Function) -> Plan<'_> {
    let mut plan = Plan {
        inputs: Vec::new(),
        results: Vec::new(),
        lengths: Vec::new(),
    };
    for parameter in &function.parameters {
        match parameter.pass {
            Pass::Value | Pass::Optional | Pass::Array { .. } | Pass::FixedArray { .. } => {
                plan.inputs.push(parameter);
            }
            Pass::Length => plan.lengths.push(parameter),
            Pass::Out | Pass::OutArray { .. } => plan.results.push(parameter),
            Pass::OutLength => {}
        }
    }
    plan
}

/// The handles a function takes, which a call holds until it has returned.
pub fn get_handles_taken(function: &Function) -> Vec<&Parameter> {
    let mut handles = Vec::new();
    for parameter in &function.parameters {
        if parameter.pass == Pass::Value && matches!(parameter.value, ValueType::Handle(_)) {
            handles.push(parameter);
        }
    }
    handles
}

/// The names of the arrays among a function's parameters that `length` counts.
pub fn get_arrays_counted_by<'a>(function: &'a Function, length: &str) -> Vec<&'a str> {
    let mut arrays = Vec::new();
    for parameter in &function.parameters {
        if is_counted_by(&parameter.pass, length) {
            arrays.push(parameter.name.as_str());
        }
    }
    arrays
}

/// The names of the arrays among a struct's fields that `length` counts.
pub fn get_fields_counted_by<'a>(fields: &'a [Field], length: &str) -> Vec<&'a str> {
    let mut arrays = Vec::new();
    for field in fields {
        if is_counted_by(&field.pass, length) {
            arrays.push(field.name.as_str());
        }
    }
    arrays
}

fn is_counted_by(pass: &Pass, length: &str) -> bool {
    match pass {
        Pass::Array { length: counted_by } => counted_by == length,
        Pass::FixedArray {
            length: Some(counted_by),
            ..
        } => counted_by == length,
        _ => false,
    }
}
