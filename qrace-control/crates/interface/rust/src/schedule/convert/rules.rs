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

//! What a device's [`ProgramRules`] change in how a program is converted: what its gates
//! are, which measurements start together, what acquisitions are kept under and the frames
//! its calibrations play on.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::LazyLock;

use crate::error::Result;
use crate::qasm::ast::{ExpressionKind, Identifier, Operand, Program, Statement, StatementKind};
use crate::qasm::parse;

use super::calibrations::add_all_statements;
use super::pulses::{Frame, Waveform};
use super::{BIT_PROTOCOL, Converter, Definition, tracks};
use crate::schedule::device::{
    AcquisitionNaming, DeviceFrame, GateSet, MeasurementStart, ProgramRules,
};
use crate::schedule::gate::{DeviceOverrides, GateOperation, TwoQubitGate};
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::{Acquisition, CalibrationBlock};

const HARDWARE_PREFIX: char = '$';
/// What the track of a frame starts with.
pub(super) const FRAME_PREFIX: &str = "frame ";
/// The protocol of an acquisition that is integrated and not discriminated.
const INTEGRATION_PROTOCOL: &str = "SSBIntegrationComplex";
/// How far, in units of its grid, a duration may be from a point of it and be on it.
const GRID_TOLERANCE: f64 = 1e-6;

/// The gates of `stdgates.inc` that are more than `Rxy`, `Rz`, `CZ`, a Hadamard and a CX,
/// as `qelib1.inc` of OpenQASM 2 defines them.
const LIBRARY: &str = "\
gate u2(phi, lambda) q { U(pi/2, phi, lambda) q; }
gate cy a, b { sdg b; cx a, b; s b; }
gate cp(lambda) a, b { p(lambda/2) a; cx a, b; p(-lambda/2) b; cx a, b; p(lambda/2) b; }
gate cphase(lambda) a, b { cp(lambda) a, b; }
gate crx(theta) a, b {
    p(pi/2) b; cx a, b; U(-theta/2, 0, 0) b; cx a, b; U(theta/2, -pi/2, 0) b;
}
gate cry(theta) a, b { ry(theta/2) b; cx a, b; ry(-theta/2) b; cx a, b; }
gate crz(theta) a, b { rz(theta/2) b; cx a, b; rz(-theta/2) b; cx a, b; }
gate ch a, b { s b; h b; t b; cx a, b; tdg b; h b; sdg b; }
gate ccx a, b, c {
    h c; cx b, c; tdg c; cx a, c; t c; cx b, c; tdg c; cx a, c;
    t b; t c; h c; cx a, b; t a; tdg b; cx a, b;
}
gate cswap a, b, c { cx c, b; ccx a, b, c; cx c, b; }
gate cu(theta, phi, lambda, gamma) c, t {
    p(gamma) c; p((lambda + phi)/2) c; p((lambda - phi)/2) t; cx c, t;
    U(-theta/2, 0, -(phi + lambda)/2) t; cx c, t; U(theta/2, phi, 0) t;
}
";

/// A measurement that waits for those of the statements after it, to start with them.
#[derive(Clone, Debug)]
pub(super) struct Waiting {
    qubit: String,
    bit: Option<String>,
}

/// What converting by the rules of a device has to keep.
#[derive(Clone, Debug, Default)]
pub(super) struct Ruled {
    /// The measurements that are not added yet.
    waiting: Vec<Waiting>,
    /// The qubit last measured into each bit.
    bit_qubits: BTreeMap<String, String>,
    /// How many measurements and captures were numbered.
    measurements: u32,
    captures: u32,
    pub(super) acquisitions: Vec<Acquisition>,
    /// The measurements that are integrated, so give no 0 or 1 to play on.
    pub(super) integrated: BTreeSet<u64>,
    /// The calibrations that were timed.
    pub(super) blocks: Vec<CalibrationBlock>,
    /// How long each frame of the calibration that is timed has been busy, by its track.
    busy: Option<BTreeMap<String, f64>>,
    /// The gates of [`LIBRARY`], by name.
    pub(super) library: BTreeMap<String, Definition>,
    /// The elements of the program's qubits, those of `$i` that it names among them.
    qubits: Vec<String>,
}

fn get_track(name: &str) -> String {
    format!("frame {name}")
}

/// What a capture on a published frame keeps busy, which is not the frame.
pub(super) fn get_capture_track(frame: &Frame) -> String {
    format!("capture on {}", frame.track)
}

/// A `delay` of `seconds` on the grid: the nearest point, and of two the even one. The
/// number of nanoseconds is turned into seconds by a product, which decides which side of
/// halfway a duration such as 30 ns is on a grid of 4 ns, as for a duration that a program
/// writer computes so.
fn get_delay_on_grid(seconds: f64, grid: f64) -> f64 {
    let nanoseconds = (seconds * 1e15).round() / 1e6;
    get_steps((nanoseconds * 1e-9 / grid).round_ties_even(), grid)
}

/// The first point of the grid that is not before `seconds`.
fn get_ceiled_on_grid(seconds: f64, grid: f64) -> f64 {
    let steps = seconds / grid;
    let steps = match (steps - steps.round()).abs() < GRID_TOLERANCE {
        true => steps.round(),
        false => steps.ceil(),
    };
    get_steps(steps, grid)
}

/// `steps` of the grid, in seconds.
fn get_steps(steps: f64, grid: f64) -> f64 {
    // As the number of nanoseconds is written, where the grid is a whole number of them.
    let nanoseconds = grid * 1e9;
    match (nanoseconds - nanoseconds.round()).abs() < GRID_TOLERANCE {
        true => steps * nanoseconds.round() / 1e9,
        false => steps * grid,
    }
}

impl<'a> Converter<'a> {
    pub(super) fn get_rules(&self) -> Option<&'a ProgramRules> {
        let device = self.options.device.as_ref()?;
        device.program_rules.as_ref()
    }

    fn has_gate_set(&self) -> bool {
        self.get_rules()
            .is_some_and(|rules| rules.gates == GateSet::CzAndRotations)
    }

    /// Whether a gate is a swap that is done as CZs.
    pub(super) fn is_native_swap(&self, gate: &str) -> bool {
        gate == "swap" && self.has_gate_set()
    }

    /// Whether what is measured is numbered, and not kept under its bit.
    pub(super) fn is_numbered(&self) -> bool {
        self.get_rules()
            .is_some_and(|rules| rules.acquisitions == AcquisitionNaming::Numbered)
    }

    /// Whether a gate is one of the device's library, and not one the program defines.
    pub(super) fn is_library_gate(&self, gate: &str) -> bool {
        self.ruled.library.contains_key(gate) && !self.definitions.contains_key(gate)
    }

    /// Whether the definitions of the program are done gate by gate, as the library's are.
    pub(super) fn is_done_by_library(&self, gate: &str) -> bool {
        self.has_gate_set() && self.definitions.contains_key(gate)
    }

    /// What a program starts with: the device's qubits, gates and frames, and the wait at
    /// the start of each repetition.
    pub(super) fn add_rules(&mut self, program: &Program) -> Result<()> {
        let Some(rules) = self.get_rules() else {
            return Ok(());
        };
        self.registers.set_names(&rules.qubits);
        self.registers.set_scalar_index(rules.scalar_index);
        let mut statements = Vec::new();
        add_all_statements(&program.statements, &mut statements);
        self.ruled.qubits = self.registers.get_program_qubits(&statements);
        self.pulses.sampling = rules.waveforms;
        if rules.gates == GateSet::CzAndRotations {
            self.ruled.library = get_library();
        }
        self.add_published_frames(rules);
        self.add_retunings(&statements, rules);
        self.add_wait_on_all(rules.shot_start_delay);
        Ok(())
    }

    /// Makes the frames of the device ones that every calibration sees and that gates keep
    /// busy.
    fn add_published_frames(&mut self, rules: &ProgramRules) {
        for (name, frame) in &rules.frames {
            self.pulses.add_published(name, frame);
            let key = match frame.elements.as_slice() {
                [_] => frame.clock.clone(),
                [first, second] => tracks::get_coupler_key(first, second),
                _ => continue,
            };
            let frames = self.tracks.gate_frames.entry(key).or_default();
            frames.push(get_track(name));
        }
    }

    /// Sets each published frame whose frequency the program changes back to the device's.
    fn add_retunings(&mut self, statements: &[&Statement], rules: &ProgramRules) {
        for (name, frequency) in get_retuned(statements, rules) {
            let frame = &rules.frames[&name];
            let change = PulseOperation::SetClockFrequency {
                clock: frame.clock.clone(),
                frequency: Some(frequency),
            };
            let track = [get_track(&name)];
            self.tracks.add(&mut self.schedule, Some(&track), change);
        }
    }

    /// Waits on every qubit and frame, if `seconds` is above 0.
    fn add_wait_on_all(&mut self, seconds: f64) {
        if seconds > 0.0 {
            let idle = PulseOperation::IdlePulse { duration: seconds };
            self.tracks.add(&mut self.schedule, None, idle);
        }
    }

    /// The published frame that a frame is, if it is one.
    pub(super) fn get_published(&self, frame: &Frame) -> Option<&'a DeviceFrame> {
        let name = frame.track.strip_prefix("frame ")?;
        self.get_rules()?.frames.get(name)
    }

    /// Whether a track is that of a frame the device publishes.
    pub(super) fn is_published_track(&self, track: &str) -> bool {
        let Some(name) = track.strip_prefix(FRAME_PREFIX) else {
            return false;
        };
        let Some(rules) = self.get_rules() else {
            return false;
        };
        rules.frames.contains_key(name)
    }

    /// What a calibration that names these tracks holds, for the published frames among
    /// them: the frames, what captures on them, and their elements.
    pub(super) fn get_held(&self, tracks: &[String]) -> Vec<String> {
        let Some(rules) = self.get_rules() else {
            return Vec::new();
        };
        let mut held = BTreeSet::new();
        for track in tracks {
            let Some(name) = track.strip_prefix("frame ") else {
                continue;
            };
            let Some(frame) = rules.frames.get(name) else {
                continue;
            };
            held.insert(track.clone());
            held.insert(format!("capture on {track}"));
            held.extend(frame.elements.iter().cloned());
        }
        held.into_iter().collect()
    }

    /// The sign the phase that a program gives a frame has on its clock.
    pub(super) fn get_phase_sign(&self, frame: &Frame) -> f64 {
        match self.get_published(frame) {
            Some(published) if published.negates_phase => -1.0,
            _ => 1.0,
        }
    }

    /// Holds a published frame for the time a change of its phase or frequency takes.
    pub(super) fn add_frame_update(&mut self, frame: &Frame) {
        let Some(rules) = self.get_rules() else {
            return;
        };
        if rules.frame_update_duration > 0.0 && self.get_published(frame).is_some() {
            let idle = PulseOperation::IdlePulse {
                duration: rules.frame_update_duration,
            };
            self.add_on_frame(frame, None, idle);
        }
    }

    /// A waveform as a published frame plays it: one of samples that are all one value is
    /// a constant.
    pub(super) fn get_frame_waveform(&self, frame: &Frame, waveform: Waveform) -> Waveform {
        let Waveform::Samples(samples) = &waveform else {
            return waveform;
        };
        if self.get_published(frame).is_none() {
            return waveform;
        }
        let Some(&first) = samples.first() else {
            return waveform;
        };
        if !samples.iter().all(|&sample| sample == first) {
            return waveform;
        }
        Waveform::Constant {
            amplitude: first,
            duration: samples.len() as f64 / 1e9,
        }
    }

    /// The duration of a capture on a published frame, on the device's grid.
    pub(super) fn get_capture_duration(&self, frame: &Frame, duration: f64) -> f64 {
        match self.get_rules().and_then(|rules| rules.capture_grid) {
            Some(grid) if self.get_published(frame).is_some() => get_ceiled_on_grid(duration, grid),
            _ => duration,
        }
    }

    /// The label of a capture that is kept for `label`: its number where acquisitions are
    /// numbered.
    pub(super) fn get_capture_label(&mut self, label: &str) -> String {
        if !self.is_numbered() {
            return label.to_owned();
        }
        let numbered = format!("p[{}]", self.ruled.captures);
        self.ruled.captures += 1;
        self.ruled.acquisitions.push(Acquisition {
            label: numbered.clone(),
            bit: Some(label.to_owned()),
        });
        numbered
    }

    /// The gates on one qubit that are `Rxy` and `Rz`, or a Hadamard of those: what a
    /// gate is with the gate set of the device, and none without one.
    pub(super) fn get_native_gates(
        &self,
        gate: &str,
        angles: &[f64],
        qubit: &str,
    ) -> Option<Vec<GateOperation>> {
        if !self.has_gate_set() {
            return None;
        }
        let rxy = |theta: f64, phi: f64| GateOperation::Rxy {
            theta,
            phi,
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        };
        let rz = |theta: f64| GateOperation::Rz {
            theta,
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        };
        let u = |theta: f64, phi: f64, lambda: f64| {
            vec![
                rz(lambda.to_degrees()),
                rxy(theta.to_degrees(), 90.0),
                rz(phi.to_degrees()),
            ]
        };
        Some(match (gate, angles) {
            ("id" | "i" | "u0", _) => Vec::new(),
            ("x", []) => vec![rxy(180.0, 0.0)],
            ("y", []) => vec![rxy(180.0, 90.0)],
            ("sx", []) => vec![rxy(90.0, 0.0)],
            ("sxdg", []) => vec![rxy(-90.0, 0.0)],
            ("rx", &[theta]) => vec![rxy(theta.to_degrees(), 0.0)],
            ("ry", &[theta]) => vec![rxy(theta.to_degrees(), 90.0)],
            ("z", []) => vec![rz(180.0)],
            ("s", []) => vec![rz(90.0)],
            ("sdg", []) => vec![rz(-90.0)],
            ("t", []) => vec![rz(45.0)],
            ("tdg", []) => vec![rz(-45.0)],
            ("rz" | "p" | "u1" | "phase", &[theta]) => vec![rz(theta.to_degrees())],
            ("h", []) => vec![rz(180.0), rxy(90.0, 90.0)],
            ("U" | "u" | "u3", &[theta, phi, lambda]) => u(theta, phi, lambda),
            ("u2", &[phi, lambda]) => u(std::f64::consts::FRAC_PI_2, phi, lambda),
            _ => return None,
        })
    }

    /// Adds a CX or a swap as a CZ between Hadamards, with the gate set of the device.
    /// Says whether it did.
    pub(super) fn add_native_two_qubit_gate(
        &mut self,
        gate: &str,
        control: &str,
        target: &str,
    ) -> bool {
        if !self.has_gate_set() {
            return false;
        }
        let pairs: &[(&str, &str)] = match gate {
            "cx" | "CX" => &[(control, target)],
            "swap" => &[(control, target), (target, control), (control, target)],
            _ => return false,
        };
        for &(control, target) in pairs {
            self.add_hadamard(target);
            let cz = GateOperation::Cz(TwoQubitGate::new(control, target));
            let both = [control.to_owned(), target.to_owned()];
            self.tracks.add(&mut self.schedule, Some(&both), cz);
            self.add_hadamard(target);
        }
        true
    }

    fn add_hadamard(&mut self, qubit: &str) {
        let on_qubit = [qubit.to_owned()];
        for gate in self.get_native_gates("h", &[], qubit).unwrap_or_default() {
            self.tracks.add(&mut self.schedule, Some(&on_qubit), gate);
        }
    }

    /// Adds a `delay` on qubits by the device's grid, each qubit on its own. Says whether
    /// the device has one.
    pub(super) fn add_delay_on_grid(&mut self, duration: f64, qubits: Option<&[String]>) -> bool {
        let Some(grid) = self.get_rules().and_then(|rules| rules.delay_grid) else {
            return false;
        };
        let duration = get_delay_on_grid(duration, grid);
        let qubits = match qubits {
            Some(qubits) => qubits.to_vec(),
            None => self.ruled.qubits.clone(),
        };
        for qubit in qubits {
            if duration > 0.0 {
                let idle = PulseOperation::IdlePulse { duration };
                let on_qubit = [qubit];
                self.tracks.add(&mut self.schedule, Some(&on_qubit), idle);
            } else if self.timed_depth > 0 {
                self.tracks.touch(&[qubit]);
            }
        }
        true
    }

    /// Takes over the measurement of qubits into bits where the device's rules say when
    /// they start or what they are kept under. Says whether it did.
    pub(super) fn add_ruled_measurement(
        &mut self,
        qubits: &[String],
        bits: Option<&[String]>,
    ) -> Result<bool> {
        let Some(rules) = self.get_rules() else {
            return Ok(false);
        };
        let is_in_runs = rules.measurements == MeasurementStart::Runs;
        if !is_in_runs && !self.is_numbered() {
            return Ok(false);
        }
        if bits.is_none() && !self.is_numbered() {
            return Ok(false);
        }
        for (index, qubit) in qubits.iter().enumerate() {
            self.ruled.waiting.push(Waiting {
                qubit: qubit.clone(),
                bit: bits.map(|bits| bits[index].clone()),
            });
        }
        if !is_in_runs {
            self.add_waiting_measurements();
        }
        Ok(true)
    }

    /// Starts to time a calibration, and says whether it did: it does not for a device
    /// without rules, nor inside one that is timed.
    pub(super) fn open_calibration_block(&mut self) -> bool {
        let opens = self.get_rules().is_some() && self.ruled.busy.is_none();
        if opens {
            self.ruled.busy = Some(BTreeMap::new());
        }
        opens
    }

    /// Keeps the calibration that was timed.
    pub(super) fn close_calibration_block(&mut self, gate: Option<&str>, qubits: &[String]) {
        let busy = self.ruled.busy.take().unwrap_or_default();
        let mut duration = 0.0_f64;
        for seconds in busy.into_values() {
            duration = duration.max(seconds);
        }
        self.ruled.blocks.push(CalibrationBlock {
            gate: gate.map(str::to_owned),
            qubits: qubits.to_vec(),
            duration,
            frames: self.list_used_frames(),
        });
    }

    /// The names of the frames that the calibration in hand has used, each once.
    fn list_used_frames(&self) -> Vec<String> {
        let mut frames = Vec::new();
        for track in &self.pulses.used {
            if let Some(name) = track.strip_prefix(FRAME_PREFIX)
                && !frames.iter().any(|known| known == name)
            {
                frames.push(name.to_owned());
            }
        }
        frames
    }

    /// Notes that a frame of the calibration that is timed is busy for `seconds` more.
    pub(super) fn add_block_time(&mut self, track: &str, seconds: f64) {
        if let Some(busy) = &mut self.ruled.busy {
            *busy.entry(track.to_owned()).or_default() += seconds;
        }
    }

    /// Makes the frames among `tracks`, or all, of the calibration that is timed meet.
    pub(super) fn add_block_barrier(&mut self, tracks: Option<&[String]>) {
        let Some(busy) = &mut self.ruled.busy else {
            return;
        };
        let frames: Vec<String> = match tracks {
            Some(tracks) => tracks
                .iter()
                .filter(|track| track.starts_with(FRAME_PREFIX))
                .cloned()
                .collect(),
            None => busy.keys().cloned().collect(),
        };
        let mut end = 0.0_f64;
        for frame in &frames {
            if let Some(&seconds) = busy.get(frame) {
                end = end.max(seconds);
            }
        }
        for frame in frames {
            busy.insert(frame, end);
        }
    }

    /// How many measurements wait to be added.
    pub(super) fn get_waiting_count(&self) -> usize {
        self.ruled.waiting.len()
    }

    /// Waits, after the last statement of a repetition, as long as the device's rules say.
    pub(super) fn add_shot_end(&mut self) {
        if let Some(rules) = self.get_rules() {
            self.add_wait_on_all(rules.shot_end_delay);
        }
    }

    /// The wait that brings a published frame from the end of a play of `duration` to the
    /// grid; none for a frame of the program, or if it ends on the grid.
    pub(super) fn add_frame_padding(&mut self, frame: &Frame, duration: f64) {
        if self.get_published(frame).is_none() {
            return;
        }
        let Some(grid) = self.get_rules().and_then(|rules| rules.frame_grid) else {
            return;
        };
        let padding = get_ceiled_on_grid(duration, grid) - duration;
        // Less than half a nanosecond is what is left of rounding.
        if padding >= 0.5e-9 {
            let idle = PulseOperation::IdlePulse { duration: padding };
            self.add_on_frame(frame, None, idle);
        }
    }

    /// Whether a capture on a published frame holds the frame.
    pub(super) fn does_capture_hold_frame(&self) -> bool {
        self.get_rules()
            .is_some_and(|rules| rules.capture_holds_frame)
    }

    /// How long a delay of `seconds` on a published frame is.
    pub(super) fn get_frame_delay(&self, seconds: f64) -> f64 {
        match self.get_rules().and_then(|rules| rules.frame_grid) {
            Some(grid) => get_ceiled_on_grid(seconds, grid),
            None => seconds,
        }
    }

    /// Adds the measurements that wait: those of a run start together.
    pub(super) fn add_waiting_measurements(&mut self) {
        let waiting = std::mem::take(&mut self.ruled.waiting);
        if waiting.is_empty() {
            return;
        }
        let is_in_runs = self
            .get_rules()
            .is_some_and(|rules| rules.measurements == MeasurementStart::Runs);
        let head = get_first_run(&waiting);
        self.tracks.align(Some(&head));
        for Waiting { qubit, bit } in waiting {
            self.add_waiting_measurement(qubit, bit, is_in_runs);
        }
    }

    /// Adds one measurement that waited.
    fn add_waiting_measurement(&mut self, qubit: String, bit: Option<String>, is_in_runs: bool) {
        let on_qubit = [qubit.clone()];
        if is_in_runs {
            // One into a bit that was measured into follows what did.
            let before = bit.as_ref().and_then(|bit| self.ruled.bit_qubits.get(bit));
            if let Some(before) = before.filter(|before| **before != qubit) {
                self.tracks.align(Some(&[before.clone(), qubit.clone()]));
            }
        }
        let (label, protocol) = self.get_measurement_label(bit.as_ref());
        let measurement = GateOperation::Measure {
            qubits: on_qubit.to_vec(),
            acq_label: label,
            acq_protocol: Some(protocol.to_owned()),
            average_segment_repetitions: false,
            feedback_trigger_label: None,
            device_overrides: DeviceOverrides::new(),
        };
        let mut busy = on_qubit.to_vec();
        // In a run the bits say what follows what, and are not busy themselves.
        if !is_in_runs {
            busy.extend(bit.as_deref().map(tracks::get_bit_name));
        }
        self.tracks
            .add(&mut self.schedule, Some(&busy), measurement);
        let Some(bit) = bit else {
            return;
        };
        self.set_measured(&on_qubit, std::slice::from_ref(&bit), true);
        if self.is_numbered() {
            self.ruled.integrated.insert(self.measurements);
        }
        self.ruled.bit_qubits.insert(bit, qubit);
    }

    /// The label and the protocol a measurement into `bit` is acquired with.
    fn get_measurement_label(&mut self, bit: Option<&String>) -> (Option<String>, &'static str) {
        if !self.is_numbered() {
            return (bit.cloned(), BIT_PROTOCOL);
        }
        let label = format!("m[{}]", self.ruled.measurements);
        self.ruled.measurements += 1;
        self.ruled.acquisitions.push(Acquisition {
            label: label.clone(),
            bit: bit.cloned(),
        });
        (Some(label), INTEGRATION_PROTOCOL)
    }

    /// Adds the measurements that wait before a statement that does not start with them.
    pub(super) fn end_run_before(&mut self, statement: &Statement) {
        if !self.ruled.waiting.is_empty() && self.is_end_of_run(statement) {
            self.add_waiting_measurements();
        }
    }

    /// Whether the measurements that wait do not start with those of a statement, or after it.
    fn is_end_of_run(&self, statement: &Statement) -> bool {
        match &statement.kind {
            StatementKind::QuantumGate { name, .. } => {
                !matches!(name.name.as_str(), "id" | "i" | "u0")
                    || self.definitions.contains_key(&name.name)
                    || self.pulses.has_calibration(&name.name)
            }
            StatementKind::DelayInstruction { .. }
            | StatementKind::QuantumBarrier { .. }
            | StatementKind::QuantumReset { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::Box { .. }
            | StatementKind::BranchingStatement { .. }
            | StatementKind::SwitchStatement { .. }
            | StatementKind::WhileLoop { .. } => true,
            _ => false,
        }
    }
}

/// The qubits of the run at the head of those that wait: up to a bit that is measured into
/// twice.
fn get_first_run(waiting: &[Waiting]) -> Vec<String> {
    let mut bits = BTreeSet::new();
    let mut qubits = Vec::new();
    for measurement in waiting {
        if let Some(bit) = &measurement.bit
            && !bits.insert(bit)
        {
            break;
        }
        qubits.push(measurement.qubit.clone());
    }
    qubits
}

/// The syntax tree of [`LIBRARY`], parsed once: a test parses it.
fn get_library_program() -> Option<&'static Program> {
    static PROGRAM: LazyLock<Option<Program>> = LazyLock::new(|| parse(LIBRARY).ok());
    PROGRAM.as_ref()
}

/// The gates of [`LIBRARY`], by name.
fn get_library() -> BTreeMap<String, Definition> {
    let mut library = BTreeMap::new();
    let Some(program) = get_library_program() else {
        return library;
    };
    for statement in &program.statements {
        let StatementKind::QuantumGateDefinition {
            name,
            arguments,
            qubits,
            body,
        } = &statement.kind
        else {
            continue;
        };
        let get_names =
            |identifiers: &[Identifier]| identifiers.iter().map(|one| one.name.clone()).collect();
        let definition = Definition {
            angles: get_names(arguments),
            qubits: get_names(qubits),
            body: body.clone(),
            // `cswap` uses `ccx`, which uses gates that are built in.
            depth: 3,
            file: None::<Rc<str>>,
        };
        library.insert(name.name.clone(), definition);
    }
    library
}

/// The published frames whose frequency a program changes, each with the frequency it is
/// set back to, in the order of their first change.
fn get_retuned(statements: &[&Statement], rules: &ProgramRules) -> Vec<(String, f64)> {
    let mut bodies = Vec::new();
    for statement in statements {
        if let StatementKind::CalibrationStatement { body }
        | StatementKind::CalibrationDefinition { body, .. } = &statement.kind
        {
            add_all_statements(body, &mut bodies);
        }
    }
    let mut retuned: Vec<(String, f64)> = Vec::new();
    for statement in bodies {
        if let Some(name) = get_retuned_name(statement)
            && let Some(frame) = rules.frames.get(name)
            && !retuned.iter().any(|(other, _)| other == name)
        {
            retuned.push((name.to_owned(), frame.frequency));
        }
    }
    retuned
}

/// The name of the frame whose frequency a statement changes.
fn get_retuned_name(statement: &Statement) -> Option<&str> {
    let StatementKind::ExpressionStatement { expression } = &statement.kind else {
        return None;
    };
    let ExpressionKind::FunctionCall { name, arguments } = &expression.kind else {
        return None;
    };
    if !matches!(name.name.as_str(), "set_frequency" | "shift_frequency") {
        return None;
    }
    match &arguments.first()?.kind {
        ExpressionKind::Identifier { name } => Some(name),
        _ => None,
    }
}

/// The number of a hardware qubit that an operand names, if it names one.
pub(super) fn get_hardware_number(operand: &Operand) -> Option<u32> {
    match operand {
        Operand::Identifier(identifier) => {
            identifier.name.strip_prefix(HARDWARE_PREFIX)?.parse().ok()
        }
        Operand::IndexedIdentifier(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_defines_the_gates_it_is_for() {
        let library = get_library();

        for name in [
            "u2", "cy", "cp", "cphase", "crx", "cry", "crz", "ch", "ccx", "cswap", "cu",
        ] {
            assert!(library.contains_key(name), "{name}");
        }
    }
}
