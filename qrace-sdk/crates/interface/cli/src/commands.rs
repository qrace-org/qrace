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

//! What each command does: it reads a program, and gives the text to print.

use std::io::Read;
use std::path::Path;

use alqontrol::{DrawOptions, Error, QuantumCircuit, SimulationOptions};

use crate::arguments::Command;
use crate::histogram::get_histogram;

/// The name that stands for what is piped in, in place of a file.
const PIPED_IN: &str = "-";
/// What is between the name of an input and its value: `theta=0.5`.
const INPUT_SEPARATOR: char = '=';
/// What an error calls it.
const PIPED_IN_NAME: &str = "<stdin>";

/// Runs a command. The error is what to tell the user, with the file and the place in it.
pub(crate) fn run(command: &Command) -> Result<String, String> {
    match command {
        Command::Draw {
            file,
            fold,
            no_fold,
            inputs,
        } => {
            let fold = if *no_fold { None } else { Some(*fold) };
            draw(file, inputs, &DrawOptions { fold })
        }
        Command::Run {
            file,
            shots,
            seed,
            max_qubits,
            inputs,
        } => {
            let options = SimulationOptions {
                shots: *shots,
                seed: *seed,
                max_qubits: *max_qubits,
                ..SimulationOptions::default()
            };
            simulate(file, inputs, &options)
        }
        Command::Fmt { file } => format(file),
    }
}

fn draw(file: &str, inputs: &[String], options: &DrawOptions) -> Result<String, String> {
    let circuit = read_circuit(file, inputs)?;
    alqontrol::draw(&circuit, options).map_err(|error| describe(file, &error))
}

fn simulate(file: &str, inputs: &[String], options: &SimulationOptions) -> Result<String, String> {
    let circuit = read_circuit(file, inputs)?;
    let result = alqontrol::simulate(&circuit, options).map_err(|error| describe(file, &error))?;
    let heading = format!("{} shots, seed {}\n", result.shots, result.seed);
    Ok(heading + &get_histogram(&result.counts))
}

fn format(file: &str) -> Result<String, String> {
    let text = read_text(file)?;
    alqontrol::format_qasm(&text).map_err(|error| describe(file, &error))
}

/// The circuit of a file, with the inputs of its program given the values of `--input`.
fn read_circuit(file: &str, inputs: &[String]) -> Result<QuantumCircuit, String> {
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
        values.push(split_input(input)?);
    }
    circuit
        .assign_parameters(&values)
        .map_err(|error| describe(file, &error))
}

/// The name and the value of `name=value`.
fn split_input(input: &str) -> Result<(&str, f64), String> {
    let wanted = format!("--input takes a name and a number, as theta=0.5, and not '{input}'");
    let Some((name, value)) = input.split_once(INPUT_SEPARATOR) else {
        return Err(wanted);
    };
    match value.trim().parse() {
        Ok(number) => Ok((name.trim(), number)),
        Err(_) => Err(wanted),
    }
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
