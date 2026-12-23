// This code is part of rfqontrol-tuner.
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

//! A node's sweeps: each qubit's points, and what each run of them takes.

use serde_json::{Value, json};

use crate::Error;
use crate::config::SessionConfig;
use crate::nodes::Node;
use crate::state::{Record, get_value};

/// A qubit's points of each sweep of a node.
pub(super) type Sweeps = (String, Vec<Vec<f64>>);

/// Each qubit's points of each sweep, all as many.
pub(super) fn get_sweeps(
    node: &Node,
    records: &[(String, Record)],
    config: &SessionConfig,
) -> Result<Vec<Sweeps>, Error> {
    let sweeps = (records.iter())
        .map(|(qubit, record)| {
            Ok((
                qubit.clone(),
                (node.get_points)(qubit, record, &config.device)?,
            ))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let get_counts = |points: &[Vec<f64>]| points.iter().map(Vec::len).collect::<Vec<_>>();
    let counts: Vec<Vec<usize>> = sweeps
        .iter()
        .map(|(_, points)| get_counts(points))
        .collect();
    if let Some((qubit, points)) =
        (sweeps.iter()).find(|(_, points)| points.iter().any(Vec::is_empty))
    {
        let empty: Vec<&str> = (node.sweeps.iter().zip(points))
            .filter(|(_, points)| points.is_empty())
            .map(|(name, _)| *name)
            .collect();
        return Err(Error::invalid_input(format!(
            "it sweeps no points of {empty:?} for {qubit}: each sweep needs at least one"
        )));
    }
    if counts.windows(2).any(|pair| pair[0] != pair[1]) || counts[0].len() != node.sweeps.len() {
        return Err(Error::invalid_input(format!(
            "it sweeps {counts:?} points for the qubits: each must sweep as many"
        )));
    }
    Ok(sweeps)
}

/// The index of each outer point, the first sweep slowest; one of none where the node has no outer sweeps.
pub(super) fn get_outer_points(node: &Node, sweeps: &[Sweeps]) -> Vec<Vec<usize>> {
    let counts: Vec<usize> = sweeps[0].1[..node.outer_sweeps]
        .iter()
        .map(Vec::len)
        .collect();
    let mut points = vec![Vec::new()];
    for count in counts {
        points = (points.into_iter())
            .flat_map(|point| {
                (0..count).map(move |index| {
                    let mut point = point.clone();
                    point.push(index);
                    point
                })
            })
            .collect();
    }
    points
}

/// Each qubit's record for one run: the node's outer fields set to the run's points.
pub(super) fn get_run_records(
    node: &Node,
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    outer: &[usize],
) -> Vec<(String, Record)> {
    (records.iter().zip(sweeps))
        .map(|((qubit, record), (_, points))| {
            let mut record = record.clone();
            for (field, from) in node.reads_from {
                if let Some(value) = get_value(&record, from).cloned() {
                    crate::state::set_value(&mut record, field, value);
                }
            }
            for (sweep, field) in node.outer_fields {
                let index = node.sweeps.iter().position(|name| name == sweep);
                if let Some(&point) = index.and_then(|index| outer.get(index)) {
                    let value = points[index.expect("found above")][point];
                    crate::state::set_value(&mut record, field, json!(value));
                }
            }
            (qubit.clone(), record)
        })
        .collect()
}

/// The sweeps of one run: each outer sweep cut to its point at `outer`, the inner ones whole.
pub(super) fn get_run_sweeps(node: &Node, sweeps: &[Sweeps], outer: &[usize]) -> Vec<Sweeps> {
    (sweeps.iter())
        .map(|(qubit, points)| {
            let points = (points.iter().enumerate())
                .map(|(index, values)| match outer.get(index) {
                    Some(&point) if index < node.outer_sweeps => vec![values[point]],
                    _ => values.clone(),
                })
                .collect();
            (qubit.clone(), points)
        })
        .collect()
}

/// How many points a qubit has: the product of its sweeps'.
pub(super) fn get_point_count(sweeps: &[Sweeps]) -> usize {
    sweeps[0].1.iter().map(Vec::len).product()
}

/// A run's inputs besides its sweeps: each an array over the elements, padded with 0 to the longest.
pub(super) fn get_inputs(
    node: &Node,
    records: &[(String, Record)],
    sweeps: &[Sweeps],
) -> Result<Vec<(String, Value)>, Error> {
    let Some(get) = node.get_inputs else {
        return Ok(Vec::new());
    };
    let mut names: Vec<&'static str> = Vec::new();
    let mut arrays: Vec<Vec<Vec<f64>>> = Vec::new();
    for (element, ((qubit, record), (_, points))) in records.iter().zip(sweeps).enumerate() {
        let inputs = get(qubit, record, points)?;
        let these: Vec<&str> = inputs.iter().map(|(name, _)| *name).collect();
        if element == 0 {
            names = these.clone();
            arrays = vec![Vec::new(); names.len()];
        }
        if these != names {
            return Err(Error::invalid_input(format!(
                "{qubit}'s inputs are {these:?}, where the first element's are {names:?}"
            )));
        }
        for (array, (_, values)) in arrays.iter_mut().zip(inputs) {
            array.push(values);
        }
    }
    for (index, name) in names.iter().enumerate() {
        let is_taken = names[..index].contains(name)
            || ["elements", "points"].contains(name)
            || (node.sweeps.iter())
                .any(|sweep| *name == *sweep || *name == format!("{sweep}_points"));
        if is_taken || !is_identifier(name) {
            return Err(Error::invalid_input(format!(
                "{}'s inputs name {name:?}: an input's name is an identifier that no other input, sweep, \
                 elements or points takes",
                node.name
            )));
        }
    }
    let mut inputs = Vec::new();
    for (name, mut array) in names.into_iter().zip(arrays) {
        // An array of OpenQASM has at least one element in each dimension.
        let length = array.iter().map(Vec::len).max().unwrap_or(0).max(1);
        for values in &mut array {
            values.resize(length, 0.0);
        }
        inputs.push((name.to_string(), json!(array)));
        inputs.push((format!("{name}_points"), json!(length)));
    }
    Ok(inputs)
}

/// Whether `name` is an identifier of OpenQASM: a letter or `_`, then letters, digits and `_`.
fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Where a run is in the node's outer sweeps, for its errors: each outer sweep's value of each qubit.
pub(super) fn get_run_name(node: &Node, sweeps: &[Sweeps]) -> String {
    (node.sweeps[..node.outer_sweeps].iter().enumerate())
        .map(|(index, name)| {
            let values: Vec<String> = (sweeps.iter())
                .map(|(qubit, points)| format!("{qubit} {}", points[index][0]))
                .collect();
            format!("{name} {}", values.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}
