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

//! Declarations: of variables, inputs and outputs, qubits, gates, subroutines and externs.

use crate::qasm::ast::{
    ClassicalType, Expression, ExternArgument, IOKeyword, Identifier, Statement,
    SubroutineArgument, Value,
};
use crate::qasm::printer::Printer;

impl Printer {
    /// `type name;` or `type name = value;`
    pub(super) fn write_declaration(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Value>,
    ) {
        self.write_type(classical_type);
        self.write(" ");
        self.write(&identifier.name);
        if let Some(value) = value {
            self.write(" = ");
            self.write_value(value);
        }
        self.write(";");
    }

    /// `input type name;` or `output type name;`
    pub(super) fn write_io_declaration(
        &mut self,
        keyword: IOKeyword,
        classical_type: &ClassicalType,
        identifier: &Identifier,
    ) {
        self.write(match keyword {
            IOKeyword::Input => "input ",
            IOKeyword::Output => "output ",
        });
        self.write_declaration(classical_type, identifier, None);
    }

    /// `qubit[size] name;`
    pub(super) fn write_qubit_declaration(
        &mut self,
        qubit: &Identifier,
        size: Option<&Expression>,
    ) {
        self.write("qubit");
        self.write_optional_designator(size);
        self.write(&format!(" {};", qubit.name));
    }

    /// `gate name(parameters) qubits { ... }`
    pub(super) fn write_gate_definition(
        &mut self,
        name: &Identifier,
        arguments: &[Identifier],
        qubits: &[Identifier],
        body: &[Statement],
    ) {
        self.write("gate ");
        self.write(&name.name);
        if !arguments.is_empty() {
            self.write("(");
            self.write_identifiers(arguments);
            self.write(")");
        }
        self.write(" ");
        self.write_identifiers(qubits);
        self.write(" ");
        self.write_block(body);
    }

    /// `extern name(types) -> type;`
    pub(super) fn write_extern(
        &mut self,
        name: &Identifier,
        arguments: &[ExternArgument],
        return_type: Option<&ClassicalType>,
    ) {
        self.write(&format!("extern {}(", name.name));
        for (index, argument) in arguments.iter().enumerate() {
            if index > 0 {
                self.write(", ");
            }
            self.write_extern_argument(argument);
        }
        self.write(")");
        self.write_return_signature(return_type);
        self.write(";");
    }

    /// `def name(arguments) -> type { ... }`
    pub(super) fn write_subroutine(
        &mut self,
        name: &Identifier,
        arguments: &[SubroutineArgument],
        return_type: Option<&ClassicalType>,
        body: &[Statement],
    ) {
        self.write(&format!("def {}(", name.name));
        for (index, argument) in arguments.iter().enumerate() {
            if index > 0 {
                self.write(", ");
            }
            match argument {
                SubroutineArgument::Classical(argument) => self.write_classical_argument(argument),
                SubroutineArgument::Quantum(argument) => self.write_quantum_argument(argument),
            }
        }
        self.write(")");
        self.write_return_signature(return_type);
        self.write(" ");
        self.write_block(body);
    }

    /// ` -> type`, if there is one.
    pub(super) fn write_return_signature(&mut self, return_type: Option<&ClassicalType>) {
        if let Some(return_type) = return_type {
            self.write(" -> ");
            self.write_type(return_type);
        }
    }

    /// Names with `, ` between them.
    pub(super) fn write_identifiers(&mut self, identifiers: &[Identifier]) {
        for (index, identifier) in identifiers.iter().enumerate() {
            if index > 0 {
                self.write(", ");
            }
            self.write(&identifier.name);
        }
    }
}
