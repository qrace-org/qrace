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
use crate::nodes::{GetInputs, Node};
use crate::state::{Record, get_value, set_value};

/// A qubit's points of each sweep of a node.
pub(super) type Sweeps = (String, Vec<Vec<f64>>);

/// A run's inputs as the node gives them, element by element.
struct ElementInputs {
    names: Vec<&'static str>,
    /// For each name, the array of each element.
    arrays: Vec<Vec<Vec<f64>>>,
}

/// Each qubit's points of each sweep, all as many.
pub(super) fn get_sweeps(
    node: &Node,
    records: &[(String, Record)],
    config: &SessionConfig,
) -> Result<Vec<Sweeps>, Error> {
    let mut sweeps = Vec::new();
    for (qubit, record) in records {
        let points = (node.get_points)(qubit, record, &config.device)?;
        sweeps.push((qubit.clone(), points));
    }
    check_points(node, &sweeps)?;
    Ok(sweeps)
}

/// The index of each outer point, the first sweep slowest; one of none where the node has no outer sweeps.
pub(super) fn get_outer_points(node: &Node, sweeps: &[Sweeps]) -> Vec<Vec<usize>> {
    let mut points = vec![Vec::new()];
    for values in &sweeps[0].1[..node.outer_sweeps] {
        // Each point so far, once for each value of this sweep.
        let mut longer = Vec::new();
        for point in &points {
            for index in 0..values.len() {
                let mut point: Vec<usize> = point.clone();
                point.push(index);
                longer.push(point);
            }
        }
        points = longer;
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
    let mut run_records = Vec::new();
    for (place, (qubit, record)) in records.iter().enumerate() {
        let points = &sweeps[place].1;
        run_records.push((qubit.clone(), get_run_record(node, record, points, outer)));
    }
    run_records
}

/// The sweeps of one run: each outer sweep cut to its point at `outer`, the inner ones whole.
pub(super) fn get_run_sweeps(node: &Node, sweeps: &[Sweeps], outer: &[usize]) -> Vec<Sweeps> {
    let mut run_sweeps = Vec::new();
    for (qubit, points) in sweeps {
        let mut cut = Vec::new();
        for (index, values) in points.iter().enumerate() {
            match outer.get(index) {
                Some(&point) if index < node.outer_sweeps => cut.push(vec![values[point]]),
                _ => cut.push(values.clone()),
            }
        }
        run_sweeps.push((qubit.clone(), cut));
    }
    run_sweeps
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
    let inputs = gather_inputs(get, records, sweeps)?;
    check_input_names(node, &inputs.names)?;
    Ok(pad_inputs(inputs))
}

/// Where a run is in the node's outer sweeps, for its errors: each outer sweep's value of each qubit.
pub(super) fn get_run_name(node: &Node, sweeps: &[Sweeps]) -> String {
    let mut parts = Vec::new();
    for (index, name) in node.sweeps[..node.outer_sweeps].iter().enumerate() {
        let mut values = Vec::new();
        for (qubit, points) in sweeps {
            values.push(format!("{qubit} {}", points[index][0]));
        }
        parts.push(format!("{name} {}", values.join(", ")));
    }
    parts.join("; ")
}

/// That each sweep of each qubit has a point, and the qubits sweep as many as each other.
fn check_points(node: &Node, sweeps: &[Sweeps]) -> Result<(), Error> {
    let mut counts: Vec<Vec<usize>> = Vec::new();
    for (qubit, points) in sweeps {
        check_no_empty_sweep(node, qubit, points)?;
        counts.push(points.iter().map(Vec::len).collect());
    }
    if counts.windows(2).any(|pair| pair[0] != pair[1]) || counts[0].len() != node.sweeps.len() {
        return Err(Error::invalid_input(format!(
            "it sweeps {counts:?} points for the qubits: each must sweep as many"
        )));
    }
    Ok(())
}

/// That each of the qubit's sweeps has a point.
fn check_no_empty_sweep(node: &Node, qubit: &str, points: &[Vec<f64>]) -> Result<(), Error> {
    if !points.iter().any(Vec::is_empty) {
        return Ok(());
    }
    let mut empty = Vec::new();
    for (name, points) in node.sweeps.iter().zip(points) {
        if points.is_empty() {
            empty.push(*name);
        }
    }
    Err(Error::invalid_input(format!(
        "it sweeps no points of {empty:?} for {qubit}: each sweep needs at least one"
    )))
}

/// One qubit's record for the run at `outer`: the fields the node reads from others copied, then its outer
/// fields set to the run's points.
fn get_run_record(node: &Node, record: &Record, points: &[Vec<f64>], outer: &[usize]) -> Record {
    let mut record = record.clone();
    for (field, from) in node.reads_from {
        if let Some(value) = get_value(&record, from).cloned() {
            set_value(&mut record, field, value);
        }
    }
    for (sweep, field) in node.outer_fields {
        let Some(index) = node.sweeps.iter().position(|name| name == sweep) else {
            continue;
        };
        if let Some(&point) = outer.get(index) {
            set_value(&mut record, field, json!(points[index][point]));
        }
    }
    record
}

/// The node's inputs of each element, in the elements' order, each element's under the same names.
fn gather_inputs(
    get: GetInputs,
    records: &[(String, Record)],
    sweeps: &[Sweeps],
) -> Result<ElementInputs, Error> {
    let mut names: Vec<&'static str> = Vec::new();
    let mut arrays: Vec<Vec<Vec<f64>>> = Vec::new();
    for (element, (qubit, record)) in records.iter().enumerate() {
        let inputs = get(qubit, record, &sweeps[element].1)?;
        let element_names: Vec<&str> = inputs.iter().map(|(name, _)| *name).collect();
        if element == 0 {
            names = element_names.clone();
            arrays = vec![Vec::new(); names.len()];
        }
        if element_names != names {
            return Err(Error::invalid_input(format!(
                "{qubit}'s inputs are {element_names:?}, where the first element's are {names:?}"
            )));
        }
        for (array, (_, values)) in arrays.iter_mut().zip(inputs) {
            array.push(values);
        }
    }
    Ok(ElementInputs { names, arrays })
}

/// That each input's name is one a program can take.
fn check_input_names(node: &Node, names: &[&str]) -> Result<(), Error> {
    for (index, name) in names.iter().enumerate() {
        let is_sweep =
            (node.sweeps.iter()).any(|sweep| *name == *sweep || *name == format!("{sweep}_points"));
        let is_taken =
            names[..index].contains(name) || ["elements", "points"].contains(name) || is_sweep;
        if is_taken || !is_identifier(name) {
            return Err(Error::invalid_input(format!(
                "{}'s inputs name {name:?}: an input's name is an identifier that no other input, sweep, \
                 elements or points takes",
                node.name
            )));
        }
    }
    Ok(())
}

/// Each input's array over the elements, and its length as `<name>_points`.
fn pad_inputs(element_inputs: ElementInputs) -> Vec<(String, Value)> {
    let ElementInputs { names, arrays } = element_inputs;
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
    inputs
}

/// Whether `name` is an identifier of OpenQASM: a letter or `_`, then letters, digits and `_`.
fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}
