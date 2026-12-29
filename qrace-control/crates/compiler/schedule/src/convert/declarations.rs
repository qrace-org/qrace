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

//! Declarations of qubits, bits, variables and constants, and aliases.

use qrace_control_error::{ErrorKind, Result};
use qrace_control_qasm::ast::{
    self, AssignmentOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind,
    Identifier, Operand, Span,
};

use super::values::Variables;
use super::{Converter, add_new, get_error};

impl Converter<'_> {
    /// `qubit q;` or `qubit[size] q;`, which is declared outside every block.
    pub(super) fn add_qubit_declaration(
        &mut self,
        span: Span,
        qubit: &Identifier,
        size: Option<&Expression>,
    ) -> Result<()> {
        if self.variables.is_in_block() {
            let message = "qubits are declared outside every block";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        self.check_is_new(qubit)?;
        self.registers.add_qubits(qubit, size, &self.variables)
    }

    /// Declares bits, a variable, an array, a stretch or a phase that is read later.
    pub(super) fn add_classical_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let value = match init_expression {
            Some(ast::Value::Expression(value)) => Some(value),
            _ => None,
        };
        if self.add_stretch(classical_type, identifier, value)?
            || self.add_read_phase(classical_type, identifier, value)?
        {
            return Ok(());
        }
        match &classical_type.kind {
            ClassicalTypeKind::BitType { size } => {
                self.add_bit_declaration(span, identifier, size.as_deref(), init_expression)
            }
            _ => self.add_variable_declaration(span, classical_type, identifier, init_expression),
        }
    }

    /// A declaration of what is no bit.
    pub(super) fn add_variable_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let value = match init_expression {
            None => None,
            Some(ast::Value::Expression(value)) => Some(value),
            Some(ast::Value::Measurement(_)) => {
                let message = "a qubit is measured into a bit";
                return Err(get_error(ErrorKind::InvalidInput, span, message));
            }
        };
        self.check_is_new(identifier)?;
        let Some(value) = value else {
            return self
                .variables
                .add_variable(classical_type, identifier, None);
        };
        if self.is_worked_out_from_measured(classical_type, value) {
            return self.add_computed_variable(classical_type, identifier, value);
        }
        if self.get_call(value).is_some() {
            return self.add_from_call(classical_type, identifier, value, "variable", false);
        }
        self.check_is_known(value, "a value from")?;
        self.variables
            .add_variable(classical_type, identifier, Some(value))
    }

    /// `bit c;` or `bit[size] c;`, with the value or the measurement it is given, if any.
    pub(super) fn add_bit_declaration(
        &mut self,
        span: Span,
        identifier: &Identifier,
        size: Option<&Expression>,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        self.check_is_new(identifier)?;
        self.registers.add_bits(identifier, size, &self.variables)?;
        self.variables.add_bits(&identifier.name);
        let target = Operand::Identifier(identifier.clone());
        // Bits of a block that is done again are new ones.
        let labels = self.registers.get_bits(&target, &self.variables)?;
        self.clear_bits(&labels);
        match init_expression {
            None => Ok(()),
            Some(ast::Value::Measurement(measure)) => {
                self.add_measurement(span, measure, Some(&target))
            }
            Some(ast::Value::Expression(value)) if self.is_measuring_call(value) => {
                self.add_measuring_call(value, &target)
            }
            Some(ast::Value::Expression(value)) => {
                self.add_bits_value(span, &target, AssignmentOperator::Assign, value)?;
                add_new(&mut self.initialized_bits, labels);
                Ok(())
            }
        }
    }

    /// `const <type> <identifier> = <value>;`
    pub(super) fn add_constant_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: &ast::Value,
    ) -> Result<()> {
        let ast::Value::Expression(value) = init_expression else {
            let message = "a constant is not a measurement";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        };
        if self.add_stretch(classical_type, identifier, Some(value))?
            || self.add_read_phase(classical_type, identifier, Some(value))?
        {
            return Ok(());
        }
        self.check_is_new(identifier)?;
        if self.get_call(value).is_some() {
            return self.add_from_call(classical_type, identifier, value, "constant", true);
        }
        self.variables
            .add_constant(classical_type, identifier, value)
    }

    /// `let target = value;`
    pub(super) fn add_alias_statement(
        &mut self,
        target: &Identifier,
        value: &Expression,
    ) -> Result<()> {
        self.check_is_new(target)?;
        if let ExpressionKind::Identifier { name } = &value.kind
            && self.pulses.has_any(name)
        {
            return self.add_calibration_alias(target, name, value.span);
        }
        self.registers.add_alias(target, value, &self.variables)
    }

    /// Refuses a name that is declared already, or that would hide a qubit or a bit.
    pub(super) fn check_is_new(&self, identifier: &Identifier) -> Result<()> {
        let name = &identifier.name;
        Variables::check_name(identifier)?;
        let is_hiding = self.registers.has(name) && self.variables.is_in_block();
        if is_hiding && !self.registers.has_here(name) {
            let message =
                format!("'{name}' hides a qubit, a bit or an alias, which is not converted yet");
            return Err(get_error(ErrorKind::Unsupported, identifier.span, &message));
        }
        let is_defined = self.definitions.contains_key(name) || self.subroutines.contains_key(name);
        if self.registers.has(name) || self.variables.has(name) || is_defined {
            let message = format!("'{name}' is declared twice");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        Ok(())
    }

    /// Whether a value that is no call of a subroutine has in it what is measured, and is
    /// for a variable that is no array.
    fn is_worked_out_from_measured(
        &self,
        classical_type: &ClassicalType,
        value: &Expression,
    ) -> bool {
        self.get_call(value).is_none()
            && !matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. })
            && self.get_measured(value).is_some()
    }

    /// Declares a constant or a variable with what a subroutine returns. `what` is what it
    /// is called in an error.
    fn add_from_call(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        call: &Expression,
        what: &str,
        is_constant: bool,
    ) -> Result<()> {
        let given = self.get_given(call)?;
        self.variables
            .add_given(classical_type, identifier, given, what, is_constant)
    }

    /// Gives a port, a frame or a waveform of a calibration another name. `span` is where
    /// `name` is written.
    fn add_calibration_alias(&mut self, target: &Identifier, name: &str, span: Span) -> Result<()> {
        if self.pulses.bodies.is_empty() {
            let message = format!(
                "'{name}' is of a calibration: an alias of it is written in a \
                 'cal' or in the body of a 'defcal'"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        if self.pulses.has(&target.name) {
            let message = format!("'{}' is declared twice", target.name);
            return Err(get_error(ErrorKind::InvalidInput, target.span, &message));
        }
        self.pulses.add_alias(&target.name, name);
        Ok(())
    }
}
