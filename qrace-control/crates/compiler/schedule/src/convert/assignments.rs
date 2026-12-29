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

//! Assignments, and expressions written as statements.

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_qasm::ast::{
    AssignmentOperator, Expression, ExpressionKind, Identifier, IndexedIdentifier, Operand, Span,
    Statement, StatementKind,
};

use super::{Converter, add_new, calibrations, expand, get_error, get_statement_name, values};

impl Converter<'_> {
    /// An expression that is a statement: a call of a subroutine, or a mistake.
    pub(super) fn add_expression_statement(
        &mut self,
        statement: &Statement,
        expression: &Expression,
    ) -> Result<()> {
        if let Some((name, arguments)) = self.get_call(expression) {
            return self.call(statement.span, name, arguments, None).map(|_| ());
        }
        Err(self.get_expression_error(statement, expression))
    }

    /// What is wrong with a statement that is an expression and calls no subroutine.
    #[cold]
    pub(super) fn get_expression_error(
        &self,
        statement: &Statement,
        expression: &Expression,
    ) -> Error {
        if let Some(name) = get_gate_name(expression) {
            let message = format!("the gate '{name}' is on no qubit");
            return get_error(ErrorKind::InvalidInput, statement.span, &message);
        }
        let ExpressionKind::FunctionCall { name, .. } = &expression.kind else {
            return get_not_converted(statement.span, &statement.kind);
        };
        if values::is_function(&name.name) {
            return get_not_converted(statement.span, &statement.kind);
        }
        let message = if self.definitions.contains_key(&name.name) {
            format!(
                "'{0}' is a gate, which is written with its qubits: '{0} q;'",
                name.name
            )
        } else if calibrations::is_of_calibration(&name.name) {
            format!(
                "'{}' is of a calibration: it is written in a 'cal' or in the body of a \
                 'defcal'",
                name.name
            )
        } else {
            format!(
                "there is no subroutine named '{}': one is defined before it is called",
                name.name
            )
        };
        get_error(ErrorKind::InvalidInput, name.span, &message)
    }

    /// `name = value;`, `name[index] += value;` and the like, where the name is of bits, an
    /// array or a variable.
    pub(super) fn add_assignment(
        &mut self,
        span: Span,
        lvalue: &Operand,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        let identifier = match lvalue {
            Operand::Identifier(identifier) => identifier,
            Operand::IndexedIdentifier(indexed) => &indexed.name,
        };
        let name = &identifier.name;
        self.check_can_be_assigned(span, name)?;
        if self.registers.has_bits(name) {
            return self.assign_to_bits(span, lvalue, op, rvalue);
        }
        if self.registers.has(name) {
            let message = format!("'{name}' is a qubit, and is given no value");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        if self.variables.has_array(name) {
            return self.assign_to_array(span, lvalue, op, rvalue);
        }
        if self.add_computed_assignment(span, lvalue, op, rvalue)? {
            return Ok(());
        }
        if let Operand::IndexedIdentifier(indexed) = lvalue
            && self.variables.has(name)
        {
            return self.assign_to_bit_of_variable(span, indexed, op, rvalue);
        }
        self.assign_to_variable(span, identifier, op, rvalue)
    }

    /// Refuses a new value for what has a phase or a stretch in it, or what an `if` on what
    /// is measured would give a value whatever was measured.
    fn check_can_be_assigned(&self, span: Span, name: &str) -> Result<()> {
        if self.variables.has_phase(name) {
            let message = format!(
                "'{name}' has a phase that is read when the schedule is compiled, and a new \
                 value for it is not converted: declare another"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        if self.variables.has_stretchy(name) {
            let message = format!(
                "'{name}' has a stretch in it, and a new value for it is not converted: declare \
                 another duration"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        // In a subroutine that the `if` calls, a variable is of the call.
        if let Some(frames) = self.conditional_frames
            && !self.registers.has_bits(name)
            && (self.frames.len() <= frames || self.variables.has_array(name))
        {
            self.check_is_unconditional(span, &format!("a value given to '{name}'"))?;
        }
        Ok(())
    }

    /// Gives bits a value, or what a subroutine measures.
    fn assign_to_bits(
        &mut self,
        span: Span,
        target: &Operand,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        if self.is_measuring_call(value) && op == AssignmentOperator::Assign {
            return self.add_measuring_call(value, target);
        }
        self.add_bits_value(span, target, op, value)?;
        let labels = self.registers.get_bits(target, &self.variables)?;
        add_new(&mut self.assigned_bits, labels);
        Ok(())
    }

    /// Gives an array, or a part or an element of one, a value.
    fn assign_to_array(
        &mut self,
        span: Span,
        lvalue: &Operand,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        let is_call = self.get_call(rvalue).is_some();
        if let Operand::IndexedIdentifier(indexed) = lvalue
            && !is_call
            && self.get_measured(rvalue).is_some()
        {
            return self.add_computed_element(span, indexed, op, rvalue);
        }
        self.check_is_known(rvalue, "a value from")?;
        match lvalue {
            Operand::Identifier(identifier) => {
                self.variables.assign_array(span, identifier, op, rvalue)
            }
            Operand::IndexedIdentifier(indexed) => {
                // A value that is a call alone is left for where it is given.
                if is_call {
                    self.prepare(rvalue)?;
                }
                self.variables.assign_element(span, indexed, op, rvalue)
            }
        }
    }

    /// Gives a bit of a variable that is a whole number a value.
    fn assign_to_bit_of_variable(
        &mut self,
        span: Span,
        indexed: &IndexedIdentifier,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        let given = if self.get_call(rvalue).is_some() {
            self.get_given(rvalue)?
        } else {
            self.check_is_known(rvalue, "a value from")?;
            self.variables.get_value(rvalue)?
        };
        self.variables.assign_bit(span, indexed, op, given)
    }

    /// Gives a variable a value.
    fn assign_to_variable(
        &mut self,
        span: Span,
        identifier: &Identifier,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        if self.get_call(rvalue).is_some() {
            let given = self.get_given(rvalue)?;
            return self.variables.assign_value(span, identifier, op, given);
        }
        self.check_is_known(rvalue, "a value from")?;
        self.variables.assign(span, identifier, op, rvalue)
    }
}

/// The gate that an expression names, alone or as if it were called: a gate statement that
/// lacks its qubits parses as an expression.
fn get_gate_name(expression: &Expression) -> Option<&str> {
    let name = match &expression.kind {
        ExpressionKind::Identifier { name } => name,
        ExpressionKind::FunctionCall { name, .. } => &name.name,
        _ => return None,
    };
    expand::get_counts(name).is_some().then_some(name.as_str())
}

/// The error for a statement of a kind that is not converted.
#[cold]
fn get_not_converted(span: Span, kind: &StatementKind) -> Error {
    let message = format!("{} is not converted yet", get_statement_name(kind));
    get_error(ErrorKind::Unsupported, span, &message)
}
