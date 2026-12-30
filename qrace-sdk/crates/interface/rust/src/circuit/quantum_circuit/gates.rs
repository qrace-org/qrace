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

//! The gates of `stdgates.inc` as methods, each with Qiskit's name and its order of arguments:
//! angles first, then controls, then targets. Angles are in radians.

use qrace_control::Result;

use crate::circuit::quantum_circuit::QuantumCircuit;

impl QuantumCircuit {
    /// The Hadamard gate.
    pub fn h(&mut self, qubit: usize) -> Result<()> {
        self.append("h", &[], &[qubit])
    }

    /// The Pauli X gate: a bit flip.
    pub fn x(&mut self, qubit: usize) -> Result<()> {
        self.append("x", &[], &[qubit])
    }

    /// The Pauli Y gate.
    pub fn y(&mut self, qubit: usize) -> Result<()> {
        self.append("y", &[], &[qubit])
    }

    /// The Pauli Z gate: a phase flip.
    pub fn z(&mut self, qubit: usize) -> Result<()> {
        self.append("z", &[], &[qubit])
    }

    /// The square root of Z.
    pub fn s(&mut self, qubit: usize) -> Result<()> {
        self.append("s", &[], &[qubit])
    }

    /// The inverse of `s`.
    pub fn sdg(&mut self, qubit: usize) -> Result<()> {
        self.append("sdg", &[], &[qubit])
    }

    /// The square root of `s`.
    pub fn t(&mut self, qubit: usize) -> Result<()> {
        self.append("t", &[], &[qubit])
    }

    /// The inverse of `t`.
    pub fn tdg(&mut self, qubit: usize) -> Result<()> {
        self.append("tdg", &[], &[qubit])
    }

    /// The square root of X.
    pub fn sx(&mut self, qubit: usize) -> Result<()> {
        self.append("sx", &[], &[qubit])
    }

    /// The gate that does nothing.
    pub fn id(&mut self, qubit: usize) -> Result<()> {
        self.append("id", &[], &[qubit])
    }

    /// A phase of `theta` on 1, and none on 0.
    pub fn p(&mut self, theta: f64, qubit: usize) -> Result<()> {
        self.append("p", &[theta], &[qubit])
    }

    /// A rotation by `theta` about the x axis.
    pub fn rx(&mut self, theta: f64, qubit: usize) -> Result<()> {
        self.append("rx", &[theta], &[qubit])
    }

    /// A rotation by `theta` about the y axis.
    pub fn ry(&mut self, theta: f64, qubit: usize) -> Result<()> {
        self.append("ry", &[theta], &[qubit])
    }

    /// A rotation by `phi` about the z axis.
    pub fn rz(&mut self, phi: f64, qubit: usize) -> Result<()> {
        self.append("rz", &[phi], &[qubit])
    }

    /// Any gate on one qubit, by its three angles: OpenQASM's `U`. It has a phase of half of
    /// `theta` more than Qiskit's `u`, which no measurement shows.
    pub fn u(&mut self, theta: f64, phi: f64, lam: f64, qubit: usize) -> Result<()> {
        self.append("U", &[theta, phi, lam], &[qubit])
    }

    /// X on the target if the control is 1: the CNOT gate.
    pub fn cx(&mut self, control: usize, target: usize) -> Result<()> {
        // Two are better than one, because they have a good reward for their labor. (Ecclesiastes
        // 4:9)
        self.append("cx", &[], &[control, target])
    }

    /// Y on the target if the control is 1.
    pub fn cy(&mut self, control: usize, target: usize) -> Result<()> {
        self.append("cy", &[], &[control, target])
    }

    /// Z on the target if the control is 1.
    pub fn cz(&mut self, control: usize, target: usize) -> Result<()> {
        self.append("cz", &[], &[control, target])
    }

    /// A Hadamard gate on the target if the control is 1.
    pub fn ch(&mut self, control: usize, target: usize) -> Result<()> {
        self.append("ch", &[], &[control, target])
    }

    /// `p` on the target if the control is 1.
    pub fn cp(&mut self, theta: f64, control: usize, target: usize) -> Result<()> {
        self.append("cp", &[theta], &[control, target])
    }

    /// `rx` on the target if the control is 1.
    pub fn crx(&mut self, theta: f64, control: usize, target: usize) -> Result<()> {
        self.append("crx", &[theta], &[control, target])
    }

    /// `ry` on the target if the control is 1.
    pub fn cry(&mut self, theta: f64, control: usize, target: usize) -> Result<()> {
        self.append("cry", &[theta], &[control, target])
    }

    /// `rz` on the target if the control is 1.
    pub fn crz(&mut self, theta: f64, control: usize, target: usize) -> Result<()> {
        self.append("crz", &[theta], &[control, target])
    }

    /// Qiskit's `u` on the target, with a phase of `gamma` more, if the control is 1.
    pub fn cu(
        &mut self,
        theta: f64,
        phi: f64,
        lam: f64,
        gamma: f64,
        control: usize,
        target: usize,
    ) -> Result<()> {
        self.append("cu", &[theta, phi, lam, gamma], &[control, target])
    }

    /// Two qubits change places.
    pub fn swap(&mut self, qubit1: usize, qubit2: usize) -> Result<()> {
        self.append("swap", &[], &[qubit1, qubit2])
    }

    /// X on the target if both controls are 1: the Toffoli gate.
    pub fn ccx(&mut self, control1: usize, control2: usize, target: usize) -> Result<()> {
        self.append("ccx", &[], &[control1, control2, target])
    }

    /// The two targets change places if the control is 1: the Fredkin gate.
    pub fn cswap(&mut self, control: usize, target1: usize, target2: usize) -> Result<()> {
        self.append("cswap", &[], &[control, target1, target2])
    }
}
