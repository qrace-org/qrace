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

//! What a program comes to, written as a program again: one statement or two an instruction.

use qrace_control::Result;
use qrace_control::gates::one_qubit::{get_rotations, is_close};
use qrace_control::qasm::ast::{Operand, Statement, TimeUnit};

use crate::circuit::conditions::write_condition;
use crate::circuit::quantum_circuit::{get_operand, get_operands};
use crate::circuit::syntax::{self, Controls};
use crate::evaluator::{
    Evaluation, Gate, Instruction, Matrix, Operation, Register, get_operation, get_standard_gate,
};

/// How a hardware qubit's name starts: `$0`. A program uses one without declaring it.
pub(crate) const HARDWARE_QUBIT: char = '$';
const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// How close to a whole number of nanoseconds a delay is one.
const WHOLE_NANOSECONDS: f64 = 1e-6;
/// The smallest phase, in radians, that is written.
const SMALLEST_PHASE: f64 = 1e-12;

/// The declarations of an evaluation's registers.
pub(crate) fn get_declarations(evaluation: &Evaluation) -> Vec<Statement> {
    let mut statements = Vec::new();
    for register in &evaluation.qregs {
        if !register.name.starts_with(HARDWARE_QUBIT) {
            statements.push(syntax::get_qubit_declaration(register));
        }
    }
    for register in &evaluation.cregs {
        statements.push(syntax::get_bit_declaration(register));
    }
    statements
}

/// The statements that do what an instruction does.
pub(crate) fn get_statements(
    instruction: &Instruction,
    evaluation: &Evaluation,
) -> Result<Vec<Statement>> {
    let (qregs, cregs) = (&evaluation.qregs, &evaluation.cregs);
    let statement = match instruction {
        Instruction::Gate(gate) => return get_gate_statements(gate, qregs),
        Instruction::GlobalPhase { angle } => {
            syntax::get_phase(*angle, &Controls::default(), Vec::new())
        }
        Instruction::Measure { qubit, clbit } => {
            let qubit = get_operand(qregs, *qubit, "qubit")?;
            let clbit = match clbit {
                Some(clbit) => Some(get_operand(cregs, *clbit, "bit")?),
                None => None,
            };
            syntax::get_measurement(qubit, clbit)
        }
        Instruction::Reset { qubit } => syntax::get_reset(get_operand(qregs, *qubit, "qubit")?),
        Instruction::Barrier { qubits } => syntax::get_barrier(get_operands(qregs, qubits)?),
        Instruction::Delay { qubits, seconds } => {
            let nanoseconds = get_nanoseconds(*seconds);
            // A delay near the largest number there is has no number of nanoseconds.
            let (duration, unit) = if nanoseconds.is_finite() {
                (nanoseconds, TimeUnit::Ns)
            } else {
                (*seconds, TimeUnit::S)
            };
            syntax::get_delay(duration, unit, get_operands(qregs, qubits)?)
        }
        Instruction::SetClbit { clbit, value } => {
            syntax::get_bit_assignment(get_operand(cregs, *clbit, "bit")?, *value)
        }
        Instruction::Branch(branch) => syntax::get_branch(
            write_condition(&branch.condition, cregs)?,
            get_block(&branch.if_block, evaluation)?,
            get_block(&branch.else_block, evaluation)?,
        ),
    };
    Ok(vec![statement])
}

/// The statements that do what several instructions do.
fn get_block(instructions: &[Instruction], evaluation: &Evaluation) -> Result<Vec<Statement>> {
    let mut statements = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        statements.extend(get_statements(instruction, evaluation)?);
    }
    Ok(statements)
}

/// A gate by its name if `stdgates.inc` has it, and as a controlled `U` or `swap` if not.
fn get_gate_statements(gate: &Gate, qregs: &[Register]) -> Result<Vec<Statement>> {
    let mut qubits = gate.controls.clone();
    qubits.extend(&gate.open_controls);
    qubits.extend(&gate.targets);
    let operands = get_operands(qregs, &qubits)?;
    if is_standard(gate) {
        return Ok(vec![syntax::get_gate(&gate.name, &gate.params, operands)]);
    }
    let controls = Controls {
        closed: gate.controls.len(),
        open: gate.open_controls.len(),
    };
    match &gate.operation {
        Operation::Swap => {
            let swap = syntax::get_controlled_gate("swap", &[], &controls, operands);
            Ok(vec![swap])
        }
        Operation::Unitary(matrix) => Ok(get_unitary_statements(matrix, &controls, operands)),
    }
}

/// Whether a gate is what `stdgates.inc` says the gate of its name is.
pub(crate) fn is_standard(gate: &Gate) -> bool {
    let Some(standard) = get_standard_gate(&gate.name) else {
        return false;
    };
    if !gate.open_controls.is_empty() || gate.controls.len() != standard.num_ctrl_qubits {
        return false;
    }
    match (get_operation(&standard, &gate.params), &gate.operation) {
        (Some(Operation::Swap), Operation::Swap) => true,
        (Some(Operation::Unitary(expected)), Operation::Unitary(matrix)) => {
            is_close(&expected, matrix)
        }
        _ => false,
    }
}

/// A matrix on the last of some qubits, controlled by the others: a `U`, and a `gphase` for the
/// phase that `U` does not have.
fn get_unitary_statements(
    matrix: &Matrix,
    controls: &Controls,
    mut operands: Vec<Operand>,
) -> Vec<Statement> {
    let rotations = get_rotations(matrix);
    let angles = [rotations.gamma, rotations.beta, rotations.delta];
    let unitary = syntax::get_controlled_gate("U", &angles, controls, operands.clone());
    // `U` has a phase of half the sum of its angles beside its three rotations.
    let phase = rotations.alpha - angles.iter().sum::<f64>() / 2.0;
    if phase.abs() < SMALLEST_PHASE {
        return vec![unitary];
    }
    operands.pop();
    vec![unitary, syntax::get_phase(phase, controls, operands)]
}

fn get_nanoseconds(seconds: f64) -> f64 {
    let nanoseconds = seconds * NANOSECONDS_PER_SECOND;
    let whole = nanoseconds.round();
    if (nanoseconds - whole).abs() < WHOLE_NANOSECONDS {
        whole
    } else {
        nanoseconds
    }
}
