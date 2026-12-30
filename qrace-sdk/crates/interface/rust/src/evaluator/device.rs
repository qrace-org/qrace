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

//! What the qubits of a program are run on.

use crate::evaluator::evaluation::Gate;

/// What runs the gates and measurements of a program as the program reaches them.
///
/// A trait is a list of methods a type promises to have, as an abstract base class is in
/// Python. The evaluator calls them on whatever it is given: a simulator, or a device that
/// only notes what it is told.
pub trait Device {
    /// Does a gate on its qubits.
    fn apply(&mut self, gate: &Gate);

    /// `gphase(angle)`
    fn add_phase(&mut self, angle: f64);

    /// Measures a qubit. True for 1.
    fn measure(&mut self, qubit: usize) -> bool;

    /// Puts a qubit back to 0.
    fn reset(&mut self, qubit: usize);

    /// Leaves qubits alone for a time.
    fn delay(&mut self, qubits: &[usize], seconds: f64);
}
