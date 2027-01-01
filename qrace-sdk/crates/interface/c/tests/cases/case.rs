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

//! What `bindings/cases/cases.json` has in it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// A circuit, or counts, and what is asked of them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The circuit starts with as many qubits and bits, or else as the program `qasm`, as the one
    /// in the file `qasm_file` of `bindings/cases`, or as a ready-made one.
    #[serde(default)]
    pub circuit: Size,
    pub qasm: Option<String>,
    pub qasm_file: Option<String>,
    pub algorithm: Option<Algorithm>,
    /// A search whose best number of steps is asked for.
    pub search: Option<Search>,
    /// Whether `qasm` is asked for as `format_qasm` writes it.
    #[serde(default)]
    pub is_formatted: bool,
    /// Whether `qasm`, of OpenQASM 2, is asked for as OpenQASM 3.
    #[serde(default)]
    pub is_converted: bool,
    #[serde(default)]
    pub calls: Vec<Call>,
    /// What is done to a copy of the circuit, which leaves the circuit as it is.
    #[serde(default)]
    pub calls_on_copy: Vec<Call>,
    /// Circuits that are made of the circuit, each by itself.
    #[serde(default)]
    pub combinations: Vec<Combination>,
    /// Values for the parameters of the circuit.
    #[serde(default)]
    pub values: BTreeMap<String, f64>,
    /// Drawings with options of their own.
    #[serde(default)]
    pub drawings: Vec<Drawing>,
    pub run: Option<Run>,
    /// How the circuit is fitted to a device. What it is then is run too, if the circuit is.
    pub fit: Option<Fit>,
    /// What a device measured each bit of the circuit as, by the name of the bit.
    #[serde(default)]
    pub measured: BTreeMap<String, Vec<f64>>,
    /// Counts that are not from a simulation, each with its key.
    #[serde(default)]
    pub counts: Vec<(String, u64)>,
    /// How the counts are drawn.
    #[serde(default)]
    pub histogram: Chart,
    #[serde(default)]
    pub has_state: bool,
    /// Whether the circuit is asked for the expectation value of the observable, with no state.
    #[serde(default)]
    pub has_expectation_value: bool,
    /// Whether the gradient of the observable is asked for, at `values`.
    #[serde(default)]
    pub has_gradient: bool,
    #[serde(default)]
    pub observable: Vec<(String, f64)>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub qubits: usize,
    pub clbits: usize,
}

/// A ready-made circuit, by the name of its function in Rust, and its arguments. A circuit among
/// them is a program, and `num_qubits` is the number a function takes first, whatever it calls it.
/// An ansatz has `entanglement` and `reps`, or neither: they are the wrapper's defaults then.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Algorithm {
    pub name: String,
    #[serde(default)]
    pub num_qubits: usize,
    #[serde(default)]
    pub unitary: String,
    #[serde(default)]
    pub marked_states: Vec<String>,
    #[serde(default)]
    pub oracle: String,
    pub state_preparation: Option<String>,
    pub entanglement: Option<String>,
    pub reps: Option<usize>,
    #[serde(default)]
    pub cost_operator: Vec<(String, f64)>,
    #[serde(default)]
    pub amplitudes: Vec<(f64, f64)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    pub num_solutions: u64,
    pub num_qubits: usize,
}

/// A method of the circuit, by Qiskit's name, and its arguments. `append` applies the gate `name`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub method: String,
    #[serde(default)]
    pub params: Vec<f64>,
    #[serde(default)]
    pub qubits: Vec<usize>,
    #[serde(default)]
    pub clbits: Vec<usize>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub size: usize,
    #[serde(default)]
    pub name: String,
}

/// A circuit made of the circuit by a method, `compose`, `inverse`, `control` or `power`, and its
/// arguments. What `compose` adds is the program `qasm`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combination {
    pub method: String,
    #[serde(default)]
    pub qasm: String,
    #[serde(default)]
    pub qubits: Vec<usize>,
    #[serde(default)]
    pub clbits: Vec<usize>,
    #[serde(default)]
    pub num_ctrl_qubits: usize,
    #[serde(default)]
    pub exponent: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub shots: u64,
    pub seed: u64,
    pub max_qubits: Option<usize>,
    #[serde(default)]
    pub noise: Noise,
}

/// A device, of its parts or from the file `device_config`, seen from `bindings/cases`, and the
/// options that are not left to the library.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fit {
    #[serde(default)]
    pub num_qubits: usize,
    #[serde(default)]
    pub coupling_map: Vec<(usize, usize)>,
    #[serde(default)]
    pub basis_gates: Vec<String>,
    pub device_config: Option<String>,
    pub optimization_level: Option<u8>,
    pub initial_layout: Option<Vec<usize>>,
    pub should_reset_qubits: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Noise {
    pub bit_flip: f64,
    pub phase_flip: f64,
    pub depolarizing: f64,
    pub depolarizing_two_qubit: f64,
    pub readout_0_as_1: f64,
    pub readout_1_as_0: f64,
    pub relaxation: Option<Times>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Times {
    pub t1: f64,
    pub t2: f64,
    pub gate_seconds: f64,
}

/// A drawing of the circuit, as `text`, `svg` or `latex`. An option that is left out is the library's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub output: String,
    /// The most characters or columns, or -1 for no limit.
    pub fold: Option<i32>,
    pub width: Option<f64>,
    pub scale: Option<f64>,
    pub theme: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    pub scale: Option<f64>,
    pub theme: Option<String>,
    #[serde(default)]
    pub should_show_probabilities: bool,
}

pub fn read_cases() -> Vec<Case> {
    let text = fs::read_to_string(get_cases_dir().join("cases.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

pub fn get_cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../bindings/cases")
}
