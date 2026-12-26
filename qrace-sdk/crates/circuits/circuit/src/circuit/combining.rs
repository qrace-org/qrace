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

//! Circuits made of others: one after another, undone, controlled and repeated.

use alqontrol_evaluator::{Evaluation, Register, evaluate_after_another, get_standard_gate};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::StatementKind;

use super::size::get_wires;
use super::{QuantumCircuit, check_fits, get_invalid, get_operand, get_register};
use crate::rewriting::{add_controls, get_inverse, place};
use crate::writing::{HARDWARE_QUBIT, get_statements};

const CONTROLS_NAME: &str = "control";
const TARGETS_NAME: &str = "q";
/// How many instructions a circuit has at most after it is repeated.
const MAX_REPEATED: usize = 1_000_000;
/// How many qubits the instructions of a circuit are on at most, added up, after it is repeated
/// or controlled. They take about 1 GB as statements.
const MAX_OPERANDS: usize = 4_000_000;

impl QuantumCircuit {
    /// This circuit with another after it, whose qubit `n` is the `n`th of `qubits` and whose
    /// bit `n` is the `n`th of `clbits`. With none given, they are the first of this one's.
    ///
    /// This circuit's program stays as it is. The other's is written as the instructions it
    /// comes to, so its parameters need values. An `end` in this one's program, after which
    /// nothing is done, is refused, and so are calibrations in the other's.
    pub fn compose(&self, other: &Self, qubits: &[usize], clbits: &[usize]) -> Result<Self> {
        self.check_defines_no_standard_gate()?;
        other.check_has_no_calibrations()?;
        let qubits = get_places(qubits, other.num_qubits(), "qubits")?;
        let clbits = get_places(clbits, other.num_clbits(), "bits")?;
        for qubit in &qubits {
            get_operand(&self.qregs, *qubit, "qubit")?;
        }
        for clbit in &clbits {
            get_operand(&self.cregs, *clbit, "bit")?;
        }
        let registers = Evaluation {
            qregs: self.qregs.clone(),
            cregs: self.cregs.clone(),
            instructions: Vec::new(),
        };
        let mut composed = self.clone();
        for instruction in &other.evaluate_after_another()?.instructions {
            let placed = place(instruction, &qubits, &clbits);
            for statement in get_statements(&placed, &registers)? {
                composed.add(statement)?;
            }
        }
        Ok(composed)
    }

    /// The circuit that undoes this one: the inverse of each gate, the last first. One that
    /// measures, resets, sets a bit or has an `if` on what it measures cannot be undone.
    pub fn inverse(&self) -> Result<Self> {
        self.check_has_no_calibrations()?;
        let mut evaluation = self.evaluate()?;
        let mut inverses = Vec::with_capacity(evaluation.instructions.len());
        for instruction in evaluation.instructions.iter().rev() {
            inverses.push(get_inverse(instruction)?);
        }
        evaluation.instructions = inverses;
        Self::from_evaluation(&evaluation)
    }

    /// The circuit that does what this one does where `num_ctrl_qubits` more qubits are all 1.
    /// They are its first qubits, in a register `control`.
    pub fn control(&self, num_ctrl_qubits: usize) -> Result<Self> {
        if num_ctrl_qubits == 0 {
            return Err(get_invalid("a controlled circuit needs 1 control or more"));
        }
        check_fits(self.num_qubits(), num_ctrl_qubits, CONTROLS_NAME, "qubits")?;
        self.check_has_no_calibrations()?;
        let mut evaluation = self.evaluate()?;
        let num_added = num_ctrl_qubits.saturating_mul(evaluation.instructions.len());
        check_operands(count_operands(&evaluation).saturating_add(num_added))?;
        let mut controlled = Vec::with_capacity(evaluation.instructions.len());
        for instruction in &evaluation.instructions {
            controlled.push(add_controls(instruction, num_ctrl_qubits)?);
        }
        evaluation.instructions = controlled;
        evaluation.qregs = get_controlled_registers(&evaluation, num_ctrl_qubits);
        Self::from_evaluation(&evaluation)
    }

    /// The circuit done `exponent` times, or its [`inverse`](Self::inverse) if that is below 0.
    pub fn power(&self, exponent: i32) -> Result<Self> {
        self.check_has_no_calibrations()?;
        let once = if exponent < 0 {
            self.inverse()?
        } else {
            self.clone()
        };
        let times = exponent.unsigned_abs() as usize;
        let mut evaluation = if times > 1 {
            once.evaluate_after_another()?
        } else {
            once.evaluate()?
        };
        if evaluation.instructions.len().saturating_mul(times) > MAX_REPEATED {
            let message = format!(
                "a circuit of {} instructions done {times} times has more than {MAX_REPEATED}",
                evaluation.instructions.len()
            );
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
        check_operands(count_operands(&evaluation).saturating_mul(times))?;
        if evaluation.instructions.is_empty() {
            return Self::from_evaluation(&evaluation);
        }
        let passes = vec![evaluation.instructions; times];
        evaluation.instructions = passes.into_iter().flatten().collect();
        Self::from_evaluation(&evaluation)
    }

    /// What the circuit comes to where its bits may be anything at its start, as after another
    /// circuit, or after itself.
    fn evaluate_after_another(&self) -> Result<Evaluation> {
        evaluate_after_another(&self.program).map_err(|error| self.place_error(error))
    }

    /// Refuses a circuit whose gates are the pulses its program gives them, which would be lost.
    fn check_has_no_calibrations(&self) -> Result<()> {
        if !self.has_calibrations() {
            return Ok(());
        }
        let message = "a circuit with 'cal' or 'defcal' is not combined: its gates are the pulses \
                       it gives them";
        Err(Error::new(ErrorKind::Unsupported, message))
    }

    /// Refuses a program with its own meaning for the name of a gate of `stdgates.inc`, which
    /// what is added to it is written with.
    fn check_defines_no_standard_gate(&self) -> Result<()> {
        for statement in &self.program.statements {
            if let StatementKind::QuantumGateDefinition { name, .. } = &statement.kind
                && get_standard_gate(&name.name).is_some()
            {
                let message = format!(
                    "the circuit defines a gate '{}' of its own, and the gates added to it are \
                     those of stdgates.inc",
                    name.name
                );
                return Err(Error::new(ErrorKind::Unsupported, message));
            }
        }
        Ok(())
    }
}

/// How many qubits the instructions of a circuit are on, added up.
fn count_operands(evaluation: &Evaluation) -> usize {
    let mut count = 0;
    for instruction in &evaluation.instructions {
        let (qubits, _) = get_wires(instruction);
        count += qubits.len();
    }
    count
}

fn check_operands(count: usize) -> Result<()> {
    if count <= MAX_OPERANDS {
        return Ok(());
    }
    let message = format!(
        "the instructions of the circuit would be on {count} qubits, added up, and at most \
         {MAX_OPERANDS} are written"
    );
    Err(Error::new(ErrorKind::Unsupported, message))
}

/// Where each of `count` qubits or bits goes: the places given, or the first ones if none is.
fn get_places(given: &[usize], count: usize, kind: &str) -> Result<Vec<usize>> {
    if given.is_empty() {
        return Ok((0..count).collect());
    }
    if given.len() != count {
        let message = format!(
            "the circuit added has {count} {kind}, and is given {}",
            given.len()
        );
        return Err(get_invalid(message));
    }
    for (index, place) in given.iter().enumerate() {
        if given[..index].contains(place) {
            let message = format!("two of the {kind} of the circuit added are both put on {place}");
            return Err(get_invalid(message));
        }
    }
    Ok(given.to_vec())
}

/// A register of controls before the registers of a circuit. Hardware qubits, which have numbers
/// of their own, become a register.
fn get_controlled_registers(evaluation: &Evaluation, num_ctrl_qubits: usize) -> Vec<Register> {
    let mut targets = evaluation.qregs.clone();
    let is_hardware = |register: &Register| register.name.starts_with(HARDWARE_QUBIT);
    if targets.iter().any(is_hardware) {
        let size = targets.iter().map(|register| register.size).sum();
        targets = vec![get_register(
            size,
            &get_free_name(TARGETS_NAME, &evaluation.cregs),
        )];
    }
    let taken = [&targets[..], &evaluation.cregs].concat();
    let controls = get_register(num_ctrl_qubits, &get_free_name(CONTROLS_NAME, &taken));
    targets.insert(0, controls);
    targets
}

/// A name no register has: `name`, or `name_1`, `name_2` and so on.
fn get_free_name(name: &str, registers: &[Register]) -> String {
    let mut free = name.to_owned();
    let mut number = 0;
    while registers.iter().any(|register| register.name == free) {
        number += 1;
        free = format!("{name}_{number}");
    }
    free
}
