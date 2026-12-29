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

//! What the tests of the evaluator share: programs evaluated from their text, and what they
//! come to as text that is short to compare.

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use qrace_control_error::Error;
use qrace_sdk_evaluator::{Branch, Evaluation, Gate, Instruction, evaluate};

/// What a program comes to. Panics if it is refused.
pub fn evaluate_text(text: &str) -> Evaluation {
    let program = qrace_control_qasm::parse(text).expect("a program that parses");
    match evaluate(&program) {
        Ok(evaluation) => evaluation,
        Err(error) => panic!("{error}\n{text}"),
    }
}

/// The error a program is refused with. Panics if it is evaluated.
pub fn get_refusal(text: &str) -> Error {
    let program = qrace_control_qasm::parse(text).expect("a program that parses");
    match evaluate(&program) {
        Ok(evaluation) => panic!("evaluated to {:?}\n{text}", list(&evaluation)),
        Err(error) => error,
    }
}

/// What a program does, an instruction a line: `cx 0 1` is a gate with qubit 0 before qubit 1,
/// and `cx o0 1` one whose control is open.
pub fn run(text: &str) -> Vec<String> {
    list(&evaluate_text(text))
}

pub fn list(evaluation: &Evaluation) -> Vec<String> {
    evaluation.instructions.iter().map(describe).collect()
}

pub fn describe(instruction: &Instruction) -> String {
    match instruction {
        Instruction::Gate(gate) => describe_gate(gate),
        Instruction::GlobalPhase { angle } => format!("gphase({angle})"),
        Instruction::Measure {
            qubit,
            clbit: Some(clbit),
        } => format!("measure {qubit} -> {clbit}"),
        Instruction::Measure { qubit, clbit: None } => format!("measure {qubit}"),
        Instruction::Reset { qubit } => format!("reset {qubit}"),
        Instruction::Barrier { qubits } => format!("barrier{}", join(qubits)),
        Instruction::Delay { qubits, seconds } => format!("delay({seconds}){}", join(qubits)),
        Instruction::SetClbit { clbit, value } => format!("set {clbit} = {}", u8::from(*value)),
        Instruction::Branch(branch) => describe_branch(branch),
    }
}

/// `if [0, 1] is 1, 3 { x 0 } else { }`: the bits, and the numbers they make for which it holds.
fn describe_branch(branch: &Branch) -> String {
    let mut numbers = Vec::new();
    for (number, holds) in branch.condition.holds.iter().enumerate() {
        if *holds {
            numbers.push(number.to_string());
        }
    }
    format!(
        "if {:?} is {} {{ {} }} else {{ {} }}",
        branch.condition.clbits,
        numbers.join(", "),
        describe_all(&branch.if_block),
        describe_all(&branch.else_block)
    )
}

fn describe_all(instructions: &[Instruction]) -> String {
    let described: Vec<String> = instructions.iter().map(describe).collect();
    described.join("; ")
}

fn describe_gate(gate: &Gate) -> String {
    let params: Vec<String> = gate.params.iter().map(f64::to_string).collect();
    let angles = if params.is_empty() {
        String::new()
    } else {
        format!("({})", params.join(", "))
    };
    let open_controls: String = gate
        .open_controls
        .iter()
        .map(|qubit| format!(" o{qubit}"))
        .collect();
    format!(
        "{}{angles}{}{open_controls}{}",
        gate.name,
        join(&gate.controls),
        join(&gate.targets)
    )
}

fn join(numbers: &[usize]) -> String {
    numbers.iter().map(|number| format!(" {number}")).collect()
}
