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

//! What each command does: it reads a program, and gives the text to print.

mod component;
mod format;
mod help;

use std::io::Read;
use std::path::Path;

use qrace_sdk::{
    DrawOptions, Error, HistogramOptions, LatexOptions, NoiseModel, QuantumCircuit, Relaxation,
    SimulationOptions, SvgOptions, Target, TranspileOptions, draw_histogram_svg,
};

use crate::arguments::{Command, DrawArguments, NoiseArguments, RunArguments, TranspileArguments};
use crate::histogram::get_histogram;
use crate::json::get_json;
use crate::values::Input;

/// The name that stands for what is piped in, in place of a file.
const PIPED_IN: &str = "-";
/// What an error calls it.
const PIPED_IN_NAME: &str = "<stdin>";

/// Runs a command. The error is what to tell the user, with the file and the place in it.
pub(crate) fn run(command: &Command) -> Result<String, String> {
    match command {
        Command::Draw(arguments) => draw(arguments),
        Command::Run(arguments) => simulate(arguments),
        Command::Transpile(arguments) => transpile(arguments),
        Command::Fmt(arguments) => format::format(arguments),
        Command::Help { name } => help::get_help(name.as_deref()),
        Command::Completions { shell } => Ok(help::get_completions(*shell)),
        Command::Manual { folder } => help::write_manual(folder),
        Command::Component(words) => component::start(words),
    }
}

fn draw(arguments: &DrawArguments) -> Result<String, String> {
    let circuit = read_circuit(&arguments.file, &arguments.inputs)?;
    let drawing = if arguments.svg {
        qrace_sdk::draw_svg(&circuit, &get_svg_options(arguments))
    } else if arguments.latex {
        qrace_sdk::draw_latex(&circuit, &get_latex_options(arguments))
    } else {
        qrace_sdk::draw(&circuit, &get_draw_options(arguments))
    };
    drawing.map_err(|error| describe(&arguments.file, &error))
}

fn simulate(arguments: &RunArguments) -> Result<String, String> {
    let circuit = read_circuit(&arguments.file, &arguments.inputs)?;
    let options = get_simulation_options(arguments);
    let result = qrace_sdk::simulate(&circuit, &options)
        .map_err(|error| describe(&arguments.file, &error))?;
    if arguments.json {
        return Ok(get_json(&result));
    }
    if arguments.svg {
        return Ok(draw_histogram_svg(
            &result.counts,
            &HistogramOptions::default(),
        ));
    }
    let heading = format!("{} shots, seed {}\n", result.shots, result.seed);
    Ok(heading + &get_histogram(&result.counts))
}

fn transpile(arguments: &TranspileArguments) -> Result<String, String> {
    let device = std::fs::read_to_string(&arguments.device)
        .map_err(|error| format!("{} cannot be read: {error}", arguments.device))?;
    let target =
        Target::from_device_config(&device).map_err(|error| describe(&arguments.device, &error))?;
    let circuit = read_circuit(&arguments.file, &arguments.inputs)?;
    let options = TranspileOptions {
        optimization_level: arguments.optimization_level,
        should_reset_qubits: !arguments.no_reset,
        ..TranspileOptions::default()
    };
    let fitted = qrace_sdk::transpile(&circuit, &target, &options)
        .map_err(|error| describe(&arguments.file, &error))?;
    Ok(fitted.circuit.to_qasm())
}

/// The circuit of a file, with the inputs of its program given the values of `--input`.
fn read_circuit(file: &str, inputs: &[Input]) -> Result<QuantumCircuit, String> {
    // Read here first, so that a file that cannot be read is said so as this command says it.
    let text = read_text(file)?;
    let circuit = if file == PIPED_IN {
        QuantumCircuit::from_qasm(&text)
    } else {
        QuantumCircuit::from_qasm_file(Path::new(file))
    };
    let circuit = circuit.map_err(|error| describe(file, &error))?;
    let mut values = Vec::with_capacity(inputs.len());
    for input in inputs {
        values.push((input.name.as_str(), input.value));
    }
    circuit
        .assign_parameters(&values)
        .map_err(|error| describe(file, &error))
}

fn read_text(file: &str) -> Result<String, String> {
    if file != PIPED_IN {
        return std::fs::read_to_string(file)
            .map_err(|error| format!("{file} cannot be read: {error}"));
    }
    let mut text = String::new();
    match std::io::stdin().read_to_string(&mut text) {
        Ok(_) => Ok(text),
        Err(error) => Err(format!("{PIPED_IN_NAME} cannot be read: {error}")),
    }
}

/// An error as compilers write one, `file:line:column: message`, which an editor can open.
fn describe(file: &str, error: &Error) -> String {
    let file = if file == PIPED_IN {
        PIPED_IN_NAME
    } else {
        file
    };
    match error.position {
        Some(position) => format!(
            "{file}:{}:{}: {}",
            position.line, position.column, error.message
        ),
        None => format!("{file}: {}", error.message),
    }
}

/// The options of a text drawing.
fn get_draw_options(arguments: &DrawArguments) -> DrawOptions {
    let default = DrawOptions::default();
    DrawOptions {
        fold: get_fold(arguments, default.fold),
    }
}

/// The options of an SVG drawing.
fn get_svg_options(arguments: &DrawArguments) -> SvgOptions {
    let default = SvgOptions::default();
    let fold = get_fold(arguments, default.fold);
    SvgOptions { fold, ..default }
}

/// The options of a LaTeX drawing.
fn get_latex_options(arguments: &DrawArguments) -> LatexOptions {
    let default = LatexOptions::default();
    LatexOptions {
        fold: get_fold(arguments, default.fold),
    }
}

/// Where a drawing folds: at what is asked for, at what is usual for it, or not at all.
fn get_fold(arguments: &DrawArguments, usual: Option<usize>) -> Option<usize> {
    if arguments.no_fold {
        None
    } else {
        arguments.fold.or(usual)
    }
}

fn get_simulation_options(arguments: &RunArguments) -> SimulationOptions {
    SimulationOptions {
        shots: arguments.shots,
        seed: arguments.seed,
        max_qubits: arguments.max_qubits,
        noise: get_noise(&arguments.noise),
    }
}

fn get_noise(arguments: &NoiseArguments) -> NoiseModel {
    // The command takes T1 and T2 together or neither, so both are here or none is.
    let relaxation = match (arguments.t1, arguments.t2) {
        (Some(t1), Some(t2)) => Some(Relaxation {
            t1,
            t2,
            gate_seconds: arguments.gate_seconds,
        }),
        _ => None,
    };
    NoiseModel {
        bit_flip: arguments.bit_flip,
        phase_flip: arguments.phase_flip,
        depolarizing: arguments.depolarizing,
        depolarizing_two_qubit: arguments.depolarizing_two_qubit,
        depolarizing_pair: arguments.depolarizing_pair,
        relaxation,
        readout_0_as_1: arguments.readout_error,
        readout_1_as_0: arguments.readout_error,
        local: Vec::new(),
    }
}
