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

//! What a circuit has to be for a ready-made one to be made of it: gates on qubits.

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_sdk_circuit::QuantumCircuit;
use qrace_sdk_evaluator::{Instruction, evaluate_after_another};

/// The gates of a circuit that was given, without the bits it declares. `role` is what the
/// circuit is for, as an error says it: `the oracle`.
///
/// One on no qubit, one with pulses of its own and one that does more than gates are refused.
pub(crate) fn get_gates_alone(circuit: &QuantumCircuit, role: &str) -> Result<QuantumCircuit> {
    if circuit.num_qubits() == 0 {
        return Err(get_refusal(ErrorKind::InvalidInput, role, "is on no qubit"));
    }
    if circuit.has_calibrations() {
        let reason = "has a 'cal' or a 'defcal', whose pulses would be lost";
        return Err(get_refusal(ErrorKind::Unsupported, role, reason));
    }
    let mut evaluation = evaluate_after_another(circuit.get_program())
        .map_err(|error| circuit.place_error(error))?;
    for instruction in &evaluation.instructions {
        if let Some(reason) = get_reason_against(instruction) {
            return Err(get_refusal(ErrorKind::InvalidInput, role, reason));
        }
    }
    evaluation.cregs.clear();
    QuantumCircuit::from_evaluation(&evaluation)
}

/// Why an instruction can be neither undone nor controlled, if it cannot.
fn get_reason_against(instruction: &Instruction) -> Option<&'static str> {
    match instruction {
        Instruction::Gate(_)
        | Instruction::GlobalPhase { .. }
        | Instruction::Barrier { .. }
        | Instruction::Delay { .. } => None,
        Instruction::Measure { .. } => Some("measures a qubit, and has to be of gates only"),
        Instruction::Reset { .. } => Some("resets a qubit, and has to be of gates only"),
        Instruction::SetClbit { .. } => Some("sets a bit, and has to be of gates only"),
        Instruction::Branch(_) => Some("has an 'if' on a bit, and has to be of gates only"),
    }
}

fn get_refusal(kind: ErrorKind, role: &str, reason: &str) -> Error {
    Error::new(kind, format!("{role} {reason}"))
}
