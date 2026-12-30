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

//! Programs as the circuits a drawing is made from.

use qrace_sdk_evaluator::Evaluation;

pub const BELL: &str = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
pub const CONTROLS: &str = "qubit[3] q; negctrl @ ctrl @ x q[0], q[2], q[1]; ctrl @ inv @ s q[0], q[1]; \
    pow(0.5) @ x q[2]; negctrl @ swap q[1], q[0], q[2]; inv @ U(pi, 0, pi) q[2]; rx(pi/2) q[0]; \
    cz q[0], q[2];";
pub const SWAP_BARRIER_RESET_DELAY: &str = "qubit[3] q; h q[1]; swap q[0], q[2]; barrier q[0], q[2]; \
    reset q[0]; delay[100ns] q[1]; barrier q; cswap q[0], q[1], q[2];";
pub const TWO_REGISTERS: &str = "qubit[2] q; bit[2] c; bit[12] m; gphase(pi/4); rz(pi/2) q[0]; \
    h q[1]; sx q[0]; U(0.1, -pi, 2) q[1]; barrier q; reset q[0]; measure q[1]; \
    m[11] = measure q[0]; c[1] = measure q[1];";
pub const LONG: &str = "qubit[2] q; for int i in [0:3] { h q[0]; cx q[0], q[1]; rx(0.5) q[1]; }";
pub const HARDWARE_QUBITS: &str = "qubit a; qubit[2] r; bit flag; x $1; cx r[1], $0; \
    barrier $0, r[0]; x a; flag = measure a;";
pub const BRANCHES: &str = "qubit[3] q; bit[2] c; bit d; c = measure q[0:1]; d = measure q[2]; \
    if (c[1] && d) { x q[0]; if (c != 0) { cx q[0], q[2]; } } else { reset q[1]; }";

/// What a program of OpenQASM 3 comes to.
pub fn evaluate(program: &str) -> Evaluation {
    let program = qrace_control::qasm::parse(program).expect("a program that parses");
    qrace_sdk_evaluator::evaluate(&program).expect("a program that evaluates")
}
