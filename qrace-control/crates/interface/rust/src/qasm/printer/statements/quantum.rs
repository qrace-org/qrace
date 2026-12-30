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

//! Quantum statements: gates and their modifiers, measurements, and what they act on.

use crate::qasm::ast::{
    Expression, GateModifierName, Identifier, Measurement, Operand, QuantumGateModifier, Value,
};
use crate::qasm::printer::Printer;

impl Printer {
    /// `modifiers name(arguments)[duration] qubits;`
    pub(super) fn write_gate(
        &mut self,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        qubits: &[Operand],
        duration: Option<&Expression>,
    ) {
        self.write_modifiers(modifiers);
        self.write(&name.name);
        self.write_optional_arguments(arguments);
        self.write_optional_designator(duration);
        self.write_on_operands("", qubits);
    }

    /// `modifiers gphase(angle) qubits;`
    pub(super) fn write_phase(
        &mut self,
        modifiers: &[QuantumGateModifier],
        argument: &Expression,
        qubits: &[Operand],
    ) {
        self.write_modifiers(modifiers);
        self.write("gphase(");
        self.write_expression(argument);
        self.write(")");
        self.write_on_operands("", qubits);
    }

    /// `target = measure qubit;`, or without a target `measure qubit;`
    pub(super) fn write_measurement_statement(
        &mut self,
        measure: &Measurement,
        target: Option<&Operand>,
    ) {
        if let Some(target) = target {
            self.write_operand(target);
            self.write(" = ");
        }
        self.write_measurement(measure);
        self.write(";");
    }

    /// What a declaration, an assignment or a `return` takes its value from.
    pub(super) fn write_value(&mut self, value: &Value) {
        match value {
            Value::Expression(expression) => self.write_expression(expression),
            Value::Measurement(measure) => self.write_measurement(measure),
        }
    }

    /// `keyword a, b;`, or `keyword;` on no operands.
    pub(in crate::qasm::printer) fn write_on_operands(
        &mut self,
        keyword: &str,
        operands: &[Operand],
    ) {
        self.write(keyword);
        self.write_operands(operands);
        self.write(";");
    }

    /// A qubit, a bit or a register of them: `q`, `q[0]` or `$0`.
    pub(in crate::qasm::printer) fn write_operand(&mut self, operand: &Operand) {
        match operand {
            Operand::Identifier(identifier) => self.write(&identifier.name),
            Operand::IndexedIdentifier(indexed) => {
                self.write(&indexed.name.name);
                for index in &indexed.indices {
                    self.write_index_element(index);
                }
            }
        }
    }

    /// `(a, b)`, or nothing for no arguments.
    pub(super) fn write_optional_arguments(&mut self, arguments: &[Expression]) {
        if arguments.is_empty() {
            return;
        }
        self.write("(");
        self.write_expressions(arguments);
        self.write(")");
    }

    /// The modifiers of a gate, each with its `@`.
    fn write_modifiers(&mut self, modifiers: &[QuantumGateModifier]) {
        for modifier in modifiers {
            self.write(match modifier.modifier {
                GateModifierName::Inv => "inv",
                GateModifierName::Pow => "pow",
                GateModifierName::Ctrl => "ctrl",
                GateModifierName::Negctrl => "negctrl",
            });
            if let Some(argument) = &modifier.argument {
                self.write("(");
                self.write_expression(argument);
                self.write(")");
            }
            self.write(" @ ");
        }
    }

    /// `measure qubit`, or a call that measures.
    fn write_measurement(&mut self, measure: &Measurement) {
        match measure {
            Measurement::QuantumMeasurement(measurement) => {
                self.write("measure ");
                self.write_operand(&measurement.qubit);
            }
            Measurement::QuantumCallExpression(call) => {
                self.write(&call.name.name);
                self.write_optional_arguments(&call.arguments);
                self.write_operands(&call.qubits);
            }
        }
    }

    /// The operands of a statement, with a space before the first.
    fn write_operands(&mut self, operands: &[Operand]) {
        for (index, operand) in operands.iter().enumerate() {
            self.write(if index == 0 { " " } else { ", " });
            self.write_operand(operand);
        }
    }
}
