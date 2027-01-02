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

//! What an OpenQASM 3 program comes to: the gates, measurements and resets it does, in order,
//! on qubits and bits that are numbered.
//!
//! [`evaluate`] runs the loops of a program, opens its gate definitions and works out its
//! constants. [`get_registers`] reads only the qubits and bits it declares.
//!
//! An `if` on what a program measures comes to a [`Branch`], which has both its sides. A
//! [`Runner`] runs a program on a [`Device`], which says what each measurement gave.
//!
//! ```
//! use qrace::QuantumCircuit;
//! use qrace::evaluator::{Instruction, evaluate};
//!
//! let circuit = QuantumCircuit::from_qasm("qubit[2] q; for int i in [0:1] { h q[i]; }")?;
//! let evaluation = evaluate(circuit.get_program())?;
//!
//! assert_eq!(evaluation.instructions.len(), 2);
//! assert!(matches!(&evaluation.instructions[1], Instruction::Gate(gate) if gate.targets == [1]));
//! # Ok::<(), qrace::Error>(())
//! ```

mod arrays;
mod device;
mod errors;
mod evaluate;
mod evaluation;
mod hardware_qubits;
mod inputs;
mod mistakes;
mod modifiers;
mod roundings;
mod scopes;
mod standard_gates;
mod values;

pub use device::Device;
pub use evaluate::{
    MAX_REGISTER_MEMBERS, Runner, evaluate, evaluate_after_another, evaluate_and_note_roundings,
    evaluate_briefly, evaluate_moved, evaluate_static, evaluate_within, find_registers,
    get_registers,
};
pub use evaluation::{
    Branch, Condition, Evaluation, Gate, Instruction, Operation, Register, Registers, get_names,
    get_size,
};
pub use inputs::{bind_inputs, check_inputs, get_input_names};
pub use mistakes::find_mistakes;
pub use qrace_control::gates::one_qubit::Matrix;
pub use roundings::Roundings;
pub use standard_gates::{STANDARD_GATES, StandardGate, get_operation, get_standard_gate};
pub use values::is_constant;
