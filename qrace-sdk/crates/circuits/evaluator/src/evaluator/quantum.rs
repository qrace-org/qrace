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

use std::collections::BTreeSet;
use std::rc::Rc;

use rfqontrol_error::{Error, Result};
use rfqontrol_qasm::ast::{
    Expression, ExpressionKind, GateModifierName, Identifier, IndexElement, IndexItem,
    IndexedIdentifier, Measurement, Operand, QuantumGateModifier, Span,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluation::{Gate, Instruction, get_names, get_size};
use crate::evaluator::expressions::Range;
use crate::evaluator::{Definition, Evaluator, Flow, MAX_DEPTH, refuse};
use crate::modifiers::{Modifier, count_controls, modify};
use crate::scopes::{Binding, Members};
use crate::standard_gates::{StandardGate, get_operation, get_standard_gate};
use crate::values::{MAX_BITS, Value, ValueType};

const PHASE_NAME: &str = "gphase";
/// The most bits that are read as one number.
const MAX_BITS_IN_NUMBER: usize = MAX_BITS as usize;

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

impl Evaluator<'_> {
    /// `name(arguments) operands;`, once, or once for each member of the registers among
    /// its operands.
    ///
    /// Under modifiers, as `ctrl @ name(arguments) operands;`, the first operands are the
    /// qubits the modifiers take as controls.
    pub(super) fn apply_gate(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let params = self.get_params(arguments)?;
        let modifiers = self.get_modifiers(modifiers)?;
        let selections = self.select_all(operands, Kind::Qubit)?;
        let callee = self.find_gate(name)?;
        let control_count = count_controls(&modifiers);
        check_counts(name, &callee, params.len(), selections.len(), control_count)?;
        for qubits in spread(span, &selections)? {
            self.check_are_distinct(span, &name.name, &qubits)?;
            if modifiers.is_empty() {
                self.apply_to_qubits(span, &callee, &params, &qubits)?;
                continue;
            }
            let (controls, gate_qubits) = qubits.split_at(control_count);
            let gate = self.record_gate(span, &callee, &params, gate_qubits)?;
            self.add_modified(span, gate, &modifiers, controls)?;
        }
        Ok(())
    }

    /// `gphase(angle);`, or under modifiers `ctrl @ gphase(angle) operands;`
    pub(super) fn add_global_phase(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        angle: &Expression,
        operands: &[Operand],
    ) -> Result<()> {
        let angle = self.get_float(angle)?;
        let modifiers = self.get_modifiers(modifiers)?;
        let selections = self.select_all(operands, Kind::Qubit)?;
        check_phase_qubits(span, count_controls(&modifiers), selections.len())?;
        for controls in spread(span, &selections)? {
            self.check_are_distinct(span, PHASE_NAME, &controls)?;
            let phase = vec![Instruction::GlobalPhase { angle }];
            self.add_modified(span, phase, &modifiers, &controls)?;
        }
        Ok(())
    }

    /// `measure qubits -> target;`, or without a target.
    pub(super) fn measure(
        &mut self,
        span: Span,
        measurement: &Measurement,
        target: Option<&Operand>,
    ) -> Result<()> {
        if let Some((variable, bit_count)) = self.find_block_bits(target) {
            let value = self.measure_to_value(span, measurement, Some(bit_count))?;
            self.set_variable(&variable, value);
            return Ok(());
        }
        let qubits = self.select_measured(span, measurement)?;
        let clbits = self.select_targets(span, target, qubits.len())?;
        for (qubit, clbit) in qubits.into_iter().zip(clbits) {
            self.measure_qubit(span, qubit, clbit)?;
        }
        Ok(())
    }

    /// Measures qubits, and gives what they were as one number, the first its lowest bit.
    /// `bit_count` is how many bits of a block they go into, and is none for a `return`.
    ///
    /// Such bits are in no register, so there is nowhere to write down that they were
    /// measured into: this is done only where there is a device.
    pub(super) fn measure_to_value(
        &mut self,
        span: Span,
        measurement: &Measurement,
        bit_count: Option<u32>,
    ) -> Result<Value> {
        let qubits = self.select_measured(span, measurement)?;
        check_measured_count(span, qubits.len(), bit_count)?;
        let Some(device) = self.device.as_mut() else {
            self.is_run_needed = true;
            let message = "this measures into a bit that is in no register of the program, \
                           which is known only in a run";
            return Err(get_unsupported(span, message));
        };
        let mut number = 0;
        for (place, qubit) in qubits.iter().enumerate() {
            number |= i64::from(device.measure(*qubit)) << place;
        }
        Ok(Value::Integer(number))
    }

    /// The qubits an operand names: `q`, `q[0]` or `q[0:1]`.
    pub(super) fn select_qubits(&mut self, operand: &Operand) -> Result<Vec<usize>> {
        Ok(self.select(operand, Kind::Qubit)?.indices)
    }

    /// The bits an operand names: `c`, `c[0]` or `c[0:1]`.
    pub(super) fn select_clbits(&mut self, operand: &Operand) -> Result<Vec<usize>> {
        Ok(self.select(operand, Kind::Clbit)?.indices)
    }

    /// The bits of a register that an index picks.
    pub(super) fn select_clbit_members(
        &mut self,
        register: &Identifier,
        index: &IndexElement,
    ) -> Result<Vec<usize>> {
        let members = self.find_members(register, Kind::Clbit)?.clone();
        Ok(self.select_members(register, &members, index)?.indices)
    }

    /// Some bits as one number, the first of them its lowest bit.
    pub(super) fn read_clbits(&mut self, span: Span, clbits: &[usize]) -> Result<Value> {
        if clbits.len() > MAX_BITS_IN_NUMBER {
            let message = format!("more than {MAX_BITS_IN_NUMBER} bits are not read as one number");
            return Err(get_invalid(span, message));
        }
        let mut number = 0;
        for (place, clbit) in clbits.iter().enumerate() {
            let Some(is_one) = self.clbits[*clbit] else {
                return Err(self.refuse_measured_bit(span, *clbit));
            };
            number |= i64::from(is_one) << place;
        }
        Ok(Value::Integer(number))
    }

    /// Gives some bits the bits of a number, the first of them its lowest bit.
    pub(super) fn write_clbits(
        &mut self,
        span: Span,
        clbits: &[usize],
        value: Value,
    ) -> Result<()> {
        let number = get_bits_number(span, value, clbits.len())?;
        for (place, clbit) in clbits.iter().enumerate() {
            let is_one = number >> place & 1 == 1;
            self.clbits[*clbit] = Some(is_one);
            let instruction = Instruction::SetClbit {
                clbit: *clbit,
                value: is_one,
            };
            self.perform(span, instruction)?;
        }
        Ok(())
    }

    /// `reset qubits;`
    pub(super) fn reset(&mut self, span: Span, operand: &Operand) -> Result<()> {
        self.check_is_outside_gates(span, "a qubit is reset")?;
        for qubit in self.select(operand, Kind::Qubit)?.indices {
            self.perform(span, Instruction::Reset { qubit })?;
        }
        Ok(())
    }

    /// `barrier qubits;`, or `barrier;` for every qubit.
    pub(super) fn add_barrier(&mut self, span: Span, operands: &[Operand]) -> Result<()> {
        let qubits = self.select_each_once(operands)?;
        self.perform(span, Instruction::Barrier { qubits })
    }

    /// The qubits operands name, each once, or every qubit of the program where there are
    /// no operands.
    pub(super) fn select_each_once(&mut self, operands: &[Operand]) -> Result<Vec<usize>> {
        if operands.is_empty() {
            return Ok((0..get_size(&self.qregs)).collect());
        }
        let mut qubits = Vec::new();
        for selection in self.select_all(operands, Kind::Qubit)? {
            for qubit in selection.indices {
                if !qubits.contains(&qubit) {
                    qubits.push(qubit);
                }
            }
        }
        Ok(qubits)
    }

    /// `let name = value;`: another name for qubits or bits the program has, or for several
    /// of them joined by `++`.
    pub(super) fn declare_alias(&mut self, name: &Identifier, value: &Expression) -> Result<()> {
        self.check_is_outside_gates(name.span, "an alias is declared")?;
        let kind = self.get_aliased_kind(value);
        let selection = self.select_aliased(value, kind)?;
        if has_repeated(&selection.indices) {
            let message = format!(
                "the alias '{}' has the same {} twice",
                name.name,
                describe(kind)
            );
            return Err(get_invalid(value.span, message));
        }
        let members = Members {
            indices: selection.indices,
            is_indexed: !selection.is_single,
        };
        let binding = match kind {
            Kind::Qubit => Binding::Qubits(members),
            Kind::Clbit => Binding::Clbits(members),
        };
        self.declare(name, binding)
    }

    /// Measures one qubit. On a device the bit has what the device measured. With none the
    /// measurement is written down, and the bit is not known.
    fn measure_qubit(&mut self, span: Span, qubit: usize, clbit: Option<usize>) -> Result<()> {
        let measured = match self.device.as_mut() {
            Some(device) => Some(device.measure(qubit)),
            None => {
                self.write_down(span, Instruction::Measure { qubit, clbit })?;
                None
            }
        };
        if let Some(clbit) = clbit {
            self.clbits[clbit] = measured;
        }
        Ok(())
    }

    /// The qubits a measurement is of.
    fn select_measured(&mut self, span: Span, measurement: &Measurement) -> Result<Vec<usize>> {
        let Measurement::QuantumMeasurement(measurement) = measurement else {
            return refuse(span, "a measurement that a calibration defines");
        };
        self.check_is_outside_gates(span, "a qubit is measured")?;
        Ok(self.select(&measurement.qubit, Kind::Qubit)?.indices)
    }

    /// The bits of a block that the target of a measurement names, if it names some: their
    /// name, and how many they are.
    fn find_block_bits(&self, target: Option<&Operand>) -> Option<(Identifier, u32)> {
        let Some(Operand::Identifier(name)) = target else {
            return None;
        };
        match self.scopes.get(&name.name) {
            Some(Binding::Variable {
                value_type: ValueType::Bits { count },
                ..
            }) => Some((name.clone(), *count)),
            _ => None,
        }
    }

    /// Notes that the program reads a bit that only a run gives a value, and gives the error
    /// that says so.
    fn refuse_measured_bit(&mut self, span: Span, clbit: usize) -> Error {
        self.is_run_needed = true;
        self.unknown_clbit = Some(clbit);
        let message = "this reads a bit whose value is known only in a run, and so is what \
                       depends on it";
        get_unsupported(span, message)
    }

    fn select_aliased(&mut self, value: &Expression, kind: Kind) -> Result<Selection> {
        if let ExpressionKind::Concatenation { lhs, rhs } = &value.kind {
            let mut indices = self.select_aliased(lhs, kind)?.indices;
            indices.extend(self.select_aliased(rhs, kind)?.indices);
            return Ok(Selection {
                indices,
                is_single: false,
            });
        }
        let Some(operand) = get_operand(value) else {
            let message = "an alias is of qubits or bits by their names: let pair = q[0:1];";
            return Err(get_invalid(value.span, message));
        };
        self.select(&operand, kind)
    }

    /// Whether an alias is of qubits or of bits: what the first name in it is.
    fn get_aliased_kind(&self, value: &Expression) -> Kind {
        match &value.kind {
            ExpressionKind::Concatenation { lhs, .. } => self.get_aliased_kind(lhs),
            ExpressionKind::IndexExpression { collection, .. } => self.get_aliased_kind(collection),
            ExpressionKind::Identifier { name } => match self.scopes.get(name) {
                Some(Binding::Clbits(_)) => Kind::Clbit,
                _ => Kind::Qubit,
            },
            _ => Kind::Qubit,
        }
    }

    fn get_modifiers(&mut self, modifiers: &[QuantumGateModifier]) -> Result<Vec<Modifier>> {
        let mut evaluated = Vec::with_capacity(modifiers.len());
        for modifier in modifiers {
            evaluated.push(self.get_modifier(modifier)?);
        }
        Ok(evaluated)
    }

    fn get_modifier(&mut self, modifier: &QuantumGateModifier) -> Result<Modifier> {
        match modifier.modifier {
            GateModifierName::Inv => Ok(Modifier::Inverse),
            GateModifierName::Pow => Ok(Modifier::Power(self.get_exponent(modifier)?)),
            GateModifierName::Ctrl => Ok(Modifier::Control {
                count: self.get_control_count(modifier)?,
                is_open: false,
            }),
            GateModifierName::Negctrl => Ok(Modifier::Control {
                count: self.get_control_count(modifier)?,
                is_open: true,
            }),
        }
    }

    /// The power of `pow(power) @`.
    fn get_exponent(&mut self, modifier: &QuantumGateModifier) -> Result<f64> {
        let Some(argument) = &modifier.argument else {
            let message = "pow takes the power a gate is raised to: pow(2)";
            return Err(get_invalid(modifier.span, message));
        };
        self.get_float(argument)
    }

    /// How many qubits `ctrl(count) @` takes: one where no count is written.
    fn get_control_count(&mut self, modifier: &QuantumGateModifier) -> Result<usize> {
        let Some(argument) = &modifier.argument else {
            return Ok(1);
        };
        let count = self.get_integer(argument)?;
        match usize::try_from(count) {
            Ok(count) if count > 0 => Ok(count),
            _ => {
                let message = format!("a gate is controlled by 1 qubit or more, and not {count}");
                Err(get_invalid(modifier.span, message))
            }
        }
    }

    /// What a gate comes to on its own, kept in a list and not yet done: its modifiers are
    /// to change it first.
    fn record_gate(
        &mut self,
        span: Span,
        callee: &Callee,
        params: &[f64],
        qubits: &[usize],
    ) -> Result<Vec<Instruction>> {
        self.recordings.push(Vec::new());
        let applied = self.apply_to_qubits(span, callee, params, qubits);
        let recorded = self.recordings.pop().unwrap_or_default();
        applied?;
        Ok(recorded)
    }

    /// Does what instructions come to under modifiers.
    fn add_modified(
        &mut self,
        span: Span,
        instructions: Vec<Instruction>,
        modifiers: &[Modifier],
        controls: &[usize],
    ) -> Result<()> {
        let limit = self.limits.instructions;
        let modified = modify(instructions, modifiers, controls, limit)
            .map_err(|fault| get_unsupported(span, fault))?;
        for instruction in modified {
            self.perform(span, instruction)?;
        }
        Ok(())
    }

    fn get_params(&mut self, arguments: &[Expression]) -> Result<Vec<f64>> {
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
        if self.calibrated.contains(&name.name) {
            let message = format!(
                "the gate '{}' has only a defcal, which says how it is played and not what it \
                 does: a gate definition says that",
                name.name
            );
            return Err(get_unsupported(name.span, message));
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
            open_controls: Vec::new(),
            targets: targets.to_vec(),
            operation,
        };
        self.perform(span, Instruction::Gate(gate))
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
        if self.gate_depth == MAX_DEPTH {
            let message = format!(
                "gates apply gates more than {MAX_DEPTH} deep: one of them may apply itself"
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
        self.scopes.enter_body();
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
        &mut self,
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

    fn select_all(&mut self, operands: &[Operand], kind: Kind) -> Result<Vec<Selection>> {
        let mut selections = Vec::with_capacity(operands.len());
        for operand in operands {
            selections.push(self.select(operand, kind)?);
        }
        Ok(selections)
    }

    /// The qubits or bits an operand names.
    fn select(&mut self, operand: &Operand, kind: Kind) -> Result<Selection> {
        let (name, indices) = split_operand(operand);
        // A copy, so that the index can be worked out while `self` is changed by it.
        let members = self.find_members(name, kind)?.clone();
        match indices {
            [] => Ok(Selection {
                indices: members.indices,
                is_single: !members.is_indexed,
            }),
            [index] if members.is_indexed => self.select_members(name, &members, index),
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
            (
                Some(Binding::Variable {
                    value_type: ValueType::Bits { .. },
                    ..
                }),
                Kind::Clbit,
            ) => {
                return refuse(name.span, "a member of the bits a block declares");
            }
            (Some(_), _) => format!("'{}' is not a {}", name.name, describe(kind)),
            (None, _) => format!("there is no {} named '{}'", describe(kind), name.name),
        };
        Err(get_invalid(name.span, message))
    }

    /// The members of a register that an index picks: `[1]`, `[0:2]` or `[{0, 2}]`.
    fn select_members(
        &mut self,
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
        &mut self,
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

/// A value as the number whose bits are given to `bit_count` bits. A number below zero is
/// what `~` makes of bits: its lowest bits are the ones given.
fn get_bits_number(span: Span, value: Value, bit_count: usize) -> Result<i64> {
    let number = match value {
        Value::Integer(number) => number,
        Value::Boolean(flag) => i64::from(flag),
        Value::Float(_) => return Err(get_invalid(span, "a float is not given to bits")),
        Value::Duration(_) => return Err(get_invalid(span, "a duration is not given to bits")),
    };
    let fits = number < 0 || bit_count >= MAX_BITS_IN_NUMBER || number >> bit_count == 0;
    if !fits {
        let message = format!("{number} does not fit in {bit_count} bits");
        return Err(get_invalid(span, message));
    }
    Ok(number)
}

/// Checks that measured qubits are as many as the bits they go into, or, where none are
/// named, few enough to be one number.
fn check_measured_count(span: Span, qubit_count: usize, bit_count: Option<u32>) -> Result<()> {
    let message = match bit_count {
        Some(bit_count) if qubit_count != bit_count as usize => {
            format!("{qubit_count} qubits are measured into {bit_count} bits")
        }
        None if qubit_count > MAX_BITS_IN_NUMBER => {
            format!("more than {MAX_BITS_IN_NUMBER} qubits are not measured into one number")
        }
        _ => return Ok(()),
    };
    Err(get_invalid(span, message))
}

/// An expression that names qubits or bits, as the operand a gate would have: `q`, `q[0]`
/// or `q[0:1]`.
pub(super) fn get_operand(expression: &Expression) -> Option<Operand> {
    match &expression.kind {
        ExpressionKind::Identifier { name } => Some(Operand::Identifier(Identifier {
            span: expression.span,
            name: name.clone(),
        })),
        ExpressionKind::IndexExpression { collection, index } => {
            let Operand::Identifier(name) = get_operand(collection)? else {
                return None;
            };
            Some(Operand::IndexedIdentifier(IndexedIdentifier {
                span: expression.span,
                name,
                indices: vec![index.clone()],
            }))
        }
        _ => None,
    }
}

fn split_operand(operand: &Operand) -> (&Identifier, &[IndexElement]) {
    match operand {
        Operand::Identifier(name) => (name, &[]),
        Operand::IndexedIdentifier(indexed) => (&indexed.name, &indexed.indices),
    }
}

/// Checks that a gate is given the angles it takes, and its qubits after those its modifiers
/// take as controls.
fn check_counts(
    name: &Identifier,
    callee: &Callee,
    param_count: usize,
    qubit_count: usize,
    control_count: usize,
) -> Result<()> {
    let (num_params, gate_qubits) = match callee {
        Callee::Defined(definition) => (definition.params.len(), definition.qubits.len()),
        Callee::Standard(gate) => (gate.num_params, gate.num_qubits),
    };
    let num_qubits = gate_qubits + control_count;
    if param_count == num_params && qubit_count == num_qubits {
        return Ok(());
    }
    let controlled = match control_count {
        0 => String::new(),
        _ => format!(", {control_count} of them for its modifiers to control"),
    };
    let message = format!(
        "the gate '{}' takes {num_params} angles and {num_qubits} qubits{controlled}, and is \
         given {param_count} and {qubit_count}",
        name.name
    );
    Err(get_invalid(name.span, message))
}

/// Checks that a phase is given the qubits its modifiers control, and no other.
fn check_phase_qubits(span: Span, control_count: usize, qubit_count: usize) -> Result<()> {
    if qubit_count == control_count {
        return Ok(());
    }
    let message = format!(
        "'{PHASE_NAME}' takes the {control_count} qubits its modifiers control, and is given \
         {qubit_count}"
    );
    Err(get_invalid(span, message))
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

/// Whether a qubit or a bit is among others more than once.
fn has_repeated(indices: &[usize]) -> bool {
    let mut seen = BTreeSet::new();
    // `insert` says no if the set has the number already.
    indices.iter().any(|index| !seen.insert(index))
}

fn describe(kind: Kind) -> &'static str {
    match kind {
        Kind::Qubit => "qubit",
        Kind::Clbit => "bit",
    }
}
