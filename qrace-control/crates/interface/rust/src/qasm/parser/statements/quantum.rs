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

//! Quantum statements: gate calls and their modifiers, measurements, resets, delays and their
//! operands.

use crate::error::Result;

use crate::qasm::ast::{
    Expression, GateModifierName, IndexedIdentifier, Measurement, Operand, QuantumCallExpression,
    QuantumGateModifier, QuantumMeasurement, StatementKind, Value,
};
use crate::qasm::lexer::TokenKind;
use crate::qasm::parser::{Base, Parser, get_identifier};

impl Parser {
    /// `delay[duration] qubits;`
    pub(super) fn parse_delay(&mut self) -> Result<StatementKind> {
        self.take();
        if self.kind() != TokenKind::LBracket {
            return Err(self.get_unexpected("'[' and the duration of the delay"));
        }
        let duration = self.parse_designator()?;
        let qubits = self.parse_optional_operands()?;
        self.end_statement("a delay")?;
        Ok(StatementKind::DelayInstruction { duration, qubits })
    }

    /// `reset qubit;`
    pub(super) fn parse_reset(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        if !self.is_operand_start() {
            return Err(self.get_unexpected("the qubits to reset"));
        }
        let qubits = self.parse_operand()?;
        self.end_statement("a reset")?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a 'reset' in a gate"));
        }
        Ok(StatementKind::QuantumReset { qubits })
    }

    /// `measure qubit;` or `measure qubit -> bit;`
    pub(super) fn parse_measure_statement(&mut self) -> Result<StatementKind> {
        let measure = Measurement::QuantumMeasurement(self.parse_measurement()?);
        let target = if self.accept(TokenKind::Arrow) {
            Some(self.parse_indexed_identifier()?)
        } else {
            None
        };
        self.end_statement("a measurement")?;
        Ok(StatementKind::QuantumMeasurementStatement { measure, target })
    }

    /// `measure qubit`
    pub(super) fn parse_measurement(&mut self) -> Result<QuantumMeasurement> {
        let start = self.index;
        self.take();
        if !self.is_operand_start() {
            return Err(self.get_unexpected("the qubits to measure"));
        }
        let qubit = self.parse_operand()?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a 'measure' in a gate"));
        }
        Ok(QuantumMeasurement {
            span: self.get_span_from(start),
            qubit,
        })
    }

    /// `name(arguments) qubits`, where a value is taken from it as from a `measure`.
    pub(super) fn parse_quantum_call(&mut self) -> Result<QuantumCallExpression> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let arguments = self.parse_optional_arguments()?;
        let qubits = self.parse_operands()?;
        self.check_measures_outside_a_gate(start)?;
        Ok(QuantumCallExpression {
            span: self.get_span_from(start),
            name,
            arguments,
            qubits,
        })
    }

    /// Refuses a call that measures in the body of a gate. `start` is where it is.
    pub(super) fn check_measures_outside_a_gate(&self, start: usize) -> Result<()> {
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a call that measures, in a gate"));
        }
        Ok(())
    }

    /// What a declaration, an assignment or a `return` takes its value from.
    pub(super) fn parse_value(&mut self) -> Result<Value> {
        Ok(match self.kind() {
            TokenKind::LBrace => Value::Expression(self.parse_array_literal()?),
            TokenKind::Measure => {
                Value::Measurement(Measurement::QuantumMeasurement(self.parse_measurement()?))
            }
            TokenKind::Identifier if self.is_quantum_call_ahead() => Value::Measurement(
                Measurement::QuantumCallExpression(self.parse_quantum_call()?),
            ),
            _ => Value::Expression(self.parse_expression()?),
        })
    }

    /// `modifiers name(arguments)[duration] qubits;`, or the same with `gphase` for the name.
    /// With `-> target` after it, it is a call that measures.
    pub(super) fn parse_gate_call(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let modifiers = self.parse_modifiers()?;
        if self.accept(TokenKind::Gphase) {
            return self.parse_phase(start, modifiers);
        }

        let name_start = self.index;
        let name = self.parse_identifier("the name of a gate")?;
        let arguments = self.parse_optional_arguments()?;
        let duration = self.parse_optional_designator()?;
        if !self.is_operand_start() {
            return Err(self.get_unexpected(&format!("the qubits '{}' acts on", name.name)));
        }
        let qubits = self.parse_operands()?;
        if self.kind() != TokenKind::Arrow {
            self.end_statement("a gate")?;
            return Ok(StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            });
        }

        if !modifiers.is_empty() || duration.is_some() {
            return Err(self.get_unexpected("';' after a gate"));
        }
        let call = QuantumCallExpression {
            span: self.get_span_from(name_start),
            name,
            arguments,
            qubits,
        };
        self.parse_call_target(start, call)
    }

    /// `(angle) qubits;` after `gphase`. `start` is where the statement is.
    fn parse_phase(
        &mut self,
        start: usize,
        modifiers: Vec<QuantumGateModifier>,
    ) -> Result<StatementKind> {
        let mut arguments = self.parse_optional_arguments()?;
        let qubits = self.parse_optional_operands()?;
        self.end_statement("a 'gphase'")?;
        if arguments.len() != 1 {
            return Err(self.get_error(start, "'gphase' takes one argument, the phase"));
        }
        Ok(StatementKind::QuantumPhase {
            modifiers,
            argument: arguments.remove(0),
            qubits,
        })
    }

    /// `-> target;` after a call that measures. `start` is where the statement is.
    fn parse_call_target(
        &mut self,
        start: usize,
        call: QuantumCallExpression,
    ) -> Result<StatementKind> {
        self.take();
        let target = Some(self.parse_indexed_identifier()?);
        self.end_statement("a measurement")?;
        self.check_measures_outside_a_gate(start)?;
        let measure = Measurement::QuantumCallExpression(call);
        Ok(StatementKind::QuantumMeasurementStatement { measure, target })
    }

    /// `inv @`, `pow(power) @`, `ctrl(count) @` and `negctrl(count) @`, before a gate.
    pub(super) fn parse_modifiers(&mut self) -> Result<Vec<QuantumGateModifier>> {
        let mut modifiers = Vec::new();
        loop {
            let start = self.index;
            let modifier = match self.kind() {
                TokenKind::Inv => GateModifierName::Inv,
                TokenKind::Pow => GateModifierName::Pow,
                TokenKind::Ctrl => GateModifierName::Ctrl,
                TokenKind::Negctrl => GateModifierName::Negctrl,
                _ => return Ok(modifiers),
            };
            let keyword = self.take().text;
            let argument = self.parse_modifier_argument(modifier, &keyword)?;
            self.expect(TokenKind::At, &format!("'@' after '{keyword}'"))?;
            modifiers.push(QuantumGateModifier {
                span: self.get_span_from(start),
                modifier,
                argument,
            });
        }
    }

    /// `(argument)` of a modifier: `pow` needs one, `inv` takes none, and the others may
    /// have one.
    fn parse_modifier_argument(
        &mut self,
        modifier: GateModifierName,
        keyword: &str,
    ) -> Result<Option<Expression>> {
        let takes_argument = match modifier {
            GateModifierName::Inv => false,
            GateModifierName::Pow => true,
            _ => self.kind() == TokenKind::LParen,
        };
        if !takes_argument {
            return Ok(None);
        }
        self.expect(TokenKind::LParen, &format!("'(' after '{keyword}'"))?;
        let argument = self.parse_expression()?;
        self.expect(TokenKind::RParen, "')'")?;
        Ok(Some(argument))
    }

    /// Whether a qubit or a register can start here.
    pub(super) fn is_operand_start(&self) -> bool {
        matches!(
            self.kind(),
            TokenKind::Identifier | TokenKind::HardwareQubit
        )
    }

    /// One or more qubits with commas between them. A comma may follow the last.
    pub(super) fn parse_operands(&mut self) -> Result<Vec<Operand>> {
        if !self.is_operand_start() {
            return Err(self.get_unexpected("a qubit"));
        }
        let mut operands = vec![self.parse_operand()?];
        while self.accept(TokenKind::Comma) && self.is_operand_start() {
            operands.push(self.parse_operand()?);
        }
        Ok(operands)
    }

    /// [`Self::parse_operands`], or none if no qubit starts here.
    pub(super) fn parse_optional_operands(&mut self) -> Result<Vec<Operand>> {
        if !self.is_operand_start() {
            return Ok(Vec::new());
        }
        self.parse_operands()
    }

    /// A qubit or a register of them: `q`, `q[0]` or `$0`.
    pub(super) fn parse_operand(&mut self) -> Result<Operand> {
        if self.kind() != TokenKind::HardwareQubit {
            return self.parse_indexed_identifier();
        }
        let token = self.take();
        Ok(Operand::Identifier(get_identifier(token)))
    }

    /// A name, with its indices if it has any.
    pub(super) fn parse_indexed_identifier(&mut self) -> Result<Operand> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let mut indices = Vec::new();
        while self.kind() == TokenKind::LBracket {
            indices.push(self.parse_index_operator()?);
        }
        if indices.is_empty() {
            return Ok(Operand::Identifier(name));
        }
        Ok(Operand::IndexedIdentifier(IndexedIdentifier {
            span: self.get_span_from(start),
            name,
            indices,
        }))
    }
}
