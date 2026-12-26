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

//! Converts `cal` and `defcal`: what is in them is done on frames, at the level of pulses.
//!
//! A frame is busy as a qubit is: an operation on it starts when the one before it on that
//! frame has ended. A gate that a `defcal` is for starts when its qubits and the frames of
//! the body are free, and its qubits are free again when those frames are.

mod calls;
mod captures;
mod frames;

use std::collections::BTreeMap;

use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, Annotation, AssignmentOperator, CalibrationArgument, ClassicalType, ClassicalTypeKind,
    Expression, ExpressionKind, Identifier, Operand, Span, Statement, StatementKind,
};

use self::calls::get_builtin_counts;
use self::captures::{BIT_CAPTURE, get_capture_target, is_capture, of_capture};
use super::flow::Jump;
use super::pulses::{Argument, Body, Calibration, Target};
use super::registers::Registers;
use super::values::{FRAME_READS, Value, Variables};
use super::{
    BIT_PROTOCOL, Converter, MAX_DEPTH, Place, expand, gates, get_arity_error, get_error,
    get_repeated, get_statement_name, rules, tracks,
};
use crate::gate::{DeviceOverrides, GateOperation, QubitsGate};
use crate::pulse::PulseOperation;

const GRAMMAR: &str = "openpulse";
const MEASURE: &str = "measure";
const RESET: &str = "reset";
const NEW_FRAME: &str = "newframe";
/// What a calibration does to a frame, which measures nothing.
const FRAME_INSTRUCTIONS: &[&str] = &[
    "play",
    "set_scale",
    "shift_scale",
    "set_phase",
    "shift_phase",
    "set_frequency",
    "shift_frequency",
];
const HARDWARE_PREFIX: char = '$';
const SAMPLE_TIME: f64 = 1e-9;
/// The functions that only a calibration calls, captures and frame reads aside.
const CALIBRATION_CALLS: &[&str] = &[
    "play",
    "set_phase",
    "shift_phase",
    "set_frequency",
    "shift_frequency",
    "set_scale",
    "shift_scale",
    "newframe",
];
/// The annotations that say what a port and the clock of a frame are called in qblox-scheduler.
const ANNOTATIONS: &str = "rfqontrol";
const PORT_ANNOTATION: &str = "rfqontrol.port";
const CLOCK_ANNOTATION: &str = "rfqontrol.clock";
/// The angles of a gate, and for each set of qubits it is on, the qubits and the number of
/// its `defcal`.
type Calibrated = (Vec<f64>, Vec<(Vec<String>, Option<usize>)>);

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
    /// Accepts `extern` of a function that is built in, which changes nothing, and
    /// refuses any other: a program cannot bring functions of its own.
    pub(super) fn check_extern(
        &self,
        span: Span,
        name: &Identifier,
        argument_count: usize,
    ) -> Result<()> {
        let function = name.name.as_str();
        let unknown = Detail::UnknownExtern {
            name: function.to_owned(),
        };
        let (message, detail) = match get_builtin_counts(function) {
            [] => (
                format!(
                    "'extern {function}' is not of a built-in function: only those, such as the \
                 ones that make waveforms and captures, can be declared"
                ),
                unknown,
            ),
            counts if !counts.contains(&argument_count) => {
                let detail = get_argument_count(function, counts, argument_count);
                let counts: Vec<String> = counts.iter().map(ToString::to_string).collect();
                (
                    format!(
                        "'extern {function}' is declared with {argument_count} arguments, and the \
                     built-in one takes {}",
                        counts.join(" or ")
                    ),
                    detail,
                )
            }
            _ => return Ok(()),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    pub(super) fn check_grammar(&self, span: Span, name: &str) -> Result<()> {
        if name == GRAMMAR {
            return Ok(());
        }
        let message = format!("the grammar '{name}' is not known; only \"{GRAMMAR}\" is");
        let detail = Detail::UnknownGrammar {
            name: name.to_owned(),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    /// `cal { body }`: what every calibration after it sees, and what is done at once.
    pub(super) fn add_calibration(&mut self, span: Span, body: &[Statement]) -> Result<()> {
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

    /// `defcal`: kept until a gate, a `measure` or a `reset` it is for is converted.
    pub(super) fn add_calibration_definition(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[CalibrationArgument],
        qubits: &[Identifier],
        body: &[Statement],
    ) -> Result<()> {
        if self.variables.is_in_block() {
            let message = "a 'defcal' is outside every block";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        // What the 'defcal' calls its arguments and qubits so far.
        let mut names = Vec::new();
        let (values, types) = self.get_defcal_arguments(arguments, &mut names)?;
        let targets = self.get_defcal_qubits(qubits, &mut names)?;
        self.pulses.calibrations.push(Calibration {
            name: name.name.clone(),
            arguments: values,
            qubits: targets,
            types,
            body: body.to_vec(),
            file: self.file.clone(),
        });
        Ok(())
    }

    /// The arguments of a `defcal`, and the type of each that is a name.
    fn get_defcal_arguments(
        &self,
        arguments: &[CalibrationArgument],
        names: &mut Vec<String>,
    ) -> Result<(Vec<Argument>, BTreeMap<String, ClassicalType>)> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let mut values = Vec::new();
        let mut types = BTreeMap::new();
        for argument in arguments {
            values.push(match argument {
                CalibrationArgument::Classical(argument) => {
                    note_defcal_name(names, &argument.name)?;
                    let name = argument.name.name.clone();
                    types.insert(name.clone(), argument.classical_type.clone());
                    Argument::Name(name)
                }
                CalibrationArgument::Expression(value) => {
                    if let ExpressionKind::Identifier { name } = &value.kind
                        && matches!(name.as_str(), "true" | "false")
                    {
                        let message = format!(
                            "a value among the arguments of a 'defcal' is a number, and \
                             '{name}' is none; 'bool <name>' takes either"
                        );
                        return Err(invalid(value.span, &message));
                    }
                    Argument::Value(self.variables.get_angle(value)?)
                }
                CalibrationArgument::Quantum(argument) => {
                    let message = "a qubit of a 'defcal' is written after its arguments";
                    return Err(invalid(argument.span, message));
                }
            });
        }
        Ok((values, types))
    }

    /// The qubits a `defcal` is for.
    fn get_defcal_qubits(
        &mut self,
        qubits: &[Identifier],
        names: &mut Vec<String>,
    ) -> Result<Vec<Target>> {
        let mut targets = Vec::new();
        for qubit in qubits {
            note_defcal_name(names, qubit)?;
            targets.push(match qubit.name.strip_prefix(HARDWARE_PREFIX) {
                Some(number) => {
                    let number = get_qubit_number(qubit, number)?;
                    Target::Qubit(self.registers.get_element(number, qubit.span)?)
                }
                None => Target::Any(qubit.name.clone()),
            });
        }
        Ok(targets)
    }

    /// Adds a gate by its `defcal`s, on each qubit of a register that one is for and as it
    /// is added without where none is. Says whether it did: it does not if no `defcal` is
    /// for any of the qubits.
    pub(super) fn add_calibrated_gate(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
    ) -> Result<bool> {
        let Some(found) = self.find_calibrations(span, gate, values, operands)? else {
            return Ok(false);
        };
        let (angles, places) = &*found;
        for (qubits, found) in places {
            self.add_on_qubits(span, gate, values, angles, qubits, *found)?;
        }
        Ok(true)
    }

    /// Adds a gate on one set of qubits: by the `defcal` of that number, if there is one.
    fn add_on_qubits(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        angles: &[f64],
        qubits: &[String],
        found: Option<usize>,
    ) -> Result<()> {
        check_are_distinct(span, gate, qubits)?;
        match found {
            Some(index) => self
                .run_calibration(span, index, values, qubits, None, None)
                .map(|_| ()),
            None => self.add_without_calibration(span, gate, angles, qubits),
        }
    }

    /// Adds a gate on qubits that none of its `defcal`s is for.
    #[inline(never)]
    fn add_without_calibration(
        &mut self,
        span: Span,
        gate: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Result<()> {
        if angles.iter().any(|angle| !angle.to_degrees().is_finite()) {
            let message = format!(
                "'{gate}' has no 'defcal' for {}, and without one its arguments are angles",
                get_list(qubits)
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        self.add_uncalibrated_gate(span, gate, angles, qubits)
    }

    /// The angles of a gate, and for each set of qubits it is on the number of its `defcal`;
    /// none if the gate is not to be added by its `defcal`s.
    #[inline(never)]
    fn find_calibrations(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
    ) -> Result<Option<Box<Calibrated>>> {
        let angles: Vec<f64> = values.iter().map(get_angle).collect();
        let mut registers = Vec::new();
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let count = registers.iter().map(Vec::len).max().unwrap_or(0);
        let is_uneven = registers
            .iter()
            .any(|qubits| qubits.len() != 1 && qubits.len() != count);
        if count == 0 || is_uneven {
            // The gate has no `defcal` for qubits written like this; what is wrong with
            // them is said where the gate is added without one.
            return Ok(None);
        }
        let mut places = Vec::with_capacity(count);
        for index in 0..count {
            // One qubit goes with each qubit of the registers beside it.
            let qubits: Vec<String> = registers
                .iter()
                .map(|qubits| qubits[index % qubits.len()].clone())
                .collect();
            let found = self.pulses.find_calibration(gate, &angles, &qubits);
            places.push((qubits, found));
        }
        if places.iter().all(|(_, found)| found.is_none()) {
            if expand::get_counts(gate).is_some() || self.definitions.contains_key(gate) {
                return Ok(None);
            }
            let given = (angles.len(), operands.len());
            return Err(self.get_no_calibration(span, gate, given, &places[0].0));
        }
        Ok(Some(Box::new((angles, places))))
    }

    /// The error of a gate that only a `defcal` defines, which none of them is for. `given`
    /// is how many angles and operands it has.
    fn get_no_calibration(
        &self,
        span: Span,
        gate: &str,
        given: (usize, usize),
        qubits: &[String],
    ) -> Error {
        let message = format!(
            "no 'defcal' of '{gate}' is for {} with {}",
            get_list(qubits),
            match given.0 {
                1 => "1 angle".to_owned(),
                count => format!("{count} angles"),
            }
        );
        // As many as the last `defcal` of the gate takes, unless one takes what is given.
        let takes = self.pulses.get_arity(gate, given);
        match takes.filter(|takes| *takes != given) {
            Some(takes) => get_arity_error(span, gate, takes, given, &message),
            None => {
                let detail = Detail::NoCalibration {
                    gate: gate.to_owned(),
                    qubits: qubits.to_vec(),
                };
                get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
            }
        }
    }

    /// Adds a gate that has a `defcal` for other qubits than these.
    fn add_uncalibrated_gate(
        &mut self,
        span: Span,
        gate: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Result<()> {
        match qubits {
            [qubit] if gates::get_angle_count(gate) == Some(angles.len()) => {
                self.add_one_qubit_gate(gate, angles, qubit);
                Ok(())
            }
            [control, target] if gates::is_on_two_qubits(gate) && angles.is_empty() => {
                let operation = gates::get_two_qubit_gate(gate, control, target);
                self.tracks.add(&mut self.schedule, Some(qubits), operation);
                Ok(())
            }
            _ => {
                let message = format!(
                    "'{gate}' has a 'defcal' for some of the qubits it is on here and not for \
                     {}; apply it to those in a statement of their own",
                    get_list(qubits)
                );
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
        }
    }

    /// Whether the program has a `defcal measure`.
    pub(super) fn has_calibrated_measurement(&self) -> bool {
        self.pulses.has_calibration(MEASURE)
    }

    /// Measures each qubit by its `defcal measure`, or as it is measured without where it
    /// has none. What is measured is kept under the bit's name, or the qubit's with no bit.
    ///
    /// The qubits of a register are one unit: they start together, and are held until the
    /// last of them is done.
    pub(super) fn add_calibrated_measurement(
        &mut self,
        span: Span,
        qubits: &[String],
        bits: Option<&[String]>,
    ) -> Result<()> {
        let mut unit = qubits.to_vec();
        if let Some(bits) = bits {
            unit.extend(bits.iter().map(|bit| tracks::get_bit_name(bit)));
        }
        self.tracks.align(Some(&unit));
        for (index, qubit) in qubits.iter().enumerate() {
            let bit = bits.map(|bits| bits[index].as_str());
            let on_qubit = std::slice::from_ref(qubit);
            match self.pulses.find_calibration(MEASURE, &[], on_qubit) {
                Some(found) => self.measure_by_calibration(span, found, qubit, bit)?,
                None => self.measure_without_calibration(qubit, bit),
            }
        }
        self.tracks.align(Some(&unit));
        Ok(())
    }

    /// Measures a qubit by the `defcal measure` of that number.
    fn measure_by_calibration(
        &mut self,
        span: Span,
        found: usize,
        qubit: &String,
        bit: Option<&str>,
    ) -> Result<()> {
        let on_qubit = std::slice::from_ref(qubit);
        let label = bit.unwrap_or(qubit).to_owned();
        let outer = std::mem::replace(&mut self.pulses.is_averaged, bit.is_none());
        let is_returned = self.run_calibration(span, found, &[], on_qubit, Some(&label), bit);
        self.pulses.is_averaged = outer;
        if is_returned? {
            return Ok(());
        }
        let message = format!(
            "the 'defcal measure' that '{qubit}' is measured by returns no capture, so nothing \
             is measured: it ends with 'return {BIT_CAPTURE}(...);'"
        );
        Err(get_error(ErrorKind::InvalidInput, span, &message))
    }

    /// Measures a qubit that has no `defcal measure`, as the device does it.
    fn measure_without_calibration(&mut self, qubit: &str, bit: Option<&str>) {
        let mut busy = vec![qubit.to_owned()];
        busy.extend(bit.map(tracks::get_bit_name));
        let measurement = GateOperation::Measure {
            qubits: vec![qubit.to_owned()],
            acq_label: bit.map(str::to_owned),
            acq_protocol: bit.map(|_| BIT_PROTOCOL.to_owned()),
            average_segment_repetitions: bit.is_none(),
            feedback_trigger_label: None,
            device_overrides: DeviceOverrides::new(),
        };
        self.tracks
            .add(&mut self.schedule, Some(&busy), measurement);
        // What is measured by the device is played on from here.
        let place = Place {
            schedule_id: self.schedule_id,
            position: self.schedule.operations.len().saturating_sub(1),
            inner: None,
        };
        if let Some(measured) = bit.and_then(|bit| self.measured.get_mut(bit)) {
            measured.place = Some(place);
            measured.is_captured = true;
        }
    }

    /// Whether the program has a `defcal reset`.
    pub(super) fn has_calibrated_reset(&self) -> bool {
        self.pulses.has_calibration(RESET)
    }

    /// Resets each qubit by its `defcal reset`, or as it is reset without where it has none.
    /// The qubits of a register are one unit, as they are when they are measured.
    pub(super) fn add_calibrated_reset(&mut self, span: Span, qubits: &[String]) -> Result<()> {
        self.tracks.align(Some(qubits));
        for qubit in qubits {
            let on_qubit = std::slice::from_ref(qubit);
            if let Some(found) = self.pulses.find_calibration(RESET, &[], on_qubit) {
                self.run_calibration(span, found, &[], on_qubit, None, None)?;
                continue;
            }
            let reset = GateOperation::Reset(QubitsGate {
                qubits: on_qubit.to_vec(),
                device_overrides: DeviceOverrides::new(),
            });
            self.tracks.add(&mut self.schedule, Some(on_qubit), reset);
        }
        self.tracks.align(Some(qubits));
        Ok(())
    }

    /// Does the body of a `defcal` on these qubits, and says whether it returned a capture.
    /// `label` is what the capture it returns is kept under, and `bit` the bit it is
    /// measured into.
    fn run_calibration(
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
        let result = self.add_from_file(Some(span), calibration.file.as_ref(), |converter| {
            for (name, value) in values {
                converter.add_calibration_argument(span, calibration, &name, value)?;
            }
            converter.add_calibration_statements(span, &calibration.body, label)
        });
        self.close_calibration(open, qubits, result)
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

    /// Adds a statement that only a calibration has, or that it has in its own way, and says
    /// whether it did: one that it did not is added as it is anywhere in a program.
    // Kept apart, as what every nested statement goes through: it keeps a small frame.
    #[inline(never)]
    pub(super) fn add_in_calibration(&mut self, statement: &Statement) -> Result<bool> {
        let Some(body) = self.pulses.bodies.last().cloned() else {
            return Ok(false);
        };
        let label = body.label.as_deref();
        let span = statement.span;
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        check_annotations(statement)?;
        match &statement.kind {
            StatementKind::Pragma { .. } => {}
            // A bit that is declared with what is captured into it.
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression:
                    Some(ast::Value::Expression(Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    })),
            } if is_capture(&name.name)
                && matches!(classical_type.kind, ClassicalTypeKind::BitType { .. }) =>
            {
                self.add_captured_declaration(span, classical_type, identifier, name, arguments)?;
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                ..
            }
            | StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                ..
            } if !is_type_of_calibration(classical_type) => {
                // It is added as anywhere in a program.
                self.check_is_not_declared(identifier)?;
                return Ok(false);
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let value = init_expression.as_ref();
                self.add_calibration_variable(statement, classical_type, identifier, value)?;
            }
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression: ast::Value::Expression(value),
            } => self.add_declaration(span, classical_type, identifier, Some(value), None)?,
            StatementKind::ExpressionStatement {
                expression:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    },
            } if !self.subroutines.contains_key(&name.name) => {
                self.add_call(span, name, arguments)?
            }
            // A `return` in a subroutine that the calibration calls is the subroutine's.
            StatementKind::ReturnStatement { .. } if self.frames.len() > body.calls => {
                return Ok(false);
            }
            StatementKind::ReturnStatement { expression: None } => {
                self.jump = Some(Jump::Return);
            }
            StatementKind::ReturnStatement {
                expression:
                    Some(ast::Value::Expression(Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    })),
            } if is_capture(&name.name) => {
                self.add_returned_capture(span, name, arguments, label)?;
            }
            StatementKind::ReturnStatement { .. } => {
                let message = "a 'defcal' that returns what is not a capture is not converted yet";
                return Err(unsupported(message));
            }
            StatementKind::ClassicalAssignment {
                lvalue,
                op: AssignmentOperator::Assign,
                rvalue:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    },
            } if is_capture(&name.name) => {
                self.add_assigned_capture(span, lvalue, name, arguments)?;
            }
            StatementKind::ClassicalAssignment {
                rvalue:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, .. },
                        ..
                    },
                ..
            } if FRAME_INSTRUCTIONS.contains(&name.name.as_str()) => {
                return Err(get_not_a_capture(span, &name.name));
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                self.add_calibration_delay(duration, qubits)?;
            }
            StatementKind::QuantumBarrier { qubits } => self.add_calibration_barrier(qubits)?,
            // What is declared once for a program, and not in a calibration.
            other @ (StatementKind::QuantumGateDefinition { .. }
            | StatementKind::SubroutineDefinition { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::CalibrationDefinition { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::QubitDeclaration { .. }
            | StatementKind::IODeclaration { .. }
            | StatementKind::Include { .. }) => {
                let name = get_statement_name(other);
                let message = format!("{name} in a calibration is not converted yet");
                return Err(unsupported(&message));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Declares a port, a frame or a waveform, which a statement of a calibration does.
    fn add_calibration_variable(
        &mut self,
        statement: &Statement,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let span = statement.span;
        let value = match init_expression {
            None => None,
            Some(ast::Value::Expression(value)) => Some(value),
            Some(ast::Value::Measurement(_)) => {
                let message = "a measurement in a calibration is not converted yet";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            }
        };
        let given = get_given_name(statement, classical_type)?;
        self.add_declaration(span, classical_type, identifier, value, given)
    }

    /// `barrier frames;`
    fn add_calibration_barrier(&mut self, qubits: &[Operand]) -> Result<()> {
        let busy = self.get_busy(qubits)?;
        self.add_block_barrier(busy.as_deref());
        self.tracks.align(busy.as_deref());
        Ok(())
    }

    /// `bit b = capture_v2(...);`: the bit is declared, and then captured into.
    fn add_captured_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        let declaration = Statement {
            span,
            annotations: Vec::new(),
            kind: StatementKind::ClassicalDeclaration {
                classical_type: classical_type.clone(),
                identifier: identifier.clone(),
                init_expression: None,
            },
        };
        self.add_prepared_statement(&declaration)?;
        let lvalue = Operand::Identifier(identifier.clone());
        self.add_assigned_capture(span, &lvalue, name, arguments)
    }

    /// `b = capture_v2(...);`
    fn add_assigned_capture(
        &mut self,
        span: Span,
        lvalue: &Operand,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        let bits = self.registers.get_bits(lvalue, &self.variables);
        let bits = bits.map_err(of_capture)?;
        let [bit] = bits.as_slice() else {
            let target = match lvalue {
                Operand::Identifier(identifier) => &identifier.name,
                Operand::IndexedIdentifier(indexed) => &indexed.name.name,
            };
            return Err(get_capture_target(span, target, bits.len()));
        };
        self.add_capture(span, name, arguments, Some(bit), Some(bit), false)
    }

    /// `return capture_v2(...);`, what a `defcal measure` measures.
    fn add_returned_capture(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        label: Option<&str>,
    ) -> Result<()> {
        let is_averaged = self.pulses.is_averaged;
        self.add_capture(span, name, arguments, label, None, is_averaged)?;
        self.pulses.is_returned = true;
        self.jump = Some(Jump::Return);
        Ok(())
    }

    /// A constant, a variable, an array or bits are not named as a port, a frame or a
    /// waveform is.
    fn check_is_not_declared(&self, identifier: &Identifier) -> Result<()> {
        if !self.pulses.has(&identifier.name) {
            return Ok(());
        }
        let message = format!("'{}' is declared twice", identifier.name);
        Err(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ))
    }

    /// `delay[duration] frames;`
    fn add_calibration_delay(&mut self, duration: &Expression, qubits: &[Operand]) -> Result<()> {
        let duration = self.variables.get_duration(duration)?;
        let busy = self.get_busy(qubits)?;
        if duration <= 0.0 {
            return Ok(());
        }
        let idle = PulseOperation::IdlePulse { duration };
        for track in busy.iter().flatten() {
            if track.starts_with(rules::FRAME_PREFIX) {
                self.add_block_time(track, duration);
            }
        }
        // A published frame waits on its own, whatever is delayed with it.
        match busy {
            Some(busy) if busy.iter().all(|one| self.is_published_track(one)) => {
                let idle = PulseOperation::IdlePulse {
                    duration: self.get_frame_delay(duration),
                };
                for track in busy {
                    let idle = idle.clone();
                    self.tracks.add(&mut self.schedule, Some(&[track]), idle);
                }
            }
            busy => self.tracks.add(&mut self.schedule, busy.as_deref(), idle),
        }
        Ok(())
    }

    /// A port, a frame, a waveform or a constant of a calibration. `given` is what an
    /// annotation says the port or the clock of the frame is called.
    fn add_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Expression>,
        given: Option<&str>,
    ) -> Result<()> {
        let name = identifier.name.as_str();
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        self.check_is_new(identifier)?;
        self.check_is_not_declared(identifier)?;
        self.check_may_declare(span, classical_type, name)?;
        match (&classical_type.kind, value) {
            (ClassicalTypeKind::PortType, None) => {
                self.pulses.add_port(name, given);
                Ok(())
            }
            (ClassicalTypeKind::PortType, Some(_)) => Err(invalid(
                "a port is declared with its name alone: 'port q0_mw;'",
            )),
            (
                ClassicalTypeKind::FrameType,
                Some(Expression {
                    kind:
                        ExpressionKind::FunctionCall {
                            name: function,
                            arguments,
                        },
                    ..
                }),
            ) if function.name == NEW_FRAME => self.add_frame(span, name, arguments, given),
            (ClassicalTypeKind::FrameType, _) => Err(invalid(
                "a frame is made with newframe(port, frequency, phase)",
            )),
            (ClassicalTypeKind::WaveformType, Some(value)) => {
                let waveform = self.pulses.get_waveform(value, &self.variables)?;
                self.pulses.add_waveform(name, waveform);
                Ok(())
            }
            (ClassicalTypeKind::WaveformType, None) => {
                Err(invalid("a waveform is declared with what it is"))
            }
            _ => Err(invalid("expected a port, a frame or a waveform")),
        }
    }

    /// Refuses a port or a frame on a device that publishes the frames to play on.
    fn check_may_declare(
        &self,
        span: Span,
        classical_type: &ClassicalType,
        name: &str,
    ) -> Result<()> {
        if !matches!(
            classical_type.kind,
            ClassicalTypeKind::PortType | ClassicalTypeKind::FrameType
        ) {
            return Ok(());
        }
        let rules = self.get_rules();
        let Some(rules) = rules.filter(|rules| !rules.frames.is_empty()) else {
            return Ok(());
        };
        let frames: Vec<String> = rules.frames.keys().cloned().collect();
        let message = format!(
            "a program on this device declares no ports or frames; it plays on {}",
            get_list(&frames)
        );
        let detail = Detail::FrameDeclaration {
            name: name.to_owned(),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    /// What a `delay` or a `barrier` of a calibration is on: frames, and qubits as well.
    /// With no operands, everything.
    fn get_busy(&mut self, operands: &[Operand]) -> Result<Option<Vec<String>>> {
        if operands.is_empty() {
            let held = &self.pulses.held;
            return Ok((!held.is_empty()).then(|| held.clone()));
        }
        let mut busy = Vec::new();
        for operand in operands {
            let Operand::Identifier(identifier) = operand else {
                busy.extend(self.registers.get_qubits(operand, &self.variables)?);
                continue;
            };
            let name = identifier.name.as_str();
            if let Some(frame) = self.pulses.get_frame(name) {
                let track = frame.track.clone();
                self.pulses.used.push(track.clone());
                busy.push(track);
            } else if let Some(qubit) = self.pulses.qubits.get(name) {
                busy.push(qubit.clone());
            } else if let Some(number) = name.strip_prefix(HARDWARE_PREFIX) {
                let number = get_qubit_number(identifier, number)?;
                busy.push(self.registers.get_element(number, identifier.span)?);
            } else {
                busy.extend(self.registers.get_qubits(operand, &self.variables)?);
            }
        }
        Ok(Some(busy))
    }
}

/// The error of assigning what an instruction of a frame gives, which is nothing.
fn get_not_a_capture(span: Span, function: &str) -> Error {
    let message = format!("'{function}' measures nothing to be assigned");
    let detail = Detail::NotACapture {
        function: function.to_owned(),
    };
    get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
}

/// Whether a function is one that only a calibration calls: what plays on a frame, changes
/// it, reads it or acquires on it.
pub(super) fn is_of_calibration(function: &str) -> bool {
    CALIBRATION_CALLS.contains(&function) || FRAME_READS.contains(&function) || is_capture(function)
}

/// Whether a type is one that only a calibration has.
fn is_type_of_calibration(classical_type: &ClassicalType) -> bool {
    matches!(
        classical_type.kind,
        ClassicalTypeKind::PortType
            | ClassicalTypeKind::FrameType
            | ClassicalTypeKind::WaveformType
    )
}

/// Refuses a gate that is on one qubit twice.
#[inline(never)]
fn check_are_distinct(span: Span, gate: &str, qubits: &[String]) -> Result<()> {
    let is_twice = |qubit: &&String| qubits.iter().filter(|other| other == qubit).count() > 1;
    let Some(twice) = qubits.iter().find(is_twice) else {
        return Ok(());
    };
    let message = format!("'{gate}' is on one qubit twice: '{twice}'");
    let error = get_error(ErrorKind::InvalidInput, span, &message);
    Err(error.with_detail(get_repeated(gate, twice)))
}

/// Refuses a name that a `defcal` has twice or cannot have, and notes it.
fn note_defcal_name(names: &mut Vec<String>, identifier: &Identifier) -> Result<()> {
    if names.contains(&identifier.name) {
        let message = format!("the 'defcal' has '{}' twice", identifier.name);
        return Err(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ));
    }
    Variables::check_name(identifier)?;
    names.push(identifier.name.clone());
    Ok(())
}

/// The angle an argument of a gate is; an argument of a `defcal` may be of any type, and one
/// that is no number is no angle.
fn get_angle(value: &Value) -> f64 {
    match value {
        Value::Integer(number) => *number as f64,
        Value::Float(number) => *number,
        Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => f64::NAN,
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

/// Adds the statements of a body and of every block in it, whether or not it is run.
pub(super) fn add_all_statements<'a>(body: &'a [Statement], all: &mut Vec<&'a Statement>) {
    for statement in body {
        all.push(statement);
        match &statement.kind {
            StatementKind::CompoundStatement { statements }
            | StatementKind::Box {
                body: statements, ..
            }
            | StatementKind::WhileLoop {
                block: statements, ..
            }
            | StatementKind::ForInLoop {
                block: statements, ..
            } => add_all_statements(statements, all),
            StatementKind::BranchingStatement {
                if_block,
                else_block,
                ..
            } => {
                add_all_statements(if_block, all);
                add_all_statements(else_block, all);
            }
            StatementKind::SwitchStatement { cases, default, .. } => {
                let blocks = cases.iter().map(|(_, block)| block).chain(default);
                for block in blocks {
                    add_all_statements(&block.statements, all);
                }
            }
            _ => {}
        }
    }
}

/// The name that is the first argument of a call, where a frame is given.
fn get_first_argument_name(expression: &Expression) -> Option<&str> {
    let ExpressionKind::FunctionCall { arguments, .. } = &expression.kind else {
        return None;
    };
    match &arguments.first()?.kind {
        ExpressionKind::Identifier { name } => Some(name),
        _ => None,
    }
}

/// What an annotation of a declaration says its port or its clock is called.
fn get_given_name<'a>(
    statement: &'a Statement,
    classical_type: &ClassicalType,
) -> Result<Option<&'a str>> {
    let (keyword, example) = match classical_type.kind {
        ClassicalTypeKind::PortType => (PORT_ANNOTATION, "q0:res"),
        ClassicalTypeKind::FrameType => (CLOCK_ANNOTATION, "q0.ro"),
        _ => return Ok(None),
    };
    // The last one written counts.
    let mut ours = statement
        .annotations
        .iter()
        .rev()
        .filter_map(get_annotation);
    let Some((annotation, _, name)) = ours.find(|(_, found, _)| found == keyword) else {
        return Ok(None);
    };
    if name.is_empty() || name.contains(char::is_whitespace) {
        let message =
            format!("'@{keyword}' is followed by one name, such as '@{keyword} {example}'");
        return Err(get_error(
            ErrorKind::InvalidInput,
            annotation.span,
            &message,
        ));
    }
    Ok(Some(name))
}

/// An annotation of this library: itself, its keyword in full, and what follows the keyword.
///
/// In a calibration the keyword of an annotation ends at its first dot, so that
/// `@rfqontrol.port q0:res` has the keyword `rfqontrol` and the command `.port q0:res`.
fn get_annotation(annotation: &Annotation) -> Option<(&Annotation, String, &str)> {
    let command = annotation.command.as_deref().unwrap_or_default();
    if annotation.keyword == ANNOTATIONS && command.starts_with('.') {
        let (rest, name) = match command.split_once(char::is_whitespace) {
            Some((rest, name)) => (rest, name.trim()),
            None => (command, ""),
        };
        return Some((annotation, format!("{ANNOTATIONS}{rest}"), name));
    }
    let is_ours = annotation
        .keyword
        .strip_prefix(ANNOTATIONS)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    is_ours.then(|| (annotation, annotation.keyword.clone(), command.trim()))
}

/// Refuses an annotation of this library where it says nothing: `@rfqontrol.port` is on the
/// declaration of a port, and `@rfqontrol.clock` on that of a frame.
fn check_annotations(statement: &Statement) -> Result<()> {
    let declared = match &statement.kind {
        StatementKind::ClassicalDeclaration { classical_type, .. } => Some(&classical_type.kind),
        _ => None,
    };
    for (annotation, keyword, _) in statement.annotations.iter().filter_map(get_annotation) {
        let message = match (keyword.as_str(), declared) {
            (PORT_ANNOTATION, Some(ClassicalTypeKind::PortType))
            | (CLOCK_ANNOTATION, Some(ClassicalTypeKind::FrameType)) => continue,
            (PORT_ANNOTATION, _) => {
                format!("'@{PORT_ANNOTATION}' is before the declaration of a port")
            }
            (CLOCK_ANNOTATION, _) => {
                format!("'@{CLOCK_ANNOTATION}' is before the declaration of a frame")
            }
            _ => format!(
                "there is no '@{keyword}'; there are '@{PORT_ANNOTATION}', before the \
                 declaration of a port, and '@{CLOCK_ANNOTATION}', before that of a frame"
            ),
        };
        return Err(get_error(
            ErrorKind::InvalidInput,
            annotation.span,
            &message,
        ));
    }
    Ok(())
}

/// What a function that is given another number of arguments than it takes is refused for.
pub(super) fn get_argument_count(function: &str, takes: &[usize], given: usize) -> Detail {
    Detail::ArgumentCount {
        function: function.to_owned(),
        takes: takes.iter().map(|count| *count as u64).collect(),
        given: given as u64,
    }
}

/// The same error, of what is in an argument of `function`.
pub(super) fn in_function(mut error: Error, name: &str) -> Error {
    if let Some(Detail::UnknownValue { function, .. }) = error.detail.as_deref_mut() {
        function.get_or_insert_with(|| name.to_owned());
    }
    error
}

/// The error of a frame that would have a frequency below 0 Hz.
fn with_frequency(error: Error, frame: String, hertz: f64) -> Error {
    if hertz.is_finite() {
        error.with_detail(Detail::NegativeFrequency { frame, hertz })
    } else {
        error
    }
}

fn get_positive(span: Span, duration: f64) -> Result<f64> {
    if duration <= 0.0 {
        let message = "a capture lasts longer than 0";
        return Err(get_error(ErrorKind::InvalidInput, span, message));
    }
    Ok(duration)
}

/// The number of the hardware qubit `$number`.
fn get_qubit_number(qubit: &Identifier, number: &str) -> Result<u32> {
    number.parse().map_err(|_| {
        let message = format!(
            "'{}' is not a hardware qubit; one is written $0, $1, ...",
            qubit.name
        );
        get_error(ErrorKind::InvalidInput, qubit.span, &message)
    })
}

/// `'a'`, or `'a' and 'b'`, or `'a', 'b' and 'c'`.
fn get_list(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    match quoted.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
