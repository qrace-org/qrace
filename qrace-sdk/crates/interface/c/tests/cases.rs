// This code is part of alqontrol.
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

//! What every wrapper must give for the cases of `bindings/cases/cases.json` is what Rust gives:
//! `expected.json`, beside them.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use alqontrol::{
    DrawOptions, Error, ErrorKind, HistogramOptions, NoiseModel, QuantumCircuit, Register,
    Relaxation, Result, SimulationOptions, SparsePauliOp, SvgOptions, draw, draw_histogram_svg,
    draw_svg, get_expectation_value_of_counts, get_statevector, simulate,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// Set to any value to write what is expected instead of checking it.
const UPDATE_VARIABLE: &str = "ALQONTROL_UPDATE_CASES";
const UPDATE_COMMAND: &str = "ALQONTROL_UPDATE_CASES=1 cargo test -p alqontrol-ffi --test cases";
/// A number is rounded to 12 decimals, as its last digits differ between processors.
const ROUNDING: f64 = 1e12;

/// A circuit, and what is asked of it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    /// The circuit starts with as many qubits and bits, or else as the program `qasm`.
    #[serde(default)]
    circuit: Size,
    qasm: Option<String>,
    calls: Vec<Call>,
    /// Values for the parameters of the circuit.
    #[serde(default)]
    values: BTreeMap<String, f64>,
    /// False for a circuit whose gates depend on what it measures: it has no drawing or size.
    #[serde(default = "get_true")]
    is_drawn: bool,
    run: Option<Run>,
    #[serde(default)]
    has_state: bool,
    #[serde(default)]
    observable: Vec<(String, f64)>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Size {
    qubits: usize,
    clbits: usize,
}

/// A method of the circuit, by Qiskit's name, and its arguments.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    method: String,
    #[serde(default)]
    params: Vec<f64>,
    #[serde(default)]
    qubits: Vec<usize>,
    #[serde(default)]
    clbits: Vec<usize>,
    #[serde(default)]
    unit: String,
    #[serde(default)]
    size: usize,
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    shots: u64,
    seed: u64,
    max_qubits: Option<usize>,
    #[serde(default)]
    noise: Noise,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Noise {
    bit_flip: f64,
    phase_flip: f64,
    depolarizing: f64,
    depolarizing_two_qubit: f64,
    readout_0_as_1: f64,
    readout_1_as_0: f64,
    relaxation: Option<Times>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Times {
    t1: f64,
    t2: f64,
    gate_seconds: f64,
}

#[test]
fn what_is_expected_of_every_wrapper_is_what_rust_gives() {
    let mut expected = Map::new();
    for case in read_cases() {
        let outcome = match get_outcome(&case) {
            Ok(outcome) => outcome,
            Err(error) => Map::from_iter([("error".to_owned(), describe_error(&error))]),
        };
        expected.insert(case.name, Value::Object(outcome));
    }
    let text = format!("{:#}\n", Value::Object(expected));

    let path = get_cases_dir().join("expected.json");
    if env::var_os(UPDATE_VARIABLE).is_some() {
        fs::write(&path, &text).unwrap();
    }
    assert!(
        fs::read_to_string(&path).unwrap_or_default() == text,
        "{} is out of date; run `{UPDATE_COMMAND}`",
        path.display()
    );
}

fn get_true() -> bool {
    true
}

fn read_cases() -> Vec<Case> {
    let text = fs::read_to_string(get_cases_dir().join("cases.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn get_cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../bindings/cases")
}

/// All that is known of a case, by name.
fn get_outcome(case: &Case) -> Result<Map<String, Value>> {
    let mut outcome = Map::new();
    let circuit = get_circuit(case)?;
    describe_circuit(&circuit, &mut outcome);

    let circuit = assign_values(&circuit, case)?;
    if case.is_drawn {
        draw_circuit(&circuit, &mut outcome)?;
    }
    if let Some(run) = &case.run {
        run_circuit(&circuit, run, case, &mut outcome)?;
    }
    if case.has_state {
        describe_state(&circuit, case, &mut outcome)?;
    }
    Ok(outcome)
}

fn get_circuit(case: &Case) -> Result<QuantumCircuit> {
    let mut circuit = match &case.qasm {
        Some(qasm) => QuantumCircuit::from_qasm(qasm)?,
        None => QuantumCircuit::new(case.circuit.qubits, case.circuit.clbits)?,
    };
    for call in &case.calls {
        make_call(&mut circuit, call)?;
    }
    Ok(circuit)
}

fn make_call(circuit: &mut QuantumCircuit, call: &Call) -> Result<()> {
    match call.method.as_str() {
        "add_quantum_register" => circuit.add_quantum_register(call.size, &call.name),
        "add_classical_register" => circuit.add_classical_register(call.size, &call.name),
        "measure" => {
            for (qubit, clbit) in call.qubits.iter().zip(&call.clbits) {
                circuit.measure(*qubit, *clbit)?;
            }
            Ok(())
        }
        "measure_all" => circuit.measure_all(),
        "reset" => circuit.reset(call.qubits[0]),
        "barrier" => circuit.barrier(&call.qubits),
        "delay" => circuit.delay(call.params[0], &call.qubits, &call.unit),
        "u" => circuit.append("U", &call.params, &call.qubits),
        gate => circuit.append(gate, &call.params, &call.qubits),
    }
}

fn describe_circuit(circuit: &QuantumCircuit, outcome: &mut Map<String, Value>) {
    insert(outcome, "qasm", json!(circuit.to_qasm()));
    insert(outcome, "num_qubits", json!(circuit.num_qubits()));
    insert(outcome, "num_clbits", json!(circuit.num_clbits()));
    insert(outcome, "qregs", describe_registers(circuit.qregs()));
    insert(outcome, "cregs", describe_registers(circuit.cregs()));
    insert(outcome, "parameters", json!(circuit.parameters()));
}

fn insert(outcome: &mut Map<String, Value>, name: &str, value: Value) {
    outcome.insert(name.to_owned(), value);
}

/// Each register as its name and its size.
fn describe_registers(registers: &[Register]) -> Value {
    let mut described = Vec::new();
    for register in registers {
        described.push(json!([register.name, register.size]));
    }
    Value::Array(described)
}

fn assign_values(circuit: &QuantumCircuit, case: &Case) -> Result<QuantumCircuit> {
    let mut values = Vec::new();
    for (name, value) in &case.values {
        values.push((name.as_str(), *value));
    }
    circuit.assign_parameters(&values)
}

fn draw_circuit(circuit: &QuantumCircuit, outcome: &mut Map<String, Value>) -> Result<()> {
    let text = draw(circuit, &DrawOptions::default())?;
    let svg = draw_svg(circuit, &SvgOptions::default())?;
    insert(outcome, "text", json!(text));
    insert(outcome, "svg", json!(svg));
    insert(outcome, "depth", json!(circuit.depth()?));
    insert(outcome, "size", json!(circuit.size()?));
    insert(outcome, "count_ops", json!(circuit.count_ops()?));
    Ok(())
}

fn run_circuit(
    circuit: &QuantumCircuit,
    run: &Run,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    let result = simulate(circuit, &get_simulation_options(run))?;
    let histogram = draw_histogram_svg(&result.counts, &HistogramOptions::default());
    insert(outcome, "counts", json!(result.counts));
    insert(outcome, "histogram", json!(histogram));
    if !case.observable.is_empty() {
        let observable = get_observable(case)?;
        let value = get_expectation_value_of_counts(&result.counts, &observable)?;
        insert(outcome, "expectation_value_of_counts", json!(round(value)));
    }
    Ok(())
}

fn get_simulation_options(run: &Run) -> SimulationOptions {
    let mut options = SimulationOptions {
        shots: run.shots,
        seed: Some(run.seed),
        noise: get_noise(&run.noise),
        ..SimulationOptions::default()
    };
    if let Some(max_qubits) = run.max_qubits {
        options.max_qubits = max_qubits;
    }
    options
}

fn get_noise(noise: &Noise) -> NoiseModel {
    let relaxation = noise.relaxation.as_ref().map(|times| Relaxation {
        t1: times.t1,
        t2: times.t2,
        gate_seconds: times.gate_seconds,
    });
    NoiseModel {
        bit_flip: noise.bit_flip,
        phase_flip: noise.phase_flip,
        depolarizing: noise.depolarizing,
        depolarizing_two_qubit: noise.depolarizing_two_qubit,
        relaxation,
        readout_0_as_1: noise.readout_0_as_1,
        readout_1_as_0: noise.readout_1_as_0,
    }
}

fn get_observable(case: &Case) -> Result<SparsePauliOp> {
    let mut terms = Vec::new();
    for (label, coefficient) in &case.observable {
        terms.push((label.as_str(), *coefficient));
    }
    SparsePauliOp::from_list(&terms)
}

fn describe_state(
    circuit: &QuantumCircuit,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    let state = get_statevector(circuit)?;
    let mut amplitudes = Vec::new();
    for amplitude in state.amplitudes() {
        amplitudes.push([round(amplitude.re), round(amplitude.im)]);
    }
    let mut probabilities = Vec::new();
    for probability in state.probabilities() {
        probabilities.push(round(probability));
    }
    insert(outcome, "amplitudes", json!(amplitudes));
    insert(outcome, "probabilities", json!(probabilities));
    if !case.observable.is_empty() {
        let value = state.expectation_value(&get_observable(case)?)?;
        insert(outcome, "expectation_value_of_state", json!(round(value)));
    }
    Ok(())
}

fn round(number: f64) -> f64 {
    let rounded = (number * ROUNDING).round() / ROUNDING;
    // Adding 0 makes 0 of the -0 a small negative number is rounded to.
    rounded + 0.0
}

/// An error as a wrapper gives it: by the C ABI's name of its kind, and 0 for no line.
fn describe_error(error: &Error) -> Value {
    let kind = match error.kind {
        ErrorKind::Unsupported => "UNSUPPORTED",
        ErrorKind::InvalidInput => "INVALID_INPUT",
        _ => "INTERNAL_ERROR",
    };
    let (line, column) = match error.position {
        Some(position) => (position.line, position.column),
        None => (0, 0),
    };
    json!({ "kind": kind, "line": line, "column": column, "message": error.to_string() })
}
