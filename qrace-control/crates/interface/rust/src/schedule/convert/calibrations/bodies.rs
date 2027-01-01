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

//! The body of a `cal` or of a `defcal`: what it sees, what it holds and what comes of it.

use std::collections::BTreeMap;

use crate::error::{ErrorKind, Result};
use crate::qasm::ast::{ClassicalTypeKind, Identifier, Span, Statement};

use crate::schedule::convert::flow::Jump;
use crate::schedule::convert::pulses::{Argument, Body, Calibration, Target};
use crate::schedule::convert::registers::Registers;
use crate::schedule::convert::values::{Value, Variables};
use crate::schedule::convert::{Converter, MAX_DEPTH, get_error, tracks};

/// What a `defcal` whose body is being done has of what uses it.
struct OpenCalibration {
    calibration: Box<Calibration>,
    /// The values of the arguments that the body has by name.
    values: Vec<(String, Value)>,
    /// The qubits and tracks that the body starts on.
    busy: Vec<String>,
    outside: Variables,
    outer_names: BTreeMap<String, String>,
    outer_used: Vec<String>,
    outer_start: Option<String>,
    outer_held: Vec<String>,
    outer_returned: bool,
    is_timed: bool,
}

impl Converter<'_> {
    /// `cal { body }`: what every calibration after it sees, and what is done at once.
    pub(in crate::schedule::convert) fn add_calibration(
        &mut self,
        span: Span,
        body: &[Statement],
    ) -> Result<()> {
        if self.variables.is_in_block() {
            let message = "a 'cal' in a block is not converted yet";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        // What a 'cal' declares stays, so the variables are hidden and not put aside.
        let before = self.variables.set_sees_only_constants(true);
        let held = self.get_held(&self.get_frames_on(body, false));
        // Of the frames a device publishes, one that plays on none is where all lines meet.
        let is_meeting_all = held.is_empty()
            && self
                .get_rules()
                .is_some_and(|rules| !rules.frames.is_empty());
        self.align_held(&held, is_meeting_all);
        let outer_held = std::mem::replace(&mut self.pulses.held, held.clone());
        let is_timed = self.open_calibration_block();
        self.pulses.used.clear();
        let result = self.add_calibration_statements(span, body, None);
        if is_timed {
            self.close_calibration_block(None, &[]);
        }
        self.pulses.held = outer_held;
        self.align_held(&held, is_meeting_all);
        self.variables.set_sees_only_constants(before);
        result
    }

    /// Makes what a `cal` holds meet, before it and after it: every line if it is to meet all.
    fn align_held(&mut self, held: &[String], is_meeting_all: bool) {
        if is_meeting_all {
            self.tracks.align(None);
        } else if !held.is_empty() {
            self.tracks.align(Some(held));
        }
    }

    /// Does the body of a `defcal` on these qubits, and says whether it returned a capture.
    /// `label` is what the capture it returns is kept under, and `bit` the bit it is
    /// measured into.
    pub(super) fn run_calibration(
        &mut self,
        span: Span,
        index: usize,
        given: &[Value],
        qubits: &[String],
        label: Option<&str>,
        bit: Option<&str>,
    ) -> Result<bool> {
        // A body that uses a calibration comes back here, so what there is to do before and
        // after it is in methods of its own, and the frame of this one small.
        let mut open = self.open_calibration(index, given, qubits, bit);
        let values = std::mem::take(&mut open.values);
        let calibration = &open.calibration;
        let outer_file = self.enter_file(calibration.file.as_ref());
        let result = self.add_calibration_body(span, calibration, values, label);
        let result = self.leave_file(span, outer_file, result);
        self.close_calibration(open, qubits, result)
    }

    /// Adds the body of a `defcal`: its arguments by name, and then its statements.
    fn add_calibration_body(
        &mut self,
        span: Span,
        calibration: &Calibration,
        values: Vec<(String, Value)>,
        label: Option<&str>,
    ) -> Result<()> {
        for (name, value) in values {
            self.add_calibration_argument(span, calibration, &name, value)?;
        }
        self.add_calibration_statements(span, &calibration.body, label)
    }

    /// Makes the converter see what the body of a `defcal` sees, on these qubits.
    #[inline(never)]
    fn open_calibration(
        &mut self,
        index: usize,
        given: &[Value],
        qubits: &[String],
        bit: Option<&str>,
    ) -> Box<OpenCalibration> {
        let calibration = Box::new(self.pulses.calibrations[index].clone());
        let values = get_argument_values(&calibration, given);
        let names = get_qubit_names(&calibration, qubits);
        // The body starts when the qubits and the frames it is on are free.
        let held = self.get_held(&self.get_frames_on(&calibration.body, false));
        let busy = self.get_calibration_start(&calibration.body, qubits, bit, &held);
        self.tracks.align(Some(&busy));
        let outer_held = std::mem::replace(&mut self.pulses.held, held);

        let inside = self.variables.get_for_gate(BTreeMap::new(), true);
        let outside = std::mem::replace(&mut self.variables, inside);
        // The body has its qubits under the names the 'defcal' gives them.
        self.registers.open_block();
        for (name, qubit) in &names {
            self.registers
                .add_argument(name, Registers::get_qubit_argument(qubit));
        }
        let outer_names = std::mem::replace(&mut self.pulses.qubits, names);
        let outer_used = std::mem::take(&mut self.pulses.used);
        let outer_start = std::mem::replace(&mut self.pulses.start, qubits.first().cloned());
        self.pulses.open_scope();
        let outer_returned = std::mem::replace(&mut self.pulses.is_returned, false);
        let is_timed = self.open_calibration_block();
        Box::new(OpenCalibration {
            calibration,
            values,
            busy,
            outside,
            outer_names,
            outer_used,
            outer_start,
            outer_held,
            outer_returned,
            is_timed,
        })
    }

    /// The qubits, the bit and the frames that the body of a `defcal` starts on. `held` is
    /// what it holds for the published frames it is on.
    fn get_calibration_start(
        &self,
        body: &[Statement],
        qubits: &[String],
        bit: Option<&str>,
        held: &[String],
    ) -> Vec<String> {
        let mut busy = qubits.to_vec();
        busy.extend(bit.map(tracks::get_bit_name));
        // Of the frames a device publishes, only those something is done on are held.
        let frames = self.get_frames_on(body, true);
        busy.extend(
            frames
                .into_iter()
                .filter(|track| !self.is_published_track(track)),
        );
        busy.extend(held.iter().cloned());
        busy
    }

    /// Comes back from the body of a `defcal`, which gave `result`, to what uses it.
    #[inline(never)]
    fn close_calibration(
        &mut self,
        open: Box<OpenCalibration>,
        qubits: &[String],
        result: Result<()>,
    ) -> Result<bool> {
        let OpenCalibration {
            calibration,
            values: _,
            mut busy,
            outside,
            outer_names,
            outer_used,
            outer_start,
            outer_held,
            outer_returned,
            is_timed,
        } = *open;
        if is_timed {
            self.close_calibration_block(Some(&calibration.name), qubits);
        }
        let is_returned = std::mem::replace(&mut self.pulses.is_returned, outer_returned);
        self.pulses.close_scope();
        self.pulses.start = outer_start;
        self.registers.close_block();
        self.variables = outside;
        self.pulses.qubits = outer_names;
        self.pulses.held = outer_held;
        let used = std::mem::replace(&mut self.pulses.used, outer_used);
        // What the body used, what uses the body used too.
        self.pulses.used.extend(used.iter().cloned());
        result?;

        // The qubits are free again when every frame of the body is.
        busy.extend(
            used.into_iter()
                .filter(|track| !self.is_published_track(track)),
        );
        busy.sort();
        busy.dedup();
        self.tracks.align(Some(&busy));
        Ok(is_returned)
    }

    /// Declares an argument of a `defcal` as a constant of the value the gate has for it.
    fn add_calibration_argument(
        &mut self,
        span: Span,
        calibration: &Calibration,
        name: &str,
        value: Value,
    ) -> Result<()> {
        let Some(classical_type) = calibration.types.get(name) else {
            return Ok(());
        };
        let identifier = Identifier {
            span,
            name: name.to_owned(),
        };
        // A whole number is one however the gate writes it: `g(2.0)` is `g(2)`.
        let is_whole = matches!(
            classical_type.kind,
            ClassicalTypeKind::IntType { .. } | ClassicalTypeKind::UintType { .. }
        );
        let value = match value {
            Value::Float(number) if is_whole && number.fract() == 0.0 && number.abs() < 9e15 => {
                Value::Integer(number as i64)
            }
            value => value,
        };
        self.variables
            .add_given(classical_type, &identifier, value, "argument", true)
    }

    /// Does the statements of a `cal` or of the body of a `defcal`: those of a calibration,
    /// and beside them what a program has everywhere. `span` is where the calibration is, or
    /// what uses it. A capture that the body returns is kept under `label`.
    fn add_calibration_statements(
        &mut self,
        span: Span,
        body: &[Statement],
        label: Option<&str>,
    ) -> Result<()> {
        if self.pulses.bodies.len() >= MAX_DEPTH {
            let message = format!("calibrations that use one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        self.pulses.bodies.push(Body {
            label: label.map(str::to_owned),
            calls: self.frames.len(),
        });
        let allowed = self.registers.set_allows_hardware(true);
        let is_opened = self.tracks.open_unit(self.schedule.operations.len());
        let result = self.add_body(body);
        if is_opened {
            self.tracks.close_unit();
        }
        self.registers.set_allows_hardware(allowed);
        self.pulses.bodies.pop();
        // A `return` of the body ends the body alone.
        if self.jump == Some(Jump::Return) {
            self.jump = None;
        }
        result
    }
}

/// The values of the arguments that the body of a `defcal` has by name.
fn get_argument_values(calibration: &Calibration, given: &[Value]) -> Vec<(String, Value)> {
    let mut values = Vec::new();
    for (argument, value) in calibration.arguments.iter().zip(given) {
        if let Argument::Name(name) = argument {
            values.push((name.clone(), *value));
        }
    }
    values
}

/// The qubit each name of a qubit of a `defcal` stands for.
fn get_qubit_names(calibration: &Calibration, qubits: &[String]) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for (target, qubit) in calibration.qubits.iter().zip(qubits) {
        if let Target::Any(name) = target {
            names.insert(name.clone(), qubit.clone());
        }
    }
    names
}
