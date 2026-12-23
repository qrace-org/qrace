// This code is part of rfqontrol.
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

//! Quantum statements: gate calls and their modifiers, measurements, resets, delays and their\noperands.

use rfqontrol_error::Result;

use crate::ast::{
    GateModifierName, Identifier, IndexedIdentifier, Measurement, Operand, QuantumCallExpression,
    QuantumGateModifier, QuantumMeasurement, StatementKind, Value,
};
use crate::lexer::TokenKind;
use crate::parser::{Base, Parser, get_span};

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
        let target = match self.accept(TokenKind::Arrow) {
            true => Some(self.parse_indexed_identifier()?),
            false => None,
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
            let mut arguments = self.parse_optional_arguments()?;
            let qubits = self.parse_optional_operands()?;
            self.end_statement("a 'gphase'")?;
            if arguments.len() != 1 {
                return Err(self.get_error(start, "'gphase' takes one argument, the phase"));
            }
            return Ok(StatementKind::QuantumPhase {
                modifiers,
                argument: arguments.remove(0),
                qubits,
            });
        }

        let name_start = self.index;
        let name = self.parse_identifier("the name of a gate")?;
        let arguments = self.parse_optional_arguments()?;
        let duration = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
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
        let measure = Measurement::QuantumCallExpression(QuantumCallExpression {
            span: self.get_span_from(name_start),
            name,
            arguments,
            qubits,
        });
        self.take();
        let target = Some(self.parse_indexed_identifier()?);
        self.end_statement("a measurement")?;
        self.check_measures_outside_a_gate(start)?;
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
            let takes_argument = match modifier {
                GateModifierName::Inv => false,
                GateModifierName::Pow => true,
                _ => self.kind() == TokenKind::LParen,
            };
            let argument = match takes_argument {
                true => {
                    self.expect(TokenKind::LParen, &format!("'(' after '{keyword}'"))?;
                    let argument = self.parse_expression()?;
                    self.expect(TokenKind::RParen, "')'")?;
                    Some(argument)
                }
                false => None,
            };
            self.expect(TokenKind::At, &format!("'@' after '{keyword}'"))?;
            modifiers.push(QuantumGateModifier {
                span: self.get_span_from(start),
                modifier,
                argument,
            });
        }
    }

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

    pub(super) fn parse_optional_operands(&mut self) -> Result<Vec<Operand>> {
        match self.is_operand_start() {
            true => self.parse_operands(),
            false => Ok(Vec::new()),
        }
    }

    /// A qubit or a register of them: `q`, `q[0]` or `$0`.
    pub(super) fn parse_operand(&mut self) -> Result<Operand> {
        if self.kind() != TokenKind::HardwareQubit {
            return self.parse_indexed_identifier();
        }
        let token = self.take();
        Ok(Operand::Identifier(Identifier {
            span: get_span(&token, &token),
            name: token.text,
        }))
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
