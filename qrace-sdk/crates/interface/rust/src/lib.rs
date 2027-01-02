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

//! Quantum circuits, and what runs them.
//!
//! A [`QuantumCircuit`] is built with Qiskit's methods and is an OpenQASM 3 program underneath.
//! [`draw`] draws it for a terminal, [`draw_svg`] for a page and [`draw_latex`] for a paper,
//! [`simulate`] runs it, with noise if asked, and counts what it measures, and
//! [`draw_histogram_svg`] draws the counts. [`transpile`] fits it to a device, and a [`Provider`]
//! sends it to one.
//!
//! The rest of qrace is in modules that a feature of the same name adds: `control`, `twin` and
//! `tuner`.
//!
//! ```
//! use qrace::{QuantumCircuit, SimulationOptions, simulate};
//!
//! let mut circuit = QuantumCircuit::new(2, 0)?;
//! circuit.h(0)?;
//! circuit.cx(0, 1)?;
//! circuit.measure_all()?;
//!
//! let result = simulate(&circuit, &SimulationOptions::default())?;
//!
//! assert_eq!(result.counts.values().sum::<u64>(), 1024);
//! assert!(result.counts.keys().all(|bits| bits == "00" || bits == "11"));
//! # Ok::<(), qrace::Error>(())
//! ```

mod algorithms;
mod circuit;
mod diagram;
pub mod evaluator;
mod observables;
#[cfg(not(target_family = "wasm"))]
mod remote;
mod simulator;
mod transpiler;

use std::collections::BTreeMap;

pub use algorithms::{
    Entanglement, adder, efficient_su2, grover_operator, grover_oracle, multiplier,
    optimal_num_iterations, phase_estimation, prepare_state, qaoa_ansatz, qft, real_amplitudes,
};
pub use circuit::{QuantumCircuit, convert_qasm2, format_qasm};
pub use diagram::{
    DrawOptions, HistogramOptions, LatexOptions, SvgOptions, Theme, draw_histogram_of_runs_svg,
    draw_histogram_svg,
};
pub use evaluator::Register;
pub use num_complex::Complex64;
pub use observables::{SparsePauliOp, get_expectation_value_of_counts};
#[cfg(feature = "control")]
pub use qrace_control as control;
pub use qrace_control::{Error, ErrorKind, Position, Result};
#[cfg(feature = "tuner")]
pub use qrace_tuner as tuner;
#[cfg(feature = "twin")]
pub use qrace_twin as twin;
#[cfg(not(target_family = "wasm"))]
pub use remote::{
    Backend, Booking, BookingRules, Job, JobData, JobResult, JobStatus, MeasLevel, MeasReturnType,
    Measurement, Project, Provider, Request, RequestStatus, RunOptions,
};
pub use simulator::{
    Counts, LocalNoise, NoiseModel, Relaxation, SimulationOptions, SimulationResult, Statevector,
};
pub use transpiler::{FittedCircuit, MAX_TARGET_QUBITS, Target, TranspileOptions, transpile};

// for by grace you have been saved through faith, and that not of yourselves; it is the gift of
// God (Ephesians 2:8)

/// The programs in Rust of these pages, which run as tests do.
#[cfg(doctest)]
mod pages {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../../../../docs/src/getting-started.md")]
    struct GettingStarted;
    #[doc = include_str!("../../../../docs/src/tutorial.md")]
    struct Tutorial;
}

/// A circuit as text for a terminal, drawn as Qiskit draws one: a line a qubit, a double line a
/// register of bits.
///
/// What a loop or a gate definition of the program does is drawn gate by gate, and an `if` on
/// what is measured with both its sides, one after the other.
pub fn draw(circuit: &QuantumCircuit, options: &DrawOptions) -> Result<String> {
    let evaluation = circuit.evaluate()?;
    Ok(diagram::draw(&evaluation, options))
}

/// A circuit as the text of an SVG file, for a page: one `<svg>` element that needs no other
/// file, with in each column what [`draw`] has in it.
pub fn draw_svg(circuit: &QuantumCircuit, options: &SvgOptions) -> Result<String> {
    let evaluation = circuit.evaluate()?;
    Ok(diagram::draw_svg(&evaluation, options))
}

/// A circuit as the text of a LaTeX file, for a paper, with in each column what [`draw`] has in
/// it. It uses the package quantikz, of version 1 or later.
pub fn draw_latex(circuit: &QuantumCircuit, options: &LatexOptions) -> Result<String> {
    let evaluation = circuit.evaluate()?;
    Ok(diagram::draw_latex(&evaluation, options))
}

/// Runs a circuit `shots` times, with the noise of the options if they have any, and counts
/// what its bits were at the end of each. A circuit whose gates depend on what it measures is
/// run anew for every shot.
///
/// A key of the counts has a character a bit, the first bit last: a circuit that flips qubit 0
/// of two and measures both counts `01`.
pub fn simulate(circuit: &QuantumCircuit, options: &SimulationOptions) -> Result<SimulationResult> {
    simulator::simulate(circuit.get_program(), options).map_err(|error| circuit.place_error(error))
}

/// Counts what the bits of a circuit were at the end of each shot, where it ran somewhere else
/// than in [`simulate`], as on hardware through qrace-control.
///
/// `measured` has under the name of a bit, `c[0]`, a 0 or a 1 for every measurement into it,
/// shot by shot. The keys of the counts are those of [`simulate`].
pub fn get_counts_of_shots(
    circuit: &QuantumCircuit,
    measured: &BTreeMap<String, Vec<f64>>,
) -> Result<Counts> {
    let evaluation = circuit.evaluate()?;
    simulator::get_counts_of_shots(&evaluation, measured)
}

/// The state a circuit leaves, with exact gates: its amplitudes, how likely each value of the
/// qubits is, and what an operator is expected to measure of it.
///
/// It is for a circuit that neither measures nor resets a qubit it has used.
pub fn get_statevector(circuit: &QuantumCircuit) -> Result<Statevector> {
    simulator::get_statevector(circuit.get_program()).map_err(|error| circuit.place_error(error))
}

/// The state that the gates of a circuit leave of another state, on as many qubits.
///
/// The circuit neither measures nor resets a qubit.
pub fn evolve_statevector(state: &Statevector, circuit: &QuantumCircuit) -> Result<Statevector> {
    let evolved = state.evolve(circuit.get_program());
    evolved.map_err(|error| circuit.place_error(error))
}

/// What an operator is expected to measure of the state a circuit leaves: its mean over many
/// shots, exactly.
///
/// The circuit is one that [`get_statevector`] takes, or one of Clifford gates alone, as `h`, `s`
/// and `cx` are, on up to 10,000 qubits.
pub fn get_expectation_value(circuit: &QuantumCircuit, operator: &SparsePauliOp) -> Result<f64> {
    simulator::get_expectation_value(circuit.get_program(), operator)
        .map_err(|error| circuit.place_error(error))
}

/// What an operator is expected to measure of the state that a circuit leaves on the noisy qubits of
/// the options: the mean of what each of their shots leaves.
///
/// It is as close as the shots are many: four times the shots halve what it is off by. The circuit
/// may measure and reset as it goes, and what it leaves is then the state after that.
pub fn estimate_expectation_value(
    circuit: &QuantumCircuit,
    operator: &SparsePauliOp,
    options: &SimulationOptions,
) -> Result<f64> {
    simulator::estimate_expectation_value(circuit.get_program(), operator, options)
        .map_err(|error| circuit.place_error(error))
}

/// How fast the value of `operator` that a circuit is expected to measure grows with each of its
/// parameters, where they have `values`: a number a parameter, in the order of
/// `circuit.parameters()`.
///
/// The circuit is run once forward and once back, whatever the number of its parameters. It is
/// one that [`get_statevector`] takes, whose gates change smoothly with its parameters.
pub fn get_gradient(
    circuit: &QuantumCircuit,
    values: &[(&str, f64)],
    operator: &SparsePauliOp,
) -> Result<Vec<f64>> {
    simulator::get_gradient(circuit.get_program(), values, operator)
        .map_err(|error| circuit.place_error(error))
}
