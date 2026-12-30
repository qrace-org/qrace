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

//! What the circuits of a job measured: made up, the same for every circuit.

use num_complex::Complex64;
use qrace_control_dataset::{Attributes, Axis, Dataset, Values, Variable, to_npz};
use serde_json::{Value, json};

/// The point of a shot whose bits are 0, and of one whose bits are 1.
const POINTS: [[f64; 2]; 2] = [[-1.0, 0.5], [1.0, 0.5]];
const TRACE: [[f64; 2]; 4] = [[0.0, 0.5], [1.0, 0.5], [2.0, 0.5], [3.0, 0.5]];
const TRACE_FREQUENCY: f64 = 50e6;
const TRACE_START: f64 = 2e-6;
/// The number that the backend's owners know the first qubit by.
const FIRST_QUBIT_ID: u64 = 6;

/// What a backend sends of each circuit: at level 2 the bits of each shot, as hexadecimal numbers;
/// at level 1 the points of each shot, bit by bit; at level 0 the signal of each bit.
pub(crate) fn measure_circuits(params: &Value) -> Vec<Value> {
    let mut memory = Vec::new();
    for num_clbits in list_bit_counts(params) {
        let points = get_points(params);
        memory.push(match get_level(params) {
            0 => json!(vec![points; num_clbits]),
            1 => points
                .iter()
                .map(|point| json!(vec![point; num_clbits]))
                .collect(),
            _ => json!(get_hexadecimal_shots(params, num_clbits)),
        });
    }
    memory
}

/// The file of all that the job measured, in which qubit 0 was measured into bit 0, and so on.
pub(crate) fn get_data_file(job_id: &str, params: &Value) -> Vec<u8> {
    let mut circuits = Vec::new();
    let mut dataset = Dataset::default();
    let axis = if get_level(params) == 0 {
        "time"
    } else {
        "shot"
    };
    let points = get_points(params);
    for (circuit, num_clbits) in list_bit_counts(params).into_iter().enumerate() {
        let mut measurements = Vec::new();
        for clbit in 0..num_clbits {
            measurements.push([FIRST_QUBIT_ID + clbit as u64, clbit as u64]);
            let name = format!("circuit{circuit}_measurement{clbit}");
            dataset.variables.insert(name, get_variable(params, axis));
        }
        circuits.push(json!({"name": "", "num_clbits": num_clbits, "measurements": measurements}));
    }
    let values = (0..points.len()).map(|place| place as f64).collect();
    let attributes = Attributes::new();
    dataset
        .axes
        .insert(axis.to_owned(), Axis { values, attributes });
    dataset.attributes = Attributes::from([
        ("job_id".to_owned(), json!(job_id)),
        ("meas_level".to_owned(), params["meas_level"].clone()),
        ("meas_return".to_owned(), params["meas_return"].clone()),
        ("shots".to_owned(), params["shots"].clone()),
        ("circuits".to_owned(), json!(circuits)),
    ]);
    to_npz(&dataset).unwrap_or_default()
}

fn get_level(params: &Value) -> u64 {
    params["meas_level"].as_u64().unwrap_or_default()
}

fn list_bit_counts(params: &Value) -> Vec<usize> {
    let circuits = params["circuits"].as_array();
    let mut counts = Vec::new();
    for circuit in circuits.into_iter().flatten() {
        counts.push(circuit["num_clbits"].as_u64().unwrap_or_default() as usize);
    }
    counts
}

/// The points of any one bit: of each shot, their mean, or the signal.
fn get_points(params: &Value) -> Vec<[f64; 2]> {
    if get_level(params) == 0 {
        return TRACE.to_vec();
    }
    let shots = params["shots"].as_u64().unwrap_or_default() as usize;
    let points: Vec<[f64; 2]> = POINTS.into_iter().cycle().take(shots).collect();
    if params["meas_return"] != "avg" {
        return points;
    }
    let sum: f64 = points.iter().map(|point| point[0]).sum();
    vec![[sum / shots as f64, POINTS[0][1]]]
}

fn get_hexadecimal_shots(params: &Value, num_clbits: usize) -> Vec<String> {
    let shots = params["shots"].as_u64().unwrap_or_default();
    let ones = (1_u64 << num_clbits) - 1;
    (0..shots)
        .map(|shot| format!("{:#x}", if shot % 2 == 0 { 0 } else { ones }))
        .collect()
}

fn get_variable(params: &Value, axis: &str) -> Variable {
    let mut attributes = Attributes::new();
    if get_level(params) == 0 {
        attributes.insert("frequency".to_owned(), json!(TRACE_FREQUENCY));
        attributes.insert("start".to_owned(), json!(TRACE_START));
    }
    let points = get_points(params);
    Variable {
        axes: vec![axis.to_owned()],
        values: Values::Complex(points.iter().map(|&[i, q]| Complex64::new(i, q)).collect()),
        attributes,
    }
}
