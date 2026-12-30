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

//! Calibrations: the definitions of `defcal`.

use crate::qasm::ast::{CalibrationArgument, ClassicalType, Identifier, Statement};
use crate::qasm::printer::Printer;

impl Printer {
    /// `defcal name(arguments) qubits -> type { ... }`
    pub(super) fn write_calibration_definition(
        &mut self,
        name: &Identifier,
        arguments: &[CalibrationArgument],
        qubits: &[Identifier],
        return_type: Option<&ClassicalType>,
        body: &[Statement],
    ) {
        self.write("defcal ");
        self.write(&name.name);
        if !arguments.is_empty() {
            self.write("(");
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    self.write(", ");
                }
                self.write_calibration_argument(argument);
            }
            self.write(")");
        }
        self.write(" ");
        self.write_identifiers(qubits);
        self.write_return_signature(return_type);
        self.write(" ");
        self.write_block(body);
    }

    /// A parameter with its type, or a value.
    fn write_calibration_argument(&mut self, argument: &CalibrationArgument) {
        match argument {
            CalibrationArgument::Classical(argument) => self.write_classical_argument(argument),
            CalibrationArgument::Quantum(argument) => self.write_quantum_argument(argument),
            CalibrationArgument::Expression(expression) => self.write_expression(expression),
        }
    }
}
