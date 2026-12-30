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

//! The gates every program has: `U`, and those of `stdgates.inc`.

use qrace_control::gates::one_qubit;

use crate::evaluator::evaluation::Operation;

/// A gate that needs no definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardGate {
    pub name: &'static str,
    /// The gate it does to its targets when its controls are 1, by name: `x` for `cx`.
    pub base: &'static str,
    /// How many angles it takes.
    pub num_params: usize,
    /// How many of its qubits are controls. They come first.
    pub num_ctrl_qubits: usize,
    /// How many qubits it is on, its controls among them.
    pub num_qubits: usize,
}

pub const STANDARD_GATES: &[StandardGate] = &[
    StandardGate::new("U", "U", 3, 0, 1),
    StandardGate::new("p", "p", 1, 0, 1),
    StandardGate::new("x", "x", 0, 0, 1),
    StandardGate::new("y", "y", 0, 0, 1),
    StandardGate::new("z", "z", 0, 0, 1),
    StandardGate::new("h", "h", 0, 0, 1),
    StandardGate::new("s", "s", 0, 0, 1),
    StandardGate::new("sdg", "sdg", 0, 0, 1),
    StandardGate::new("t", "t", 0, 0, 1),
    StandardGate::new("tdg", "tdg", 0, 0, 1),
    StandardGate::new("sx", "sx", 0, 0, 1),
    StandardGate::new("rx", "rx", 1, 0, 1),
    StandardGate::new("ry", "ry", 1, 0, 1),
    StandardGate::new("rz", "rz", 1, 0, 1),
    StandardGate::new("cx", "x", 0, 1, 2),
    StandardGate::new("cy", "y", 0, 1, 2),
    StandardGate::new("cz", "z", 0, 1, 2),
    StandardGate::new("cp", "p", 1, 1, 2),
    StandardGate::new("crx", "rx", 1, 1, 2),
    StandardGate::new("cry", "ry", 1, 1, 2),
    StandardGate::new("crz", "rz", 1, 1, 2),
    StandardGate::new("ch", "h", 0, 1, 2),
    StandardGate::new(SWAP, SWAP, 0, 0, 2),
    StandardGate::new("ccx", "x", 0, 2, 3),
    StandardGate::new("cswap", SWAP, 0, 1, 3),
    StandardGate::new(CONTROLLED_U, "U", 4, 1, 2),
    StandardGate::new("CX", "x", 0, 1, 2),
    StandardGate::new("phase", "p", 1, 0, 1),
    StandardGate::new("cphase", "p", 1, 1, 2),
    StandardGate::new("id", "id", 0, 0, 1),
    StandardGate::new("u1", "u1", 1, 0, 1),
    StandardGate::new("u2", "u2", 2, 0, 1),
    StandardGate::new("u3", "u3", 3, 0, 1),
];

const SWAP: &str = "swap";
const CONTROLLED_U: &str = "cu";

impl StandardGate {
    const fn new(
        name: &'static str,
        base: &'static str,
        num_params: usize,
        num_ctrl_qubits: usize,
        num_qubits: usize,
    ) -> Self {
        Self {
            name,
            base,
            num_params,
            num_ctrl_qubits,
            num_qubits,
        }
    }
}

/// The standard gate of a name, if it is one.
pub fn get_standard_gate(name: &str) -> Option<StandardGate> {
    STANDARD_GATES
        .iter()
        .find(|gate| gate.name == name)
        .copied()
}

/// What a standard gate does to its targets, for angles in radians, with the phase
/// `stdgates.inc` gives it. None if `params` are not as many as the gate takes.
pub fn get_operation(gate: &StandardGate, params: &[f64]) -> Option<Operation> {
    if gate.base == SWAP {
        return params.is_empty().then_some(Operation::Swap);
    }
    if gate.name == CONTROLLED_U {
        return get_controlled_u(params);
    }
    one_qubit::get_matrix(gate.base, params).map(Operation::Unitary)
}

/// The target's gate of `cu(theta, phi, lambda, gamma)`: `u3` with `[0][0]` real, as OpenQASM 2
/// has it, times a phase of `gamma`.
fn get_controlled_u(params: &[f64]) -> Option<Operation> {
    let &[theta, phi, lambda, gamma] = params else {
        return None;
    };
    let matrix = one_qubit::get_matrix("u3", &[theta, phi, lambda])?;
    let phase = (phi + lambda) / 2.0 + gamma;
    Some(Operation::Unitary(one_qubit::scale(&matrix, phase)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANGLES: [f64; 5] = [0.7, -2.1, 3.3, 0.4, 1.9];

    #[test]
    fn every_standard_gate_has_an_operation() {
        for gate in STANDARD_GATES {
            let operation = get_operation(gate, &ANGLES[..gate.num_params]);

            assert!(operation.is_some(), "{}", gate.name);
            assert_eq!(get_operation(gate, &ANGLES[..gate.num_params + 1]), None);
        }
    }

    #[test]
    fn a_gate_has_one_target_unless_it_swaps_two() {
        for gate in STANDARD_GATES {
            let num_targets = gate.num_qubits - gate.num_ctrl_qubits;

            assert_eq!(num_targets, if gate.base == SWAP { 2 } else { 1 });
        }
    }

    #[test]
    fn a_controlled_u_with_no_angles_but_the_last_is_a_phase() {
        let gate = get_standard_gate("cu").expect("a standard gate");
        let phase = one_qubit::scale(&one_qubit::get_phase_gate(0.0), 0.4);

        let operation = get_operation(&gate, &[0.0, 0.0, 0.0, 0.4]);

        let Some(Operation::Unitary(matrix)) = operation else {
            panic!("{operation:?}");
        };
        assert!(one_qubit::is_close(&matrix, &phase));
    }
}
