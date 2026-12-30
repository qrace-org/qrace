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

//! Gates, phases, resets, delays and barriers on qubits.

use crate::error::{Detail, ErrorKind, Result};
use crate::qasm::ast::{Expression, Identifier, Operand, QuantumGateModifier, Span};

use super::timing::Delay;
use super::{
    Call, Converter, expand, gates, get_angles, get_arity_error, get_count, get_error,
    get_repeated, get_sizes_differ, in_gate,
};
use crate::schedule::gate::{DeviceOverrides, GateOperation, QubitsGate};
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::{Operation, ReferencePoint, Schedule};

const HADAMARD: &str = "h";
/// The label, inside a schedule of operations done together, of the one the others start with.
const FIRST_LABEL: &str = "0";

impl Converter<'_> {
    pub(super) fn add_gate_statement(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        qubits: &[Operand],
    ) -> Result<()> {
        if self.add_by_calibration(span, modifiers, name, arguments, qubits)? {
            return Ok(());
        }
        if modifiers.is_empty() && self.is_added_as_written(&name.name) {
            return self.add_gate(name, arguments, qubits);
        }
        let file = self.file.clone();
        let call = Call {
            span,
            modifiers,
            name: Some(name),
            arguments,
            file: file.as_deref(),
        };
        self.add_expanded(&call, qubits)
    }

    /// Whether a gate without modifiers is added as it is, and not worked out as other gates
    /// first. A name that no gate has is added so too, which refuses it.
    fn is_added_as_written(&self, gate: &str) -> bool {
        if self.definitions.contains_key(gate) {
            return false;
        }
        gates::get_angle_count(gate).is_some()
            || gates::is_on_two_qubits(gate)
            || expand::get_counts(gate).is_none()
            || self.is_native_swap(gate)
    }

    /// `gphase`, with the modifiers and the qubits it has.
    pub(super) fn add_phase(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        argument: &Expression,
        qubits: &[Operand],
    ) -> Result<()> {
        if modifiers.is_empty() && qubits.is_empty() {
            // A global phase changes nothing that is measured.
            return self.variables.get_angle(argument).map(|_| ());
        }
        let file = self.file.clone();
        let call = Call {
            span,
            modifiers,
            name: None,
            arguments: std::slice::from_ref(argument),
            file: file.as_deref(),
        };
        self.add_expanded(&call, qubits)
    }

    pub(super) fn add_reset(&mut self, span: Span, qubits: &Operand) -> Result<()> {
        let qubits = self.registers.get_qubits(qubits, &self.variables)?;
        if self.has_calibrated_reset() {
            return self.add_calibrated_reset(span, &qubits);
        }
        // By a device's rules, each qubit is reset on its own.
        let qubits_per_reset = match self.get_rules() {
            Some(_) => 1,
            None => qubits.len().max(1),
        };
        for qubits in qubits.chunks(qubits_per_reset) {
            let reset = GateOperation::Reset(QubitsGate {
                qubits: qubits.to_vec(),
                device_overrides: DeviceOverrides::new(),
            });
            self.tracks.add(&mut self.schedule, Some(qubits), reset);
        }
        Ok(())
    }

    pub(super) fn add_delay_statement(
        &mut self,
        duration: &Expression,
        qubits: &[Operand],
    ) -> Result<()> {
        let duration = match self.get_delay(duration)? {
            Delay::Waited(seconds) => seconds,
            Delay::Stretched(delay) => {
                let qubits = self.get_all_qubits(qubits)?;
                self.tracks
                    .add(&mut self.schedule, qubits.as_deref(), delay);
                return Ok(());
            }
        };
        let qubits = self.get_all_qubits(qubits)?;
        if self.add_delay_on_grid(duration, qubits.as_deref()) {
            return Ok(());
        }
        if duration > 0.0 {
            let idle = PulseOperation::IdlePulse { duration };
            self.tracks.add(&mut self.schedule, qubits.as_deref(), idle);
        } else if let Some(qubits) = &qubits
            && self.timed_depth > 0
        {
            self.tracks.touch(qubits);
        }
        Ok(())
    }

    pub(super) fn add_barrier(&mut self, qubits: &[Operand]) -> Result<()> {
        let qubits = self.get_all_qubits(qubits)?;
        self.tracks.barrier(qubits.as_deref());
        Ok(())
    }

    /// The qubits of a statement that may name none, which is then on every qubit: none.
    pub(super) fn get_all_qubits(&mut self, operands: &[Operand]) -> Result<Option<Vec<String>>> {
        if operands.is_empty() {
            return Ok(None);
        }
        let mut qubits = Vec::new();
        for operand in operands {
            qubits.extend(self.registers.get_qubits(operand, &self.variables)?);
        }
        Ok(Some(qubits))
    }

    pub(super) fn add_gate(
        &mut self,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        if gates::is_on_two_qubits(gate) || self.is_native_swap(gate) {
            return self.add_two_qubit_gate(name, arguments, operands);
        }
        let operand = get_one_qubit_operand(name, arguments, operands)?;
        let angles =
            get_angles(arguments, &self.variables).map_err(|error| in_gate(error, gate))?;
        let qubits = self.registers.get_qubits(operand, &self.variables)?;
        // A gate on a register is the gate on each of its qubits, which do not wait for one
        // another.
        for qubit in &qubits {
            self.add_one_qubit_gate(gate, &angles, qubit);
        }
        Ok(())
    }

    pub(super) fn add_one_qubit_gate(&mut self, gate: &str, angles: &[f64], qubit: &String) {
        let on_qubit = std::slice::from_ref(qubit);
        let operations = if let Some(native) = self.get_native_gates(gate, angles, qubit) {
            native
        } else if gate == HADAMARD {
            vec![GateOperation::H(QubitsGate {
                qubits: on_qubit.to_vec(),
                device_overrides: DeviceOverrides::new(),
            })]
        } else {
            gates::get_gates(gate, angles, qubit)
        };
        for operation in operations {
            self.tracks
                .add(&mut self.schedule, Some(on_qubit), operation);
        }
    }

    /// Adds a gate on a control and a target qubit; on registers, on each pair in turn.
    pub(super) fn add_two_qubit_gate(
        &mut self,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        let (control, target) = get_control_and_target(name, arguments, operands)?;
        let controls = self.registers.get_qubits(control, &self.variables)?;
        let targets = self.registers.get_qubits(target, &self.variables)?;
        let pair_count = get_pair_count(name, controls.len(), targets.len())?;
        // One qubit goes with each qubit of the register on the other side.
        let get_qubit = |qubits: &[String], pair: usize| qubits[pair % qubits.len()].clone();
        for pair in 0..pair_count {
            let (control, target) = (get_qubit(&controls, pair), get_qubit(&targets, pair));
            if control == target {
                let message = format!("'{gate}' is on one qubit twice");
                let detail = get_repeated(gate, &control);
                return Err(
                    get_error(ErrorKind::InvalidInput, name.span, &message).with_detail(detail)
                );
            }
            if self.add_native_two_qubit_gate(gate, &control, &target) {
                continue;
            }
            let operation = gates::get_two_qubit_gate(gate, &control, &target);
            self.tracks
                .add(&mut self.schedule, Some(&[control, target]), operation);
        }
        Ok(())
    }

    /// Adds gates that start at the same time, when all of `busy` are free; what is added next
    /// on any of them starts when all the gates have ended. Each names its own point, so that
    /// they start together however the schedule is compiled.
    pub(super) fn add_together(
        &mut self,
        span: Span,
        busy: &[String],
        mut gates: Vec<GateOperation>,
    ) {
        if gates.len() == 1 {
            self.tracks
                .add(&mut self.schedule, Some(busy), gates.remove(0));
            return;
        }
        let name = format!("line {}, column {}", span.start_line, span.start_column + 1);
        let mut together = Schedule::new(&name, 1);
        for (index, gate) in gates.into_iter().enumerate() {
            let schedulable = together.add(gate);
            if index == 0 {
                schedulable.label = Some(FIRST_LABEL.to_owned());
            } else {
                schedulable.ref_op = Some(FIRST_LABEL.to_owned());
                schedulable.ref_pt = Some(ReferencePoint::Start);
                schedulable.ref_pt_new = Some(ReferencePoint::Start);
            }
        }
        self.tracks
            .add(&mut self.schedule, Some(busy), Operation::from(together));
    }
}

/// The operand of a gate on one qubit that is written without modifiers, which is checked to
/// be a gate there is, with the angles it takes.
fn get_one_qubit_operand<'a>(
    name: &Identifier,
    arguments: &[Expression],
    operands: &'a [Operand],
) -> Result<&'a Operand> {
    let gate = name.name.as_str();
    let Some(angle_count) = gates::get_angle_count(gate) else {
        let message = format!("there is no gate named '{gate}'");
        let detail = Detail::UnknownGate {
            name: gate.to_owned(),
        };
        return Err(get_error(ErrorKind::InvalidInput, name.span, &message).with_detail(detail));
    };
    let get_wrong = |message: &str| {
        let (takes, given) = ((angle_count, 1), (arguments.len(), operands.len()));
        get_arity_error(name.span, gate, takes, given, message)
    };
    if arguments.len() != angle_count {
        let message = format!(
            "'{gate}' takes {}, not {}",
            get_count(angle_count, "angle", "angles"),
            arguments.len()
        );
        return Err(get_wrong(&message));
    }
    let [operand] = operands else {
        let message = format!(
            "'{gate}' is on one qubit, or on each qubit of one register, not on {} operands",
            operands.len()
        );
        return Err(get_wrong(&message));
    };
    Ok(operand)
}

/// The two operands of a gate on a control and a target qubit, which takes no angle.
fn get_control_and_target<'a>(
    name: &Identifier,
    arguments: &[Expression],
    operands: &'a [Operand],
) -> Result<(&'a Operand, &'a Operand)> {
    let gate = name.name.as_str();
    let get_wrong = |message: &str| {
        let given = (arguments.len(), operands.len());
        get_arity_error(name.span, gate, (0, 2), given, message)
    };
    if !arguments.is_empty() {
        let message = format!("'{gate}' takes 0 angles, not {}", arguments.len());
        return Err(get_wrong(&message));
    }
    let [control, target] = operands else {
        let message = format!(
            "'{gate}' is on a control and a target qubit, not on {}",
            get_count(operands.len(), "operand", "operands")
        );
        return Err(get_wrong(&message));
    };
    Ok((control, target))
}

/// How many pairs a gate on two registers is on: each register has that many qubits, or one.
fn get_pair_count(name: &Identifier, control_count: usize, target_count: usize) -> Result<usize> {
    let gate = name.name.as_str();
    let pair_count = control_count.max(target_count);
    let is_uneven = |count: usize| count != pair_count && count != 1;
    if !is_uneven(control_count) && !is_uneven(target_count) {
        return Ok(pair_count);
    }
    let message = format!(
        "'{gate}' is on registers of {control_count} and {target_count} qubits; they have as \
         many, or one is one qubit"
    );
    let detail = get_sizes_differ(gate, [control_count, target_count].into_iter());
    let error = get_error(ErrorKind::InvalidInput, name.span, &message);
    Err(error.with_detail(detail))
}
