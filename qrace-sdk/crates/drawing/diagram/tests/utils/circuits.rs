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

//! Programs as the circuits a drawing is made from.

use alqontrol_evaluator::Evaluation;

/// What a program of OpenQASM 3 comes to.
pub fn evaluate(program: &str) -> Evaluation {
    let program = rfqontrol_qasm::parse(program).expect("a program that parses");
    alqontrol_evaluator::evaluate(&program).expect("a program that evaluates")
}
