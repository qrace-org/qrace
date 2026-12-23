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

//! When each statement of a program starts: as soon as what it is on is free.

//! Converts `cal` and `defcal`: what is in them is done on frames, at the level of pulses.
//!
//! A frame is busy as a qubit is: an operation on it starts when the one before it on that
//! frame has ended. A gate that a `defcal` is for starts when its qubits and the frames of
//! the body are free, and its qubits are free again when those frames are.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, Annotation, AssignmentOperator, CalibrationArgument, ClassicalType, ClassicalTypeKind,
    Expression, ExpressionKind, Identifier, Operand, Span, Statement, StatementKind,
};

use super::flow::Jump;
use super::pulses::{Argument, Body, Calibration, Frame, Target, Waveform, get_real};
use super::registers::Registers;
use super::values::{FRAME_READS, Value, Variables};
use super::{
    BIT_PROTOCOL, Converter, MAX_DEPTH, Measured, Place, expand, gates, get_arity_error, get_error,
    get_repeated, get_statement_name, rules, tracks,
};
use crate::gate::{DeviceOverrides, GateOperation, QubitsGate};
use crate::pulse::PulseOperation;
use crate::schedule::Operation;

const GRAMMAR: &str = "openpulse";
const MEASURE: &str = "measure";
const RESET: &str = "reset";
const NEW_FRAME: &str = "newframe";
const IQ_CAPTURE: &str = "capture_v1";
const BIT_CAPTURE: &str = "capture_v2";
const TRACE_CAPTURE: &str = "capture_v3";
const OTHER_CAPTURES: &[&str] = &["capture", "capture_v0", "capture_v4"];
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
/// The annotations that say what a port and the clock of a frame are called in qblox-scheduler.
const ANNOTATIONS: &str = "rfqontrol";
const PORT_ANNOTATION: &str = "rfqontrol.port";
const CLOCK_ANNOTATION: &str = "rfqontrol.clock";
/// What a capture integrates over.
enum Filter {
    Duration(f64),
    /// A weight for each nanosecond.
    Weights(Vec<f64>),
}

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
        let meets_all = held.is_empty()
            && self
                .get_rules()
                .is_some_and(|rules| !rules.frames.is_empty());
        let held_or_all = (!meets_all).then_some(held.as_slice());
        if meets_all || !held.is_empty() {
            self.tracks.align(held_or_all);
        }
        let outer_held = std::mem::replace(&mut self.pulses.held, held.clone());
        let is_timed = self.open_calibration_block();
        let result = self.add_calibration_statements(span, body, None);
        if is_timed {
            self.close_calibration_block(None, &[]);
        }
        self.pulses.held = outer_held;
        let held_or_all = (!meets_all).then_some(held.as_slice());
        if meets_all || !held.is_empty() {
            self.tracks.align(held_or_all);
        }
        self.variables.set_sees_only_constants(before);
        result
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
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        if self.variables.is_in_block() {
            return Err(invalid(span, "a 'defcal' is outside every block"));
        }
        let mut names: Vec<String> = Vec::new();
        let mut check_is_once = |identifier: &Identifier| -> Result<()> {
            if names.contains(&identifier.name) {
                let message = format!("the 'defcal' has '{}' twice", identifier.name);
                return Err(invalid(identifier.span, &message));
            }
            Variables::check_name(identifier)?;
            names.push(identifier.name.clone());
            Ok(())
        };
        let mut values = Vec::new();
        let mut types = BTreeMap::new();
        for argument in arguments {
            values.push(match argument {
                CalibrationArgument::Classical(argument) => {
                    check_is_once(&argument.name)?;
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
        let mut targets = Vec::new();
        for qubit in qubits {
            check_is_once(qubit)?;
            targets.push(match qubit.name.strip_prefix(HARDWARE_PREFIX) {
                Some(number) => {
                    let number = get_qubit_number(qubit, number)?;
                    Target::Qubit(self.registers.get_element(number, qubit.span)?)
                }
                None => Target::Any(qubit.name.clone()),
            });
        }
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
        // An argument of a 'defcal' may be of any type; one that is no number is no angle.
        let get_angle = |value: &Value| match value {
            Value::Integer(number) => *number as f64,
            Value::Float(number) => *number,
            Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => f64::NAN,
        };
        let angles: Vec<f64> = values.iter().map(get_angle).collect();
        let mut registers = Vec::new();
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let count = registers.iter().map(Vec::len).max().unwrap_or(0);
        if count == 0
            || registers
                .iter()
                .any(|qubits| !matches!(qubits.len(), 1) && qubits.len() != count)
        {
            // The gate has no `defcal` for qubits written like this; what is wrong with
            // them is said where the gate is added without one.
            return Ok(None);
        }
        // One qubit goes with each qubit of the registers beside it.
        let get_qubits = |index: usize| -> Vec<String> {
            let qubits = registers
                .iter()
                .map(|qubits| qubits[index % qubits.len()].clone());
            qubits.collect()
        };
        let places: Vec<(Vec<String>, Option<usize>)> = (0..count)
            .map(|index| {
                let qubits = get_qubits(index);
                let found = self.pulses.find_calibration(gate, &angles, &qubits);
                (qubits, found)
            })
            .collect();
        if places.iter().all(|(_, found)| found.is_none()) {
            if expand::get_counts(gate).is_some() || self.definitions.contains_key(gate) {
                return Ok(None);
            }
            let message = format!(
                "no 'defcal' of '{gate}' is for {} with {}",
                get_list(&places[0].0),
                match angles.len() {
                    1 => "1 angle".to_owned(),
                    count => format!("{count} angles"),
                }
            );
            // As many as the last `defcal` of the gate takes, unless one takes what is given.
            let given = (angles.len(), operands.len());
            let takes = self.pulses.get_arity(gate, given);
            return Err(match takes.filter(|takes| *takes != given) {
                Some(takes) => get_arity_error(span, gate, takes, given, &message),
                None => {
                    let detail = Detail::NoCalibration {
                        gate: gate.to_owned(),
                        qubits: places[0].0.clone(),
                    };
                    get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
                }
            });
        }
        Ok(Some(Box::new((angles, places))))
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
        unit.extend(
            bits.into_iter()
                .flatten()
                .map(|bit| tracks::get_bit_name(bit)),
        );
        self.tracks.align(Some(&unit));
        for (index, qubit) in qubits.iter().enumerate() {
            let bit = bits.map(|bits| bits[index].as_str());
            let on_qubit = std::slice::from_ref(qubit);
            if let Some(found) = self.pulses.find_calibration(MEASURE, &[], on_qubit) {
                let label = bit.unwrap_or(qubit).to_owned();
                let outer = std::mem::replace(&mut self.pulses.is_averaged, bit.is_none());
                let is_returned =
                    self.run_calibration(span, found, &[], on_qubit, Some(&label), bit);
                self.pulses.is_averaged = outer;
                if !is_returned? {
                    let message = format!(
                        "the 'defcal measure' that '{qubit}' is measured by returns no capture, \
                         so nothing is measured: it ends with 'return {BIT_CAPTURE}(...);'"
                    );
                    return Err(get_error(ErrorKind::InvalidInput, span, &message));
                }
                continue;
            }
            let mut busy = vec![qubit.clone()];
            busy.extend(bit.map(tracks::get_bit_name));
            let measurement = GateOperation::Measure {
                qubits: on_qubit.to_vec(),
                acq_label: bit.map(str::to_owned),
                acq_protocol: bit.map(|_| BIT_PROTOCOL.to_owned()),
                average_segment_repetitions: bit.is_none(),
                feedback_trigger_label: None,
                device_overrides: DeviceOverrides::new(),
            };
            self.tracks
                .add(&mut self.schedule, Some(&busy), measurement);
            // A qubit with no 'defcal measure' is measured by the device, and played on.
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
        self.tracks.align(Some(&unit));
        Ok(())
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
        let mut values = Vec::new();
        for (argument, value) in calibration.arguments.iter().zip(given) {
            if let Argument::Name(name) = argument {
                values.push((name.clone(), *value));
            }
        }
        let mut names = BTreeMap::new();
        for (target, qubit) in calibration.qubits.iter().zip(qubits) {
            if let Target::Any(name) = target {
                names.insert(name.clone(), qubit.clone());
            }
        }
        // The body starts when the qubits and the frames it is on are free.
        let mut busy = qubits.to_vec();
        busy.extend(bit.map(tracks::get_bit_name));
        let held = self.get_held(&self.get_frames_on(&calibration.body, false));
        // Of the frames a device publishes, only those something is done on are held.
        let frames = self.get_frames_on(&calibration.body, true);
        busy.extend(
            frames
                .into_iter()
                .filter(|track| !self.is_published_track(track)),
        );
        busy.extend(held.iter().cloned());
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

    /// The frames that every calibration sees and this body names, as what is busy;
    /// without `with_barriers`, not those that it only names in a `barrier`.
    fn get_frames_on(&self, body: &[Statement], with_barriers: bool) -> Vec<String> {
        let mut names: Vec<&str> = Vec::new();
        let mut operands = Vec::new();
        let mut statements = Vec::new();
        add_all_statements(body, &mut statements);
        for statement in statements {
            match &statement.kind {
                StatementKind::ExpressionStatement { expression }
                | StatementKind::ReturnStatement {
                    expression: Some(ast::Value::Expression(expression)),
                }
                | StatementKind::ClassicalAssignment {
                    rvalue: expression, ..
                } => names.extend(get_first_argument_name(expression)),
                StatementKind::DelayInstruction { qubits, .. } => operands.extend(qubits),
                StatementKind::QuantumBarrier { qubits } if with_barriers => {
                    operands.extend(qubits);
                }
                // A frame that the body gives another name is one it may be on.
                StatementKind::AliasStatement {
                    value:
                        Expression {
                            kind: ExpressionKind::Identifier { name },
                            ..
                        },
                    ..
                } => names.push(name),
                _ => {}
            }
        }
        for operand in operands {
            if let Operand::Identifier(identifier) = operand {
                names.push(&identifier.name);
            }
        }
        let frames = names.iter().filter_map(|name| self.pulses.get_frame(name));
        frames.map(|frame| frame.track.clone()).collect()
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
            // A bit that is declared with what is captured into it: declared, then captured.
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
                let bits = self.registers.get_bits(&lvalue, &self.variables);
                let bits = bits.map_err(of_capture)?;
                let [bit] = bits.as_slice() else {
                    return Err(get_capture_target(span, &identifier.name, bits.len()));
                };
                self.add_capture(span, name, arguments, Some(bit), Some(bit), false)?;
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
                // A constant, a variable, an array or bits, which are not named as a port,
                // a frame or a waveform is.
                if self.pulses.has(&identifier.name) {
                    let message = format!("'{}' is declared twice", identifier.name);
                    return Err(get_error(
                        ErrorKind::InvalidInput,
                        identifier.span,
                        &message,
                    ));
                }
                return Ok(false);
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let value = match init_expression {
                    None => None,
                    Some(ast::Value::Expression(value)) => Some(value),
                    Some(ast::Value::Measurement(_)) => {
                        return Err(unsupported(
                            "a measurement in a calibration is not converted yet",
                        ));
                    }
                };
                let given = get_given_name(statement, classical_type)?;
                self.add_declaration(span, classical_type, identifier, value, given)?;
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
                let is_averaged = self.pulses.is_averaged;
                self.add_capture(span, name, arguments, label, None, is_averaged)?;
                self.pulses.is_returned = true;
                self.jump = Some(Jump::Return);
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
                let bits = self.registers.get_bits(lvalue, &self.variables);
                let bits = bits.map_err(of_capture)?;
                let [bit] = bits.as_slice() else {
                    let name = match lvalue {
                        Operand::Identifier(identifier) => &identifier.name,
                        Operand::IndexedIdentifier(indexed) => &indexed.name.name,
                    };
                    return Err(get_capture_target(span, name, bits.len()));
                };
                self.add_capture(span, name, arguments, Some(bit), Some(bit), false)?;
            }
            StatementKind::ClassicalAssignment {
                rvalue:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, .. },
                        ..
                    },
                ..
            } if FRAME_INSTRUCTIONS.contains(&name.name.as_str()) => {
                let function = name.name.clone();
                let message = format!("'{function}' measures nothing to be assigned");
                let detail = Detail::NotACapture { function };
                let error = get_error(ErrorKind::InvalidInput, span, &message);
                return Err(error.with_detail(detail));
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                let duration = self.variables.get_duration(duration)?;
                let busy = self.get_busy(qubits)?;
                if duration > 0.0 {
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
                }
            }
            StatementKind::QuantumBarrier { qubits } => {
                let busy = self.get_busy(qubits)?;
                self.add_block_barrier(busy.as_deref());
                self.tracks.align(busy.as_deref());
            }
            // What is declared once for a program, and not in a calibration.
            other @ (StatementKind::QuantumGateDefinition { .. }
            | StatementKind::SubroutineDefinition { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::CalibrationDefinition { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::QubitDeclaration { .. }
            | StatementKind::IODeclaration { .. }
            | StatementKind::Include { .. }) => {
                let message = format!(
                    "{} in a calibration is not converted yet",
                    get_statement_name(other)
                );
                return Err(unsupported(&message));
            }
            _ => return Ok(false),
        }
        Ok(true)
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
        if self.pulses.has(name) {
            let message = format!("'{name}' is declared twice");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        if matches!(
            classical_type.kind,
            ClassicalTypeKind::PortType | ClassicalTypeKind::FrameType
        ) && self
            .get_rules()
            .is_some_and(|rules| !rules.frames.is_empty())
        {
            let frames = self
                .get_rules()
                .into_iter()
                .flat_map(|rules| rules.frames.keys());
            let frames: Vec<String> = frames.cloned().collect();
            let message = format!(
                "a program on this device declares no ports or frames; it plays on {}",
                get_list(&frames)
            );
            let detail = Detail::FrameDeclaration {
                name: name.to_owned(),
            };
            return Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail));
        }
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

    /// `frame name = newframe(port, frequency, phase);`
    fn add_frame(
        &mut self,
        span: Span,
        name: &str,
        arguments: &[Expression],
        clock: Option<&str>,
    ) -> Result<()> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let [port, frequency, phase] = arguments else {
            let message = "'newframe' takes a port, a frequency and a phase";
            return Err(invalid(span, message));
        };
        let ExpressionKind::Identifier { name: port_name } = &port.kind else {
            return Err(invalid(port.span, "expected the name of a port"));
        };
        let Some(port_of_frame) = self.pulses.get_port(port_name).cloned() else {
            let message =
                format!("'{port_name}' is not a port; one is declared 'port {port_name};'");
            return Err(invalid(port.span, &message));
        };
        let hertz = get_real(frequency, &self.variables)?;
        if !hertz.is_finite() || hertz < 0.0 {
            let message = "the frequency of a frame is 0 Hz or more";
            let frame = name.to_owned();
            return Err(with_frequency(
                invalid(frequency.span, message),
                frame,
                hertz,
            ));
        }
        let phase = self.variables.get_angle(phase)?.to_degrees();
        let frame = self.pulses.add_frame(name, &port_of_frame, clock);
        if let Some(&other) = self.schedule.clocks.get(&frame.clock)
            && other != hertz
        {
            let message = format!(
                "the frame '{name}' is on the clock '{}', which another frame made with {other} Hz",
                frame.clock
            );
            return Err(invalid(span, &message));
        }
        if let Some(&other) = self.pulses.phases.get(&frame.clock) {
            if other != phase {
                let message = format!(
                    "the frame '{name}' is on the clock '{}', which another frame made with a \
                     phase of {other} degrees",
                    frame.clock
                );
                return Err(invalid(span, &message));
            }
            // The clock is the one that frame made, with the phase it has by now.
            if let Some(start) = &self.pulses.start {
                self.tracks.start_with(&frame.track, start);
            }
            return Ok(());
        }
        self.schedule.clocks.insert(frame.clock.clone(), hertz);
        self.pulses.frequencies.insert(frame.clock.clone(), hertz);
        self.pulses.phases.insert(frame.clock.clone(), phase);
        // A frame of the body of a `defcal` starts with the gate, not with the schedule.
        if let Some(start) = &self.pulses.start {
            self.tracks.start_with(&frame.track, start);
        }
        self.add_phase_shift(&frame, phase);
        Ok(())
    }

    /// A call that is a statement: one that plays on a frame or changes it.
    fn add_call(&mut self, span: Span, name: &Identifier, arguments: &[Expression]) -> Result<()> {
        self.add_any_call(span, name, arguments)
            .map_err(|error| in_function(error, &name.name))
    }

    fn add_any_call(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        let function = name.name.as_str();
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let wrong = |message: &str| {
            let takes = get_builtin_counts(function);
            let detail = get_argument_count(function, takes, arguments.len());
            get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
        };
        if is_capture(function) {
            // What it measures is kept nowhere, which is refused.
            return self.add_capture(span, name, arguments, None, None, false);
        }
        match (function, arguments) {
            ("play", [frame, waveform]) => {
                let frame = self.get_frame(frame)?;
                let mut waveform = self.pulses.get_waveform(waveform, &self.variables)?;
                if let Some(scale) = self.pulses.scales.get(&frame.track) {
                    waveform = waveform.get_scaled(Complex64::new(*scale, 0.0));
                }
                let waveform = self.get_frame_waveform(&frame, waveform);
                let pulse = waveform.get_pulse(&frame);
                let duration = crate::pulse::get_duration(&pulse);
                self.add_block_time(&frame.track, duration);
                self.add_on_frame(&frame, None, pulse);
                self.add_frame_padding(&frame, duration);
            }
            ("set_scale" | "shift_scale", [frame, scale]) => {
                let frame = self.get_frame(frame)?;
                let mut factor = get_real(scale, &self.variables)?;
                if function == "shift_scale" {
                    factor += self.pulses.scales.get(&frame.track).copied().unwrap_or(1.0);
                }
                if !factor.is_finite() {
                    let message = "the scale of a frame is a finite number";
                    return Err(get_error(ErrorKind::InvalidInput, scale.span, message));
                }
                self.pulses.scales.insert(frame.track.clone(), factor);
            }
            ("set_scale" | "shift_scale", _) => {
                return Err(wrong(&format!("'{function}' takes a frame and a number")));
            }
            ("shift_phase", [frame, angle]) => {
                let frame = self.get_frame(frame)?;
                if let Some(phase) = self.get_phase_sum(angle)? {
                    self.check_phase_is_as_given(span, &frame)?;
                    return self.add_phase_of_reads(angle.span, &frame, phase, false);
                }
                let degrees = self.variables.get_angle(angle)?.to_degrees();
                self.add_phase_shift(&frame, degrees * self.get_phase_sign(&frame));
                self.add_frame_update(&frame);
            }
            ("set_phase", [frame, angle]) => {
                let frame = self.get_frame(frame)?;
                if let Some(phase) = self.get_phase_sum(angle)? {
                    self.check_phase_is_as_given(span, &frame)?;
                    return self.add_phase_of_reads(angle.span, &frame, phase, true);
                }
                let degrees = self.variables.get_angle(angle)?.to_degrees();
                let degrees = degrees * self.get_phase_sign(&frame);
                // The carrier runs on: the phase is set by a shift from what it is by then,
                // which is known when the gates before it are pulses.
                let set = PulseOperation::SetClockPhase {
                    phase: degrees,
                    clock: frame.clock.clone(),
                };
                self.note_phase(&frame);
                self.pulses
                    .current_phases
                    .insert(frame.clock.clone(), degrees);
                self.add_on_frame(&frame, None, set);
                self.add_frame_update(&frame);
            }
            ("set_frequency" | "shift_frequency", [written, frequency]) => {
                let frame = self.get_frame(written)?;
                let mut hertz = get_real(frequency, &self.variables)?;
                if function == "shift_frequency" {
                    hertz += self
                        .pulses
                        .frequencies
                        .get(&frame.clock)
                        .copied()
                        .unwrap_or(0.0);
                }
                if !hertz.is_finite() || hertz < 0.0 {
                    let message = "the frequency of a frame is 0 Hz or more";
                    let error = get_error(ErrorKind::InvalidInput, frequency.span, message);
                    let ExpressionKind::Identifier { name } = &written.kind else {
                        return Err(error);
                    };
                    return Err(with_frequency(error, name.clone(), hertz));
                }
                self.pulses.frequencies.insert(frame.clock.clone(), hertz);
                let change = PulseOperation::SetClockFrequency {
                    clock: frame.clock.clone(),
                    frequency: Some(hertz),
                };
                self.add_on_frame(&frame, None, change);
                self.add_frame_update(&frame);
            }
            ("play", _) => return Err(wrong("'play' takes a frame and a waveform")),
            ("shift_phase" | "set_phase", _) => {
                return Err(wrong(&format!("'{function}' takes a frame and an angle")));
            }
            ("set_frequency" | "shift_frequency", _) => {
                return Err(wrong(&format!(
                    "'{function}' takes a frame and a frequency"
                )));
            }
            (NEW_FRAME, _) => {
                let message = "what 'newframe' makes is kept: 'frame name = newframe(...);'";
                return Err(invalid(message));
            }
            _ => {
                let message = format!(
                    "there is no '{function}' in a calibration; there are play, shift_phase, \
                     set_phase, set_frequency, shift_frequency, set_scale, shift_scale, \
                     {IQ_CAPTURE}, {BIT_CAPTURE} and {TRACE_CAPTURE}"
                );
                let detail = Detail::UnknownFunction {
                    name: function.to_owned(),
                };
                return Err(invalid(&message).with_detail(detail));
            }
        }
        Ok(())
    }

    /// What a frame is at, if `name` is a function that reads it; none if it is another
    /// function or no calibration is being converted.
    pub(super) fn get_frame_read(
        &mut self,
        span: Span,
        name: &str,
        arguments: &[Expression],
    ) -> Result<Option<Value>> {
        if self.pulses.bodies.is_empty() || !FRAME_READS.contains(&name) {
            return Ok(None);
        }
        let [frame] = arguments else {
            let message = format!("'{name}' takes a frame");
            let detail = get_argument_count(name, &[1], arguments.len());
            return Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail));
        };
        let frame = self.get_frame(frame)?;
        let read = match name {
            "get_phase" if self.deferred_clocks.contains(&frame.clock) => {
                self.read_phase(span, &frame)?;
                return Ok(None);
            }
            "get_phase" => {
                self.check_phase_is_as_given(span, &frame)?;
                self.get_phase(span, &frame)?
            }
            "get_scale" => self.pulses.scales.get(&frame.track).copied().unwrap_or(1.0),
            _ => self
                .pulses
                .frequencies
                .get(&frame.clock)
                .copied()
                .unwrap_or(0.0),
        };
        Ok(Some(Value::Float(read)))
    }

    /// Refuses what takes the phase of a frame's clock where the program's is its negative.
    fn check_phase_is_as_given(&self, span: Span, frame: &Frame) -> Result<()> {
        if self.get_phase_sign(frame) == 1.0 {
            return Ok(());
        }
        let message = "a phase that is read is not used on a frame whose phase the device \
                       negates";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    /// Shifts the phase of the clock of a frame.
    fn add_phase_shift(&mut self, frame: &Frame, degrees: f64) {
        if degrees == 0.0 {
            return;
        }
        let shift = PulseOperation::ShiftClockPhase {
            phase_shift: degrees,
            clock: frame.clock.clone(),
        };
        self.note_phase(frame);
        *self
            .pulses
            .current_phases
            .entry(frame.clock.clone())
            .or_default() += degrees;
        self.add_on_frame(frame, None, shift);
    }

    /// An acquisition on a frame, kept under `label`. `bit` is the bit it is assigned to
    /// where it stands, which is busy with it. An averaged one keeps the mean of the
    /// repetitions, and else each repetition.
    fn add_capture(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        label: Option<&str>,
        bit: Option<&str>,
        is_averaged: bool,
    ) -> Result<()> {
        self.add_any_capture(span, name, arguments, label, bit, is_averaged)
            .map_err(|error| in_function(error, &name.name))
    }

    fn add_any_capture(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        label: Option<&str>,
        bit: Option<&str>,
        is_averaged: bool,
    ) -> Result<()> {
        let function = name.name.as_str();
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        let Some(label) = label else {
            let message = format!(
                "what '{function}' measures is kept nowhere: return it from a 'defcal measure' \
                 or assign it to a bit"
            );
            let detail = Detail::DiscardedCapture {
                function: function.to_owned(),
            };
            return Err(invalid(&message).with_detail(detail));
        };
        if OTHER_CAPTURES.contains(&function) {
            let message = format!(
                "'{function}' is not converted; there are {IQ_CAPTURE}, {BIT_CAPTURE} and \
                 {TRACE_CAPTURE}"
            );
            let detail = Detail::UnsupportedCapture {
                function: function.to_owned(),
            };
            return Err(unsupported(&message).with_detail(detail));
        }
        let wrong = |message: &str| {
            let takes = get_builtin_counts(function);
            invalid(message).with_detail(get_argument_count(function, takes, arguments.len()))
        };
        let [frame, length, others @ ..] = arguments else {
            let message = format!("'{function}' takes a frame and a duration or a filter");
            return Err(wrong(&message));
        };
        let frame = self.get_frame(frame)?;
        let filter = match self.get_filter(length)? {
            Filter::Duration(duration) => {
                self.add_block_time(&frame.track, duration);
                Filter::Duration(self.get_capture_duration(&frame, duration))
            }
            Filter::Weights(weights) => {
                self.add_block_time(&frame.track, weights.len() as f64 * SAMPLE_TIME);
                Filter::Weights(weights)
            }
        };
        let is_published = self.get_published(&frame).is_some();
        let (port, clock) = (frame.port.clone(), frame.clock.clone());
        // What is kept for a bit, and what an acquisition is kept under.
        let kept = label;
        let acq_label = self.get_capture_label(kept);
        let acquisition = match (function, filter, others) {
            (IQ_CAPTURE, Filter::Duration(duration), []) => PulseOperation::IqIntegration {
                port,
                clock,
                duration: Some(duration),
                acq_label,
                weights_a: None,
                weights_b: None,
                average_segment_repetitions: is_averaged,
            },
            (IQ_CAPTURE, Filter::Weights(weights), []) => PulseOperation::IqIntegration {
                port,
                clock,
                duration: None,
                acq_label,
                weights_a: Some(weights.clone()),
                weights_b: Some(weights),
                average_segment_repetitions: is_averaged,
            },
            (BIT_CAPTURE, Filter::Duration(duration), [] | [_, _]) => {
                let rotation = match others.first() {
                    // A cluster takes a rotation of 0 to 360 degrees.
                    Some(rotation) => self
                        .variables
                        .get_angle(rotation)?
                        .to_degrees()
                        .rem_euclid(360.0),
                    None => 0.0,
                };
                let threshold = match others.get(1) {
                    Some(threshold) => get_real(threshold, &self.variables)?,
                    None => 0.0,
                };
                PulseOperation::ThresholdedIqIntegration {
                    port,
                    clock,
                    duration,
                    acq_label,
                    acq_rotation: rotation,
                    acq_threshold: threshold,
                    average_segment_repetitions: is_averaged,
                    feedback_trigger_label: None,
                }
            }
            (TRACE_CAPTURE, Filter::Duration(duration), []) => PulseOperation::Trace {
                duration,
                port,
                clock,
                acq_label,
            },
            (BIT_CAPTURE | TRACE_CAPTURE, Filter::Weights(_), _) => {
                let message = format!(
                    "'{function}' with a filter that is not constant(1.0, duration) is not \
                     converted yet"
                );
                return Err(unsupported(&message));
            }
            (BIT_CAPTURE, _, _) => {
                let message = format!(
                    "'{BIT_CAPTURE}' takes a frame and a duration, or those and both a rotation \
                     and a threshold"
                );
                return Err(wrong(&message));
            }
            _ => {
                let message = format!("'{function}' takes a frame and a duration or a filter");
                return Err(wrong(&message));
            }
        };
        // A capture that is a 0 or a 1 is what a cluster plays on.
        let is_played_on = matches!(acquisition, PulseOperation::ThresholdedIqIntegration { .. });
        let sender = format!("{}-{}", frame.port, frame.clock);
        if is_published {
            // It starts when the frame is free, and the frame stays free.
            let aside = rules::get_capture_track(&frame);
            self.tracks
                .align(Some(&[frame.track.clone(), aside.clone()]));
            let mut busy = vec![aside.clone()];
            // Acquisitions that are numbered are each kept on their own, whatever bit they
            // are into.
            let ordered = bit.filter(|_| !self.is_numbered());
            busy.extend(ordered.map(tracks::get_bit_name));
            self.tracks
                .add(&mut self.schedule, Some(&busy), acquisition);
            if self.does_capture_hold_frame() {
                self.tracks
                    .align(Some(&[frame.track.clone(), aside.clone()]));
            }
            self.pulses.used.push(aside);
        } else {
            self.add_on_frame(&frame, bit, acquisition);
        }
        self.set_captured(kept, &sender, is_played_on);
        Ok(())
    }

    /// Notes what a capture measured into: the bit of that label, if it is one, holds it,
    /// and an `if` on the bit is played on what `sender`, the port and clock of the capture,
    /// sends. The capture is what was last added to the schedule.
    fn set_captured(&mut self, label: &str, sender: &str, is_played_on: bool) {
        let place = is_played_on.then_some(Place {
            schedule_id: self.schedule_id,
            position: self.schedule.operations.len().saturating_sub(1),
            inner: None,
        });
        // The bit of a measurement that a 'defcal' does has its qubit and its number.
        if let Some(measured) = self.measured.get_mut(label) {
            measured.place = place;
            // One capture is that of the measurement; more into the bit are acquisitions of
            // their own.
            if measured.is_captured {
                measured.index = self.computation.count_acquisition(label);
            }
            measured.is_captured = true;
            return;
        }
        if !self.registers.has_bit_label(label) {
            return;
        }
        self.measurements += 1;
        self.last_measurements
            .insert(sender.to_owned(), self.measurements);
        let measured = Measured {
            number: self.measurements,
            qubit: sender.to_owned(),
            label: label.to_owned(),
            place,
            is_conditional: self.conditional_frames.is_some(),
            index: self.computation.count_acquisition(label),
            is_captured: true,
        };
        self.bit_values.remove(label);
        self.computation.bits.remove(label);
        self.measured.insert(label.to_owned(), measured);
    }

    /// What a capture integrates over: a duration, or a waveform of real weights.
    fn get_filter(&self, expression: &Expression) -> Result<Filter> {
        let span = expression.span;
        let duration = if self.pulses.is_waveform(expression) {
            let weights: Vec<Complex64> =
                match self.pulses.get_waveform(expression, &self.variables)? {
                    Waveform::Constant {
                        amplitude,
                        duration,
                    } if amplitude == Complex64::new(1.0, 0.0) => {
                        return get_positive(span, duration).map(Filter::Duration);
                    }
                    Waveform::Constant {
                        amplitude,
                        duration,
                    } => vec![amplitude; (duration / SAMPLE_TIME).round() as usize],
                    Waveform::Samples(samples) => samples,
                    Waveform::Gaussian { .. } | Waveform::Drag { .. } => {
                        let message = "a filter that is a gaussian or a drag is not converted yet";
                        return Err(get_error(ErrorKind::Unsupported, span, message));
                    }
                };
            if weights.iter().any(|weight| weight.im != 0.0) {
                let message = "a filter with an imaginary part is not converted yet";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            }
            return Ok(Filter::Weights(
                weights.iter().map(|weight| weight.re).collect(),
            ));
        } else {
            self.variables.get_duration(expression)?
        };
        get_positive(span, duration).map(Filter::Duration)
    }

    fn get_frame(&self, expression: &Expression) -> Result<Frame> {
        let ExpressionKind::Identifier { name } = &expression.kind else {
            let message = "expected the name of a frame";
            return Err(get_error(ErrorKind::InvalidInput, expression.span, message));
        };
        self.pulses.get_frame(name).cloned().ok_or_else(|| {
            let message = format!(
                "'{name}' is not a frame; one is made with 'frame {name} = newframe(port, \
                 frequency, phase);'"
            );
            let detail = Detail::UnknownFrame { name: name.clone() };
            get_error(ErrorKind::InvalidInput, expression.span, &message).with_detail(detail)
        })
    }

    /// Adds an operation that keeps a frame busy, and a bit with it if one is given.
    pub(super) fn add_on_frame(
        &mut self,
        frame: &Frame,
        bit: Option<&str>,
        operation: impl Into<Operation>,
    ) {
        let track = frame.track.clone();
        let mut busy = vec![track.clone()];
        busy.extend(bit.map(tracks::get_bit_name));
        self.tracks.add(&mut self.schedule, Some(&busy), operation);
        self.pulses.used.push(track);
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

/// Whether a function is one that only a calibration calls: what plays on a frame, changes
/// it, reads it or acquires on it.
pub(super) fn is_of_calibration(function: &str) -> bool {
    const CALLS: &[&str] = &[
        "play",
        "set_phase",
        "shift_phase",
        "set_frequency",
        "shift_frequency",
        "set_scale",
        "shift_scale",
        "newframe",
    ];
    CALLS.contains(&function) || FRAME_READS.contains(&function) || is_capture(function)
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
                blocks.for_each(|block| add_all_statements(&block.statements, all));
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
    let ours = statement
        .annotations
        .iter()
        .rev()
        .filter_map(get_annotation);
    let Some((annotation, _, name)) = ours.into_iter().find(|(_, found, _)| found == keyword)
    else {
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

/// How many arguments each function that is built in to a calibration takes, by its name.
fn get_builtin_counts(name: &str) -> &'static [usize] {
    match name {
        "constant" | "scale" | "phase_shift" | "mix" | "sum" => &[2],
        "play" | "set_phase" | "shift_phase" | "set_frequency" | "shift_frequency" => &[2],
        "set_scale" | "shift_scale" | IQ_CAPTURE | TRACE_CAPTURE => &[2],
        "gaussian" | "sech" | NEW_FRAME => &[3],
        "drag" | "sine" | "gaussian_square" => &[4],
        BIT_CAPTURE => &[2, 4],
        "get_phase" | "get_frequency" | "get_scale" => &[1],
        _ => &[],
    }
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

/// The same error, of what a capture is assigned to.
fn of_capture(mut error: Error) -> Error {
    if let Some(
        Detail::UndeclaredBit { of_capture, .. }
        | Detail::IndexOutOfRange { of_capture, .. }
        | Detail::NotARegister { of_capture, .. },
    ) = error.detail.as_deref_mut()
    {
        *of_capture = true;
    }
    error
}

/// The error of a capture that is assigned to `size` bits of `name`.
fn get_capture_target(span: Span, name: &str, size: usize) -> Error {
    let detail = Detail::CaptureTarget {
        name: name.to_owned(),
        size: size as u64,
    };
    let message = "a capture is measured into one bit";
    get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
}

/// The error of a frame that would have a frequency below 0 Hz.
fn with_frequency(error: Error, frame: String, hertz: f64) -> Error {
    if hertz.is_finite() {
        error.with_detail(Detail::NegativeFrequency { frame, hertz })
    } else {
        error
    }
}

fn is_capture(name: &str) -> bool {
    [IQ_CAPTURE, BIT_CAPTURE, TRACE_CAPTURE].contains(&name) || OTHER_CAPTURES.contains(&name)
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
