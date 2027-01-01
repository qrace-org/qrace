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

//! What every wrapper must give for the cases of `bindings/cases/cases.json` is what Rust gives:
//! `expected.json`, beside them.

mod case;

use std::env;
use std::fs;
use std::iter::zip;

use qrace::{
    Complex64, Counts, DrawOptions, Entanglement, Error, ErrorKind, HistogramOptions, LatexOptions,
    NoiseModel, QuantumCircuit, Register, Relaxation, Result, SimulationOptions, SparsePauliOp,
    SvgOptions, Target, Theme, TranspileOptions, adder, convert_qasm2, draw, draw_histogram_svg,
    draw_latex, draw_svg, efficient_su2, format_qasm, get_counts_of_shots, get_expectation_value,
    get_expectation_value_of_counts, get_gradient, get_statevector, grover_operator, grover_oracle,
    multiplier, optimal_num_iterations, phase_estimation, prepare_state, qaoa_ansatz, qft,
    real_amplitudes, simulate, transpile,
};
use serde_json::{Map, Value, json};

use case::{
    Algorithm, Call, Case, Chart, Combination, Drawing, Fit, Noise, Run, get_cases_dir, read_cases,
};

/// Set to any value to write what is expected instead of checking it.
const UPDATE_VARIABLE: &str = "QRACE_UPDATE_CASES";
const UPDATE_COMMAND: &str = "QRACE_UPDATE_CASES=1 cargo test -p qrace-ffi --test cases";
/// How far apart two numbers may be that are the same, as their last digits differ between
/// processors. Every wrapper compares with it too.
const TOLERANCE: f64 = 1e-9;
/// How many layers an ansatz for VQE has in every wrapper unless told otherwise, and one for QAOA.
const DEFAULT_REPS: usize = 3;
const DEFAULT_QAOA_REPS: usize = 1;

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
    let expected = Value::Object(expected);

    let path = get_cases_dir().join("expected.json");
    let text = fs::read_to_string(&path).unwrap_or_default();
    let is_up_to_date = is_same(&serde_json::from_str(&text).unwrap_or_default(), &expected);
    if !is_up_to_date && env::var_os(UPDATE_VARIABLE).is_some() {
        fs::write(&path, format!("{expected:#}\n")).unwrap();
        return;
    }
    assert!(
        is_up_to_date,
        "{} is out of date; run `{UPDATE_COMMAND}`",
        path.display()
    );
}

/// Whether two values are the same, but for the last digits of their numbers.
fn is_same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => {
            let distance = left.as_f64().unwrap() - right.as_f64().unwrap();
            distance.abs() <= TOLERANCE
        }
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len() && zip(left, right).all(|(left, right)| is_same(left, right))
        }
        (Value::Object(left), Value::Object(right)) => {
            left.keys().eq(right.keys())
                && zip(left.values(), right.values()).all(|(left, right)| is_same(left, right))
        }
        _ => left == right,
    }
}

/// All that is known of a case, by name.
fn get_outcome(case: &Case) -> Result<Map<String, Value>> {
    let mut outcome = Map::new();
    write_programs(case, &mut outcome)?;
    if !case.counts.is_empty() {
        let counts = case.counts.iter().cloned().collect();
        describe_counts(&counts, case, &mut outcome)?;
        return Ok(outcome);
    }

    if let Some(search) = &case.search {
        let steps = optimal_num_iterations(search.num_solutions, search.num_qubits)?;
        insert(&mut outcome, "optimal_num_iterations", json!(steps));
    }
    let circuit = get_circuit(case)?;
    change_copy(&circuit, case, &mut outcome)?;
    combine_circuit(&circuit, case, &mut outcome)?;
    describe_circuit(&circuit, &mut outcome);
    if case.has_gradient {
        let observable = get_observable(&case.observable)?;
        let gradient = get_gradient(&circuit, &list_values(case), &observable)?;
        insert(&mut outcome, "gradient", json!(gradient));
    }

    let circuit = circuit.assign_parameters(&list_values(case))?;
    draw_circuit(&circuit, case, &mut outcome)?;
    measure_size(&circuit, &mut outcome)?;
    if let Some(run) = &case.run {
        run_circuit(&circuit, run, case, &mut outcome)?;
    }
    if case.has_state {
        describe_state(&circuit, case, &mut outcome)?;
    }
    if case.has_expectation_value {
        let value = get_expectation_value(&circuit, &get_observable(&case.observable)?)?;
        insert(&mut outcome, "expectation_value", json!(value));
    }
    if !case.measured.is_empty() {
        let counts = get_counts_of_shots(&circuit, &case.measured)?;
        insert(&mut outcome, "counts_of_shots", list_entries(counts));
    }
    if let Some(fit) = &case.fit {
        insert(&mut outcome, "fitted", fit_circuit(&circuit, fit, case)?);
    }
    Ok(outcome)
}

/// The program of the case, formatted and as OpenQASM 3, if it is asked for so.
fn write_programs(case: &Case, outcome: &mut Map<String, Value>) -> Result<()> {
    let qasm = case.qasm.as_deref().unwrap_or_default();
    if case.is_formatted {
        insert(outcome, "formatted", json!(format_qasm(qasm)?));
    }
    if case.is_converted {
        insert(outcome, "converted", json!(convert_qasm2(qasm)?));
    }
    Ok(())
}

fn get_circuit(case: &Case) -> Result<QuantumCircuit> {
    let mut circuit = if let Some(qasm) = &case.qasm {
        QuantumCircuit::from_qasm(qasm)?
    } else if let Some(name) = &case.qasm_file {
        QuantumCircuit::from_qasm_file(&get_cases_dir().join(name))?
    } else if let Some(algorithm) = &case.algorithm {
        make_algorithm(algorithm)?
    } else {
        QuantumCircuit::new(case.circuit.qubits, case.circuit.clbits)?
    };
    for call in &case.calls {
        make_call(&mut circuit, call)?;
    }
    Ok(circuit)
}

fn make_algorithm(algorithm: &Algorithm) -> Result<QuantumCircuit> {
    let num_qubits = algorithm.num_qubits;
    let entanglement = get_entanglement(algorithm.entanglement.as_deref());
    let reps = algorithm.reps.unwrap_or(DEFAULT_REPS);
    match algorithm.name.as_str() {
        "qft" => qft(num_qubits),
        "phase_estimation" => {
            phase_estimation(num_qubits, &QuantumCircuit::from_qasm(&algorithm.unitary)?)
        }
        "grover_oracle" => {
            let states: Vec<&str> = algorithm.marked_states.iter().map(String::as_str).collect();
            grover_oracle(&states)
        }
        "grover_operator" => {
            let oracle = QuantumCircuit::from_qasm(&algorithm.oracle)?;
            let start = match &algorithm.state_preparation {
                Some(qasm) => Some(QuantumCircuit::from_qasm(qasm)?),
                None => None,
            };
            grover_operator(&oracle, start.as_ref())
        }
        "real_amplitudes" => real_amplitudes(num_qubits, entanglement, reps),
        "efficient_su2" => efficient_su2(num_qubits, entanglement, reps),
        "qaoa_ansatz" => {
            let cost = get_observable(&algorithm.cost_operator)?;
            qaoa_ansatz(&cost, algorithm.reps.unwrap_or(DEFAULT_QAOA_REPS))
        }
        "adder" => adder(num_qubits),
        "multiplier" => multiplier(num_qubits),
        "prepare_state" => {
            let mut amplitudes = Vec::new();
            for (re, im) in &algorithm.amplitudes {
                amplitudes.push(Complex64::new(*re, *im));
            }
            prepare_state(&amplitudes)
        }
        name => panic!("there is no ready-made circuit '{name}'"),
    }
}

fn get_entanglement(name: Option<&str>) -> Entanglement {
    match name {
        Some("linear") => Entanglement::Linear,
        Some("circular") => Entanglement::Circular,
        Some("full") => Entanglement::Full,
        _ => Entanglement::ReverseLinear,
    }
}

fn make_call(circuit: &mut QuantumCircuit, call: &Call) -> Result<()> {
    match call.method.as_str() {
        "add_quantum_register" => circuit.add_quantum_register(call.size, &call.name),
        "add_classical_register" => circuit.add_classical_register(call.size, &call.name),
        "measure" => measure(circuit, &call.qubits, &call.clbits),
        "measure_all" => circuit.measure_all(),
        "reset" => circuit.reset(call.qubits[0]),
        "barrier" => circuit.barrier(&call.qubits),
        "delay" => circuit.delay(call.params[0], &call.qubits, &call.unit),
        "append" => circuit.append(&call.name, &call.params, &call.qubits),
        "u" => circuit.append("U", &call.params, &call.qubits),
        gate => circuit.append(gate, &call.params, &call.qubits),
    }
}

/// Measures each qubit into the bit at its place, as a wrapper does: Rust's `measure` takes one.
fn measure(circuit: &mut QuantumCircuit, qubits: &[usize], clbits: &[usize]) -> Result<()> {
    let (qubit_count, clbit_count) = (qubits.len(), clbits.len());
    if qubit_count != clbit_count {
        let message = format!("{qubit_count} qubits cannot be measured into {clbit_count} bits");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    for (qubit, clbit) in zip(qubits, clbits) {
        circuit.measure(*qubit, *clbit)?;
    }
    Ok(())
}

fn change_copy(
    circuit: &QuantumCircuit,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    if case.calls_on_copy.is_empty() {
        return Ok(());
    }
    let mut copy = circuit.clone();
    for call in &case.calls_on_copy {
        make_call(&mut copy, call)?;
    }
    insert(outcome, "qasm_of_copy", json!(copy.to_qasm()));
    Ok(())
}

fn combine_circuit(
    circuit: &QuantumCircuit,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    if case.combinations.is_empty() {
        return Ok(());
    }
    let mut programs = Vec::new();
    for combination in &case.combinations {
        programs.push(combine(circuit, combination)?.to_qasm());
    }
    insert(outcome, "combinations", json!(programs));
    Ok(())
}

fn combine(circuit: &QuantumCircuit, combination: &Combination) -> Result<QuantumCircuit> {
    match combination.method.as_str() {
        "compose" => {
            let other = QuantumCircuit::from_qasm(&combination.qasm)?;
            circuit.compose(&other, &combination.qubits, &combination.clbits)
        }
        "inverse" => circuit.inverse(),
        "control" => circuit.control(combination.num_ctrl_qubits),
        "power" => circuit.power(combination.exponent),
        method => panic!("no method '{method}' makes a circuit of another"),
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

fn list_values(case: &Case) -> Vec<(&str, f64)> {
    let mut values = Vec::new();
    for (name, value) in &case.values {
        values.push((name.as_str(), *value));
    }
    values
}

fn draw_circuit(
    circuit: &QuantumCircuit,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    let text = draw(circuit, &DrawOptions::default())?;
    let svg = draw_svg(circuit, &SvgOptions::default())?;
    insert(outcome, "text", json!(text));
    insert(outcome, "svg", json!(svg));
    let latex = draw_latex(circuit, &LatexOptions::default())?;
    insert(outcome, "latex", json!(latex));
    let mut drawings = Vec::new();
    for drawing in &case.drawings {
        drawings.push(draw_with_options(circuit, drawing)?);
    }
    insert(outcome, "drawings", json!(drawings));
    Ok(())
}

fn measure_size(circuit: &QuantumCircuit, outcome: &mut Map<String, Value>) -> Result<()> {
    insert(outcome, "depth", json!(circuit.depth()?));
    insert(outcome, "size", json!(circuit.size()?));
    insert(outcome, "count_ops", list_entries(circuit.count_ops()?));
    Ok(())
}

/// Entries as a list, each as its key and its value, so that their order is compared too.
fn list_entries<T: Into<Value>>(entries: impl IntoIterator<Item = (String, T)>) -> Value {
    let mut list = Vec::new();
    for (key, value) in entries {
        list.push(json!([key, value.into()]));
    }
    Value::Array(list)
}

fn draw_with_options(circuit: &QuantumCircuit, drawing: &Drawing) -> Result<String> {
    match drawing.output.as_str() {
        "text" => {
            let mut options = DrawOptions::default();
            if let Some(fold) = drawing.fold {
                options.fold = get_fold(fold);
            }
            draw(circuit, &options)
        }
        "svg" => {
            let mut options = SvgOptions::default();
            if let Some(fold) = drawing.fold {
                options.fold = get_fold(fold);
            }
            options.width = drawing.width;
            options.scale = drawing.scale.unwrap_or(options.scale);
            options.theme = get_theme(drawing.theme.as_deref());
            draw_svg(circuit, &options)
        }
        "latex" => {
            let mut options = LatexOptions::default();
            if let Some(fold) = drawing.fold {
                options.fold = get_fold(fold);
            }
            draw_latex(circuit, &options)
        }
        output => panic!("a circuit is not drawn as '{output}'"),
    }
}

/// A fold as Rust has it: `None` for -1.
fn get_fold(fold: i32) -> Option<usize> {
    usize::try_from(fold).ok()
}

fn get_theme(name: Option<&str>) -> Theme {
    match name {
        Some("dark") => Theme::Dark,
        _ => Theme::Light,
    }
}

fn run_circuit(
    circuit: &QuantumCircuit,
    run: &Run,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    let result = simulate(circuit, &get_simulation_options(run))?;
    insert(outcome, "shots", json!(result.shots));
    insert(outcome, "seed", json!(result.seed));
    describe_counts(&result.counts, case, outcome)
}

fn describe_counts(counts: &Counts, case: &Case, outcome: &mut Map<String, Value>) -> Result<()> {
    let histogram = draw_histogram_svg(counts, &get_histogram_options(&case.histogram));
    insert(outcome, "counts", list_entries(counts.clone()));
    insert(outcome, "histogram", json!(histogram));
    if !case.observable.is_empty() {
        let observable = get_observable(&case.observable)?;
        describe_observable(&observable, outcome);
        let value = get_expectation_value_of_counts(counts, &observable)?;
        insert(outcome, "expectation_value_of_counts", json!(value));
    }
    Ok(())
}

fn get_histogram_options(chart: &Chart) -> HistogramOptions {
    let mut options = HistogramOptions::default();
    options.scale = chart.scale.unwrap_or(options.scale);
    options.theme = get_theme(chart.theme.as_deref());
    options.should_show_probabilities = chart.should_show_probabilities;
    options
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
        ..NoiseModel::default()
    }
}

fn get_observable(terms: &[(String, f64)]) -> Result<SparsePauliOp> {
    let mut list = Vec::new();
    for (label, coefficient) in terms {
        list.push((label.as_str(), *coefficient));
    }
    SparsePauliOp::from_list(&list)
}

fn describe_observable(observable: &SparsePauliOp, outcome: &mut Map<String, Value>) {
    insert(outcome, "observable", list_entries(observable.to_list()));
    let num_qubits = observable.num_qubits();
    insert(outcome, "num_qubits_of_observable", json!(num_qubits));
}

fn describe_state(
    circuit: &QuantumCircuit,
    case: &Case,
    outcome: &mut Map<String, Value>,
) -> Result<()> {
    let state = get_statevector(circuit)?;
    let mut amplitudes = Vec::new();
    for amplitude in state.amplitudes() {
        amplitudes.push([amplitude.re, amplitude.im]);
    }
    insert(outcome, "amplitudes", json!(amplitudes));
    insert(outcome, "probabilities", json!(state.probabilities()));
    let probabilities_dict = list_entries(state.probabilities_dict());
    insert(outcome, "probabilities_dict", probabilities_dict);
    if !case.observable.is_empty() {
        let observable = get_observable(&case.observable)?;
        describe_observable(&observable, outcome);
        let value = state.expectation_value(&observable)?;
        insert(outcome, "expectation_value_of_state", json!(value));
    }
    Ok(())
}

/// What a circuit is once it is fitted. Its program is not in it: the last digits of its angles
/// differ between processors.
fn fit_circuit(circuit: &QuantumCircuit, fit: &Fit, case: &Case) -> Result<Value> {
    let target = get_target(fit)?;
    let fitted = transpile(circuit, &target, &get_transpile_options(fit))?;
    let mut outcome = Map::new();
    insert(&mut outcome, "qubits", json!(target.qubits));
    insert(&mut outcome, "coupling_map", json!(target.coupling_map));
    insert(&mut outcome, "initial_layout", json!(fitted.initial_layout));
    insert(&mut outcome, "final_layout", json!(fitted.final_layout));
    measure_size(&fitted.circuit, &mut outcome)?;
    if let Some(run) = &case.run {
        run_circuit(&fitted.circuit, run, case, &mut outcome)?;
    }
    Ok(Value::Object(outcome))
}

fn get_target(fit: &Fit) -> Result<Target> {
    if let Some(name) = &fit.device_config {
        return Target::from_device_config(
            &fs::read_to_string(get_cases_dir().join(name)).unwrap(),
        );
    }
    let basis_gates: Vec<&str> = fit.basis_gates.iter().map(String::as_str).collect();
    Ok(Target::new(fit.num_qubits, &fit.coupling_map, &basis_gates))
}

fn get_transpile_options(fit: &Fit) -> TranspileOptions {
    let default = TranspileOptions::default();
    TranspileOptions {
        optimization_level: fit.optimization_level.unwrap_or(default.optimization_level),
        initial_layout: fit.initial_layout.clone(),
        should_reset_qubits: (fit.should_reset_qubits).unwrap_or(default.should_reset_qubits),
    }
}

/// An error as a wrapper gives it: by its kind in words, and 0 for no line.
fn describe_error(error: &Error) -> Value {
    let kind = match error.kind {
        ErrorKind::Unsupported => "unsupported",
        ErrorKind::InvalidInput => "invalid input",
        _ => "internal error",
    };
    let (line, column) = match error.position {
        Some(position) => (position.line, position.column),
        None => (0, 0),
    };
    json!({ "kind": kind, "line": line, "column": column, "message": error.to_string() })
}
