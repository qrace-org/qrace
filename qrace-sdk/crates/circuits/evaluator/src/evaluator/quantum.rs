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

//! Gates, measurements, resets and barriers: what a program does to its qubits.

use std::rc::Rc;

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    Expression, Identifier, IndexElement, IndexItem, Measurement, Operand, Span,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluation::{Gate, Instruction, get_names, get_size};
use crate::evaluator::expressions::Range;
use crate::evaluator::{Definition, Evaluator, Flow, MAX_GATE_DEPTH, refuse};
use crate::scopes::{Binding, Members};
use crate::standard_gates::{StandardGate, get_operation, get_standard_gate};
use crate::values::Value;

/// The qubits or bits an operand names: `q`, `q[0]` or `q[0:1]`.
struct Selection {
    indices: Vec<usize>,
    /// Whether it is one qubit or bit, and not a register of them. A gate on a register is
    /// applied to each of its members.
    is_single: bool,
}

/// What a gate's name stands for.
enum Callee {
    Defined(Rc<Definition>),
    Standard(StandardGate),
}

/// Whether an operand is to name qubits or bits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Qubit,
    Clbit,
}

impl Evaluator {
    /// `name(arguments) operands;`, once, or once for each member of the registers among
    /// its operands.
    pub(super) fn apply_gate(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let params = self.get_params(arguments)?;
        let selections = self.select_all(operands, Kind::Qubit)?;
        let callee = self.find_gate(name)?;
        check_counts(name, &callee, params.len(), selections.len())?;
        for qubits in spread(span, &selections)? {
            self.check_are_distinct(span, &name.name, &qubits)?;
            self.apply_to_qubits(span, &callee, &params, &qubits)?;
        }
        Ok(())
    }

    /// `gphase(angle);`
    pub(super) fn add_global_phase(&mut self, span: Span, angle: &Expression) -> Result<()> {
        let angle = self.get_float(angle)?;
        self.add(span, Instruction::GlobalPhase { angle })
    }

    /// `measure qubits -> target;`, or without a target.
    pub(super) fn measure(
        &mut self,
        span: Span,
        measurement: &Measurement,
        target: Option<&Operand>,
    ) -> Result<()> {
        let Measurement::QuantumMeasurement(measurement) = measurement else {
            return refuse(span, "a measurement that a calibration defines");
        };
        self.check_is_outside_gates(span, "a qubit is measured")?;
        let qubits = self.select(&measurement.qubit, Kind::Qubit)?.indices;
        let clbits = self.select_targets(span, target, qubits.len())?;
        for (qubit, clbit) in qubits.into_iter().zip(clbits) {
            self.add(span, Instruction::Measure { qubit, clbit })?;
        }
        Ok(())
    }

    /// `reset qubits;`
    pub(super) fn reset(&mut self, span: Span, operand: &Operand) -> Result<()> {
        self.check_is_outside_gates(span, "a qubit is reset")?;
        for qubit in self.select(operand, Kind::Qubit)?.indices {
            self.add(span, Instruction::Reset { qubit })?;
        }
        Ok(())
    }

    /// `barrier qubits;`, or `barrier;` for every qubit.
    pub(super) fn add_barrier(&mut self, span: Span, operands: &[Operand]) -> Result<()> {
        let mut qubits = Vec::new();
        for selection in self.select_all(operands, Kind::Qubit)? {
            for qubit in selection.indices {
                if !qubits.contains(&qubit) {
                    qubits.push(qubit);
                }
            }
        }
        if operands.is_empty() {
            qubits = (0..get_size(&self.qregs)).collect();
        }
        self.add(span, Instruction::Barrier { qubits })
    }

    fn get_params(&self, arguments: &[Expression]) -> Result<Vec<f64>> {
        let mut params = Vec::with_capacity(arguments.len());
        for argument in arguments {
            params.push(self.get_float(argument)?);
        }
        Ok(params)
    }

    /// A gate the program defines comes before a standard gate of the same name.
    fn find_gate(&self, name: &Identifier) -> Result<Callee> {
        if let Some(definition) = self.definitions.get(&name.name) {
            // A second pointer to the definition, so that its body can be run while `self` is
            // changed by it.
            return Ok(Callee::Defined(Rc::clone(definition)));
        }
        if let Some(gate) = get_standard_gate(&name.name) {
            return Ok(Callee::Standard(gate));
        }
        let message = format!("there is no gate named '{}'", name.name);
        Err(get_invalid(name.span, message))
    }

    fn apply_to_qubits(
        &mut self,
        span: Span,
        callee: &Callee,
        params: &[f64],
        qubits: &[usize],
    ) -> Result<()> {
        match callee {
            Callee::Defined(definition) => self.apply_definition(span, definition, params, qubits),
            Callee::Standard(gate) => self.apply_standard_gate(span, gate, params, qubits),
        }
    }

    fn apply_standard_gate(
        &mut self,
        span: Span,
        gate: &StandardGate,
        params: &[f64],
        qubits: &[usize],
    ) -> Result<()> {
        let Some(operation) = get_operation(gate, params) else {
            return refuse(span, "a gate that has no matrix");
        };
        let (controls, targets) = qubits.split_at(gate.num_ctrl_qubits);
        let gate = Gate {
            name: gate.name.to_owned(),
            base: gate.base.to_owned(),
            params: params.to_vec(),
            controls: controls.to_vec(),
            targets: targets.to_vec(),
            operation,
        };
        self.add(span, Instruction::Gate(gate))
    }

    /// Runs the body of a defined gate, with its angles and qubits standing for the ones it
    /// is applied to.
    fn apply_definition(
        &mut self,
        span: Span,
        definition: &Definition,
        params: &[f64],
        qubits: &[usize],
    ) -> Result<()> {
        if self.gate_depth == MAX_GATE_DEPTH {
            let message = format!(
                "gates apply gates more than {MAX_GATE_DEPTH} deep: one of them may apply itself"
            );
            return Err(get_invalid(span, message));
        }
        self.count_gate_application(span)?;
        self.enter_gate_body(definition, params, qubits);
        let flow = self.run_statements(&definition.body);
        self.leave_gate_body();
        if flow? != Flow::Next {
            let message = "the body of a gate only applies gates: it neither ends the program \
                           nor leaves a loop";
            return Err(get_invalid(span, message));
        }
        Ok(())
    }

    fn count_gate_application(&mut self, span: Span) -> Result<()> {
        if self.gate_applications == self.limits.gate_applications {
            let message = format!(
                "the program applies the gates it defines more than {} times",
                self.limits.gate_applications
            );
            return Err(get_unsupported(span, message));
        }
        self.gate_applications += 1;
        Ok(())
    }

    fn enter_gate_body(&mut self, definition: &Definition, params: &[f64], qubits: &[usize]) {
        self.scopes.enter_gate_body();
        for (name, param) in definition.params.iter().zip(params) {
            let angle = Binding::Constant(Value::Float(*param));
            self.scopes.declare(name, angle);
        }
        for (name, qubit) in definition.qubits.iter().zip(qubits) {
            let members = Members {
                indices: vec![*qubit],
                is_indexed: false,
            };
            self.scopes.declare(name, Binding::Qubits(members));
        }
        self.gate_depth += 1;
    }

    fn leave_gate_body(&mut self) {
        self.gate_depth -= 1;
        self.scopes.leave();
    }

    fn check_are_distinct(&self, span: Span, gate: &str, qubits: &[usize]) -> Result<()> {
        for (place, qubit) in qubits.iter().enumerate() {
            if qubits[..place].contains(qubit) {
                let name = &get_names(&self.qregs)[*qubit];
                let message = format!("the gate '{gate}' is on '{name}' twice");
                return Err(get_invalid(span, message));
            }
        }
        Ok(())
    }

    /// The bit each of `qubit_count` measured qubits goes into: none without a target.
    fn select_targets(
        &self,
        span: Span,
        target: Option<&Operand>,
        qubit_count: usize,
    ) -> Result<Vec<Option<usize>>> {
        let Some(target) = target else {
            return Ok(vec![None; qubit_count]);
        };
        let clbits = self.select(target, Kind::Clbit)?.indices;
        if clbits.len() != qubit_count {
            let message = format!(
                "{qubit_count} qubits are measured into {} bits",
                clbits.len()
            );
            return Err(get_invalid(span, message));
        }
        Ok(clbits.into_iter().map(Some).collect())
    }

    fn select_all(&self, operands: &[Operand], kind: Kind) -> Result<Vec<Selection>> {
        let mut selections = Vec::with_capacity(operands.len());
        for operand in operands {
            selections.push(self.select(operand, kind)?);
        }
        Ok(selections)
    }

    /// The qubits or bits an operand names.
    fn select(&self, operand: &Operand, kind: Kind) -> Result<Selection> {
        let (name, indices) = split_operand(operand);
        let members = self.find_members(name, kind)?;
        match indices {
            [] => Ok(Selection {
                indices: members.indices.clone(),
                is_single: !members.is_indexed,
            }),
            [index] if members.is_indexed => self.select_members(name, members, index),
            [_] => {
                let message = format!("'{}' is one {}, with no members", name.name, describe(kind));
                Err(get_invalid(name.span, message))
            }
            _ => refuse(name.span, "an index after an index"),
        }
    }

    fn find_members(&self, name: &Identifier, kind: Kind) -> Result<&Members> {
        let message = match (self.scopes.get(&name.name), kind) {
            (Some(Binding::Qubits(members)), Kind::Qubit) => return Ok(members),
            (Some(Binding::Clbits(members)), Kind::Clbit) => return Ok(members),
            (Some(_), _) => format!("'{}' is not a {}", name.name, describe(kind)),
            (None, _) => format!("there is no {} named '{}'", describe(kind), name.name),
        };
        Err(get_invalid(name.span, message))
    }

    /// The members of a register that an index picks: `[1]`, `[0:2]` or `[{0, 2}]`.
    fn select_members(
        &self,
        name: &Identifier,
        members: &Members,
        index: &IndexElement,
    ) -> Result<Selection> {
        let size = members.indices.len();
        let (positions, is_single) = self.get_positions(name, index, size)?;
        let mut indices = Vec::with_capacity(positions.len());
        for position in positions {
            let place = get_place(name, position, size)?;
            indices.push(members.indices[place]);
        }
        Ok(Selection { indices, is_single })
    }

    /// The positions an index names in a register of `size`, and whether it names just one.
    fn get_positions(
        &self,
        name: &Identifier,
        index: &IndexElement,
        size: usize,
    ) -> Result<(Vec<i64>, bool)> {
        match index {
            IndexElement::Items(items) => match items.as_slice() {
                [IndexItem::Expression(position)] => Ok((vec![self.get_integer(position)?], true)),
                [IndexItem::RangeDefinition(range)] => {
                    let last = size as i64 - 1;
                    let range = self.get_range(range, Some(0), Some(last))?;
                    Ok((list_positions(name, &range, size)?, false))
                }
                _ => refuse(name.span, "an index of several parts"),
            },
            IndexElement::DiscreteSet(set) => {
                let mut positions = Vec::with_capacity(set.values.len());
                for position in &set.values {
                    positions.push(self.get_integer(position)?);
                }
                Ok((positions, false))
            }
        }
    }
}

/// The positions a range names in a register of `size`. A range of more positions than the
/// register has members is refused before it is listed.
fn list_positions(name: &Identifier, range: &Range, size: usize) -> Result<Vec<i64>> {
    if range.count > size as u64 {
        let message = format!(
            "'{}' has {size} members, and the index names {}",
            name.name, range.count
        );
        return Err(get_invalid(name.span, message));
    }
    Ok((0..range.count).map(|place| range.get(place)).collect())
}

fn split_operand(operand: &Operand) -> (&Identifier, &[IndexElement]) {
    match operand {
        Operand::Identifier(name) => (name, &[]),
        Operand::IndexedIdentifier(indexed) => (&indexed.name, &indexed.indices),
    }
}

fn check_counts(
    name: &Identifier,
    callee: &Callee,
    param_count: usize,
    qubit_count: usize,
) -> Result<()> {
    let (num_params, num_qubits) = match callee {
        Callee::Defined(definition) => (definition.params.len(), definition.qubits.len()),
        Callee::Standard(gate) => (gate.num_params, gate.num_qubits),
    };
    if param_count == num_params && qubit_count == num_qubits {
        return Ok(());
    }
    let message = format!(
        "the gate '{}' takes {num_params} angles and {num_qubits} qubits, and is given \
         {param_count} and {qubit_count}",
        name.name
    );
    Err(get_invalid(name.span, message))
}

/// The qubits of each time a gate is applied. A gate on single qubits is applied once. One on
/// registers is applied to their first members, then their second, and so on, each time with
/// the single qubits it also names.
fn spread(span: Span, selections: &[Selection]) -> Result<Vec<Vec<usize>>> {
    let times = get_times_applied(span, selections)?;
    let mut applications = Vec::with_capacity(times);
    for time in 0..times {
        let mut qubits = Vec::with_capacity(selections.len());
        for selection in selections {
            let place = if selection.is_single { 0 } else { time };
            qubits.push(selection.indices[place]);
        }
        applications.push(qubits);
    }
    Ok(applications)
}

fn get_times_applied(span: Span, selections: &[Selection]) -> Result<usize> {
    let mut times = None;
    for selection in selections {
        if selection.is_single {
            continue;
        }
        let size = selection.indices.len();
        if times.is_some_and(|other| other != size) {
            let message = "a gate is on registers of different sizes";
            return Err(get_invalid(span, message));
        }
        times = Some(size);
    }
    Ok(times.unwrap_or(1))
}

/// A position in a register as a place in it: one below zero counts from the end.
fn get_place(name: &Identifier, position: i64, size: usize) -> Result<usize> {
    let from_start = if position < 0 {
        position + size as i64
    } else {
        position
    };
    match usize::try_from(from_start) {
        Ok(place) if place < size => Ok(place),
        _ => {
            let message = format!("'{}' has {size} members, and none at {position}", name.name);
            Err(get_invalid(name.span, message))
        }
    }
}

fn describe(kind: Kind) -> &'static str {
    match kind {
        Kind::Qubit => "qubit",
        Kind::Clbit => "bit",
    }
}
