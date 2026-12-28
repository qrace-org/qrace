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

use alqontrol::{Complex64, QuantumCircuit, get_statevector};

const CLOSE: f64 = 1e-12;
/// Leaves three qubits in a state in which every amplitude differs from the others.
const START: &str = "qubit[3] q; U(0.3, 0.4, 0.5) q[0]; U(1.1, 0.2, -0.7) q[1]; \
                     U(2.0, -1.3, 0.1) q[2]; cx q[0], q[1]; cx q[1], q[2];";
const GATES: [&str; 12] = [
    "h q[0];",
    "cu(0.1, 0.2, 0.3, 0.4) q[2], q[0];",
    "ccx q[0], q[2], q[1];",
    "cswap q[1], q[0], q[2];",
    "pow(0.5) @ h q[1];",
    "inv @ U(0.1, 0.2, 0.3) q[1];",
    "negctrl @ x q[0], q[1];",
    "ctrl @ negctrl @ y q[0], q[1], q[2];",
    "negctrl(2) @ pow(0.3) @ rx(0.4) q[0], q[1], q[2];",
    "negctrl @ swap q[0], q[1], q[2];",
    "ctrl @ gphase(0.7) q[1];",
    "gphase(0.7);",
];

fn get_amplitudes(circuit: &QuantumCircuit) -> Vec<Complex64> {
    get_statevector(circuit).unwrap().into_amplitudes()
}

#[test]
fn a_circuit_written_from_its_instructions_leaves_the_same_state() {
    for gate in GATES {
        let circuit = QuantumCircuit::from_qasm(&format!("{START} {gate}")).unwrap();

        let written = QuantumCircuit::from_evaluation(&circuit.evaluate().unwrap()).unwrap();

        let (state, expected) = (get_amplitudes(&written), get_amplitudes(&circuit));
        for (amplitude, wanted) in state.iter().zip(&expected) {
            assert!((amplitude - wanted).norm() < CLOSE, "{gate}\n{written:?}");
        }
    }
}
