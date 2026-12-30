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

//! What a calibration declares: ports, frames, waveforms and the `defcal`s of a program.
//!
//! A frame is a port and a clock, as qblox-scheduler has them. A name of a program has no `:`
//! or `.` in it, so the last `_` of a port's name stands for the `:` of the port, and the last
//! `_` of a frame's name for the `.` of its clock: the frame `q0_01` on the port `q0_mw` is the
//! clock `q0.01` on the port `q0:mw`. An annotation before the declaration names the port or
//! the clock outright, which is also how two frames are on one port and clock.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::rc::Rc;

use super::calibrations::get_argument_count;
use super::calibrations::in_function;
use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{
    BinaryOperator, ClassicalType, Expression, ExpressionKind, Span, Statement, UnaryOperator,
};
use num_complex::Complex64;

use super::get_error;
use super::values::Variables;
use crate::schedule::device::{DeviceFrame, WaveformSampling};
use crate::schedule::pulse::{PulseOperation, get_numerical_pulse};

/// How many samples of a waveform that is written as a list there are in a second.
const SAMPLES_PER_SECOND: f64 = 1e9;
/// How many samples a waveform that is worked out sample by sample has at most: 1 ms.
const MAX_SAMPLES: f64 = 1e6;
/// The most samples all the waveforms of a program that are worked out sample by sample
/// have: every one is kept, and a schedule of more is more than is compiled for anything.
const MAX_ALL_SAMPLES: usize = 16_000_000;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Frame {
    /// What the frame is called among the qubits and bits, which are busy as it is: no
    /// qubit has a space in its name.
    pub(super) track: String,
    pub(super) port: String,
    pub(super) clock: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Waveform {
    Constant {
        amplitude: Complex64,
        duration: f64,
    },
    Gaussian {
        amplitude: Complex64,
        duration: f64,
        sigma: f64,
    },
    Drag {
        amplitude: Complex64,
        duration: f64,
        sigma: f64,
        beta: f64,
    },
    /// One value for each nanosecond.
    Samples(Vec<Complex64>),
}

impl Waveform {
    /// The pulse that plays the waveform on a frame.
    pub(super) fn get_pulse(&self, frame: &Frame) -> PulseOperation {
        let (port, clock) = (frame.port.clone(), frame.clock.clone());
        match self {
            Self::Constant {
                amplitude,
                duration,
            } => PulseOperation::SquarePulse {
                amplitude: *amplitude,
                duration: *duration,
                port,
                clock,
                phase: 0.0,
            },
            Self::Gaussian {
                amplitude,
                duration,
                sigma,
            } => {
                let (amplitude, phase) = get_amplitude_and_phase(*amplitude);
                PulseOperation::GaussPulse {
                    amplitude,
                    duration: *duration,
                    port,
                    clock,
                    sigma: Some(*sigma),
                    phase,
                }
            }
            Self::Drag {
                amplitude,
                duration,
                sigma,
                beta,
            } => {
                let (amplitude, phase) = get_amplitude_and_phase(*amplitude);
                PulseOperation::DragPulse {
                    amplitude,
                    beta: *beta,
                    duration: *duration,
                    port,
                    clock,
                    sigma: Some(*sigma),
                    phase,
                }
            }
            Self::Samples(samples) => get_numerical_pulse(samples.clone(), port, clock),
        }
    }

    /// How long the waveform lasts, in seconds.
    fn get_duration(&self) -> f64 {
        match self {
            Self::Constant { duration, .. }
            | Self::Gaussian { duration, .. }
            | Self::Drag { duration, .. } => *duration,
            Self::Samples(samples) => samples.len() as f64 / SAMPLES_PER_SECOND,
        }
    }

    /// The value of the waveform at each nanosecond, as a cluster plays it. `span` is where
    /// it is written.
    fn get_samples(&self, span: Span) -> Result<Vec<Complex64>> {
        match self {
            Self::Samples(samples) => Ok(samples.clone()),
            Self::Constant {
                amplitude,
                duration,
            } => Ok(vec![*amplitude; get_sample_count(*duration, span)?]),
            Self::Gaussian {
                amplitude,
                duration,
                sigma,
            } => get_drag_samples(*amplitude, *duration, *sigma, 0.0, span),
            Self::Drag {
                amplitude,
                duration,
                sigma,
                beta,
            } => get_drag_samples(*amplitude, *duration, *sigma, *beta, span),
        }
    }

    pub(super) fn get_scaled(self, factor: Complex64) -> Self {
        match self {
            Self::Constant {
                amplitude,
                duration,
            } => Self::Constant {
                amplitude: amplitude * factor,
                duration,
            },
            Self::Gaussian {
                amplitude,
                duration,
                sigma,
            } => Self::Gaussian {
                amplitude: amplitude * factor,
                duration,
                sigma,
            },
            Self::Drag {
                amplitude,
                duration,
                sigma,
                beta,
            } => Self::Drag {
                amplitude: amplitude * factor,
                duration,
                sigma,
                beta,
            },
            Self::Samples(samples) => {
                Self::Samples(samples.into_iter().map(|sample| sample * factor).collect())
            }
        }
    }
}

/// How many nanoseconds a waveform that is worked out sample by sample lasts.
fn get_sample_count(duration: f64, span: Span) -> Result<usize> {
    let count = duration * SAMPLES_PER_SECOND;
    let whole = count.round();
    let message = if (count - whole).abs() > 1e-6 || whole < 1.0 {
        "a waveform that is worked out sample by sample lasts a whole number of nanoseconds"
    } else if whole > MAX_SAMPLES {
        "a waveform that is worked out sample by sample lasts at most 1 ms"
    } else {
        return Ok(whole as usize);
    };
    Err(get_error(ErrorKind::InvalidInput, span, message))
}

/// The time of each sample of a waveform, in seconds from its start.
fn get_times(duration: f64, span: Span) -> Result<Vec<f64>> {
    let count = get_sample_count(duration, span)?;
    Ok((0..count)
        .map(|index| index as f64 / SAMPLES_PER_SECOND)
        .collect())
}

/// A Gaussian and, times `beta`, its derivative as the other quadrature, each moved so that
/// its ends average to zero: what a cluster plays for a `GaussPulse` and a `DRAGPulse`.
fn get_drag_samples(
    amplitude: Complex64,
    duration: f64,
    sigma: f64,
    beta: f64,
    span: Span,
) -> Result<Vec<Complex64>> {
    let times = get_times(duration, span)?;
    let center = duration / 2.0;
    let mut gaussian: Vec<f64> = times
        .iter()
        .map(|time| (-0.5 * (time - center).powi(2) / sigma.powi(2)).exp())
        .collect();
    let mut derivative: Vec<f64> = times
        .iter()
        .zip(&gaussian)
        .map(|(time, value)| -beta * (time - center) / sigma.powi(2) * value)
        .collect();
    for samples in [&mut gaussian, &mut derivative] {
        let average = (samples[0] + samples[samples.len() - 1]) / 2.0;
        samples.iter_mut().for_each(|sample| *sample -= average);
    }
    let samples = gaussian.iter().zip(&derivative);
    Ok(samples
        .map(|(in_phase, quadrature)| Complex64::new(*in_phase, *quadrature) * amplitude)
        .collect())
}

/// A real amplitude as it is; a complex one as its size and its angle in degrees.
fn get_amplitude_and_phase(amplitude: Complex64) -> (f64, f64) {
    match amplitude.im == 0.0 {
        true => (amplitude.re, 0.0),
        false => (amplitude.norm(), amplitude.arg().to_degrees()),
    }
}

/// An argument of a `defcal`: a name the body uses, or the value a call must have.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Argument {
    Name(String),
    Value(f64),
}

/// A qubit of a `defcal`: a hardware qubit, or a name for any qubit.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Target {
    Qubit(String),
    Any(String),
}

#[derive(Debug, Clone)]
pub(super) struct Calibration {
    pub(super) name: String,
    pub(super) arguments: Vec<Argument>,
    pub(super) qubits: Vec<Target>,
    /// The type each argument that is a name is declared with.
    pub(super) types: BTreeMap<String, ClassicalType>,
    pub(super) body: Vec<Statement>,
    /// The file it is written in; none for the program itself.
    pub(super) file: Option<Rc<str>>,
}

impl Calibration {
    /// How closely the calibration is for a gate on these qubits with these angles: the
    /// hardware qubits and the values it names, if it is for the gate at all.
    fn get_closeness(
        &self,
        name: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Option<(usize, usize)> {
        if self.name != name || self.arguments.len() != angles.len() {
            return None;
        }
        if self.qubits.len() != qubits.len() {
            return None;
        }
        Some((
            self.count_named_qubits(qubits)?,
            self.count_named_values(angles)?,
        ))
    }

    /// How many hardware qubits the calibration names, if each is the one of the gate.
    fn count_named_qubits(&self, qubits: &[String]) -> Option<usize> {
        let mut count = 0;
        for (target, qubit) in self.qubits.iter().zip(qubits) {
            match target {
                Target::Qubit(named) if named == qubit => count += 1,
                Target::Qubit(_) => return None,
                Target::Any(_) => {}
            }
        }
        Some(count)
    }

    /// How many angles the calibration names, if each is the one of the gate.
    fn count_named_values(&self, angles: &[f64]) -> Option<usize> {
        let mut count = 0;
        for (argument, angle) in self.arguments.iter().zip(angles) {
            match argument {
                Argument::Value(value) if is_same_angle(*value, *angle) => count += 1,
                Argument::Value(_) => return None,
                Argument::Name(_) => {}
            }
        }
        Some(count)
    }
}

fn is_same_angle(lhs: f64, rhs: f64) -> bool {
    (lhs - rhs).abs() <= 1e-9 * lhs.abs().max(rhs.abs()).max(1.0)
}

#[derive(Clone, Debug, Default)]
struct Scope {
    ports: BTreeMap<String, String>,
    frames: BTreeMap<String, Frame>,
    waveforms: BTreeMap<String, Waveform>,
}

/// A calibration whose statements are being converted.
#[derive(Debug, Clone)]
pub(super) struct Body {
    /// What a capture that the body returns is kept under.
    pub(super) label: Option<String>,
    /// How many calls of subroutines were being done when it started: a `return` in one
    /// more is that subroutine's.
    pub(super) calls: usize,
}

/// What the calibrations of a program have declared so far.
#[derive(Clone, Debug)]
pub(super) struct Pulses {
    /// What every calibration sees, then what the body of the `defcal` in use declared.
    scopes: Vec<Scope>,
    pub(super) calibrations: Vec<Calibration>,
    /// The frequency each clock has now, in hertz.
    pub(super) frequencies: BTreeMap<String, f64>,
    /// For each clock, in degrees: the phase its frame was made with, and what the program
    /// has shifted it by since the schedule started.
    pub(super) phases: BTreeMap<String, f64>,
    /// For each clock, in degrees: what its phase is by now, as `get_phase` reads it.
    pub(super) current_phases: BTreeMap<String, f64>,
    /// The frames that have changed the phase of each clock.
    pub(super) phase_frames: BTreeMap<String, BTreeSet<String>>,
    /// The clocks whose phase is changed in an `if` on what is measured.
    pub(super) conditional_phases: BTreeSet<String>,
    /// The qubit each name of the `defcal` in use stands for.
    pub(super) qubits: BTreeMap<String, String>,
    /// The frames the calibration in hand has put an operation on.
    pub(super) used: Vec<String>,
    /// The first qubit of the `defcal` in use: a frame its body makes starts when it does.
    pub(super) start: Option<String>,
    /// Whether the body of the `defcal` in use has returned a capture.
    pub(super) is_returned: bool,
    /// Whether the capture the `defcal measure` in use returns is averaged over the repetitions: it is
    /// of a `measure` that keeps no bit.
    pub(super) is_averaged: bool,
    /// The calibrations whose statements are being converted, the innermost last.
    pub(super) bodies: Vec<Body>,
    /// What the amplitude of what is played on each frame is multiplied by, if not by 1.
    pub(super) scales: BTreeMap<String, f64>,
    /// How many samples the waveforms that were worked out sample by sample have, in all.
    samples: Cell<usize>,
    /// How the device samples a waveform that is written as a function.
    pub(super) sampling: WaveformSampling,
    /// What the calibration in hand holds for the published frames it is on: what a
    /// `barrier` of it without operands is on, where there is any.
    pub(super) held: Vec<String>,
}

impl Default for Pulses {
    fn default() -> Self {
        Self {
            scopes: vec![Scope::default()],
            calibrations: Vec::new(),
            frequencies: BTreeMap::new(),
            phases: BTreeMap::new(),
            current_phases: BTreeMap::new(),
            phase_frames: BTreeMap::new(),
            conditional_phases: BTreeSet::new(),
            qubits: BTreeMap::new(),
            used: Vec::new(),
            start: None,
            is_returned: false,
            is_averaged: false,
            bodies: Vec::new(),
            scales: BTreeMap::new(),
            samples: Cell::new(0),
            sampling: WaveformSampling::default(),
            held: Vec::new(),
        }
    }
}

impl Pulses {
    pub(super) fn open_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    pub(super) fn close_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// Whether the innermost scope has a port, a frame or a waveform of this name.
    pub(super) fn has(&self, name: &str) -> bool {
        self.scopes.last().is_some_and(|scope| {
            scope.ports.contains_key(name)
                || scope.frames.contains_key(name)
                || scope.waveforms.contains_key(name)
        })
    }

    /// Whether a port, a frame or a waveform of this name is seen here.
    pub(super) fn has_any(&self, name: &str) -> bool {
        self.get_port(name).is_some()
            || self.get_frame(name).is_some()
            || self.get_stored_waveform(name).is_some()
    }

    /// `let name = of;`: the port, the frame or the waveform of a name under another, until
    /// the scope ends. A frame under two names is one frame: what is on one is on the other.
    pub(super) fn add_alias(&mut self, name: &str, of: &str) {
        let port = self.get_port(of).cloned();
        let frame = self.get_frame(of).cloned();
        let waveform = self.get_stored_waveform(of).cloned();
        let Some(scope) = self.scopes.last_mut() else {
            return;
        };
        if let Some(port) = port {
            scope.ports.insert(name.to_owned(), port);
        } else if let Some(frame) = frame {
            scope.frames.insert(name.to_owned(), frame);
        } else if let Some(waveform) = waveform {
            scope.waveforms.insert(name.to_owned(), waveform);
        }
    }

    /// Whether the program has a `defcal` at all.
    pub(super) fn has_calibrations(&self) -> bool {
        !self.calibrations.is_empty()
    }

    pub(super) fn has_calibration(&self, name: &str) -> bool {
        self.calibrations
            .iter()
            .any(|calibration| calibration.name == name)
    }

    /// The arguments and qubits that the `defcal`s of a gate take: `given`, if one of them
    /// takes that, else those of the last one written; none if there is none.
    pub(super) fn get_arity(&self, name: &str, given: (usize, usize)) -> Option<(usize, usize)> {
        let arities = (self.calibrations.iter())
            .filter(|calibration| calibration.name == name)
            .map(|calibration| (calibration.arguments.len(), calibration.qubits.len()));
        let arities: Vec<(usize, usize)> = arities.collect();
        if arities.contains(&given) {
            return Some(given);
        }
        arities.last().copied()
    }

    /// The `defcal` for a gate on these qubits with these angles: the one that names most of
    /// the qubits, then most of the angles, then the last one written.
    pub(super) fn find_calibration(
        &self,
        name: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Option<usize> {
        let mut best = None;
        for (index, calibration) in self.calibrations.iter().enumerate() {
            if let Some(closeness) = calibration.get_closeness(name, angles, qubits) {
                best = best.max(Some((closeness, index)));
            }
        }
        best.map(|(_, index)| index)
    }

    /// Adds a frame that the device publishes, which every calibration sees.
    pub(super) fn add_published(&mut self, name: &str, published: &DeviceFrame) {
        let frame = Frame {
            track: format!("frame {name}"),
            port: published.port.clone(),
            clock: published.clock.clone(),
        };
        self.frequencies
            .insert(published.clock.clone(), published.frequency);
        self.phases.insert(published.clock.clone(), 0.0);
        if let Some(scope) = self.scopes.first_mut() {
            scope.frames.insert(name.to_owned(), frame);
        }
    }

    /// Adds a port of this name, which is `port` in qblox-scheduler if that is given.
    pub(super) fn add_port(&mut self, name: &str, port: Option<&str>) {
        let port = match port {
            Some(port) => port.to_owned(),
            None => replace_last_underscore(name, ':'),
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.ports.insert(name.to_owned(), port);
        }
    }

    pub(super) fn get_port(&self, name: &str) -> Option<&String> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.ports.get(name))
    }

    /// Adds a frame of this name on a port, and gives it back. Its clock is `clock` if that
    /// is given.
    pub(super) fn add_frame(&mut self, name: &str, port: &str, clock: Option<&str>) -> Frame {
        let clock = match clock {
            Some(clock) => clock.to_owned(),
            None => replace_last_underscore(name, '.'),
        };
        let frame = Frame {
            track: format!("frame {name}"),
            port: port.to_owned(),
            clock,
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.frames.insert(name.to_owned(), frame.clone());
        }
        frame
    }

    pub(super) fn get_frame(&self, name: &str) -> Option<&Frame> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.frames.get(name))
    }

    pub(super) fn add_waveform(&mut self, name: &str, waveform: Waveform) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.waveforms.insert(name.to_owned(), waveform);
        }
    }

    fn get_stored_waveform(&self, name: &str) -> Option<&Waveform> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.waveforms.get(name))
    }

    /// Whether an expression is written as a waveform is: a name of one, a call or a list.
    pub(super) fn is_waveform(&self, expression: &Expression) -> bool {
        match &expression.kind {
            ExpressionKind::Identifier { name } => self.get_stored_waveform(name).is_some(),
            ExpressionKind::FunctionCall { .. } | ExpressionKind::ArrayLiteral { .. } => true,
            _ => false,
        }
    }

    /// The waveform an expression is: the name of one, a list of samples, or a call of one of
    /// the functions of OpenPulse.
    pub(super) fn get_waveform(
        &self,
        expression: &Expression,
        variables: &Variables,
    ) -> Result<Waveform> {
        let span = expression.span;
        let waveform = match &expression.kind {
            ExpressionKind::FunctionCall { name, arguments } => self
                .get_waveform_of_call(span, &name.name, arguments, variables)
                .map_err(|error| in_function(error, &name.name)),
            _ => self.get_written_waveform(expression, variables),
        };
        self.count_samples(span, waveform)
    }

    /// Counts the samples of a waveform that is worked out sample by sample.
    #[inline(never)]
    fn count_samples(&self, span: Span, waveform: Result<Waveform>) -> Result<Waveform> {
        if let Ok(Waveform::Samples(samples)) = &waveform {
            let count = self.samples.get().saturating_add(samples.len());
            self.samples.set(count);
            if count > MAX_ALL_SAMPLES {
                let message = format!(
                    "the waveforms of the program that are worked out sample by sample have \
                     more than {MAX_ALL_SAMPLES} samples in all"
                );
                return Err(get_error(ErrorKind::InvalidInput, span, &message));
            }
        }
        waveform
    }

    /// A waveform that is not a call.
    #[inline(never)]
    fn get_written_waveform(
        &self,
        expression: &Expression,
        variables: &Variables,
    ) -> Result<Waveform> {
        let span = expression.span;
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        match &expression.kind {
            ExpressionKind::Identifier { name } => {
                self.get_stored_waveform(name).cloned().ok_or_else(|| {
                    let message = format!("'{name}' is not a waveform");
                    invalid(&message).with_detail(get_not_a_waveform(expression))
                })
            }
            ExpressionKind::ArrayLiteral { values } => {
                if values.is_empty() {
                    return Err(invalid("a waveform has at least one sample"));
                }
                let samples = values.iter().map(|value| get_complex(value, variables));
                Ok(Waveform::Samples(samples.collect::<Result<_>>()?))
            }
            _ => {
                let message = "expected a waveform: a name of one, a list of samples, or a call \
                     such as gaussian(0.5, 20ns, 5ns)";
                Err(invalid(message).with_detail(get_not_a_waveform(expression)))
            }
        }
    }

    /// The waveform a call makes. A waveform may be made of others, one inside another, so
    /// what takes waveforms is in methods of its own, and the frames they keep small.
    fn get_waveform_of_call(
        &self,
        span: Span,
        name: &str,
        arguments: &[Expression],
        variables: &Variables,
    ) -> Result<Waveform> {
        match (name, arguments) {
            ("scale", [waveform, factor]) => {
                let waveform = self.get_waveform(waveform, variables)?;
                Ok(waveform.get_scaled(get_complex(factor, variables)?))
            }
            ("phase_shift", [waveform, angle]) => {
                self.get_shifted_waveform(waveform, angle, variables)
            }
            ("mix" | "sum", [first, second]) => {
                self.get_combined_waveform(span, name, [first, second], variables)
            }
            _ => self.get_generated_waveform(span, name, arguments, variables),
        }
    }

    fn get_shifted_waveform(
        &self,
        waveform: &Expression,
        angle: &Expression,
        variables: &Variables,
    ) -> Result<Waveform> {
        let waveform = self.get_waveform(waveform, variables)?;
        let angle = variables.get_angle(angle)?;
        Ok(waveform.get_scaled(Complex64::from_polar(1.0, angle)))
    }

    /// The samples of two waveforms, multiplied for `mix` and added for `sum`.
    fn get_combined_waveform(
        &self,
        span: Span,
        name: &str,
        waveforms: [&Expression; 2],
        variables: &Variables,
    ) -> Result<Waveform> {
        let [first_of, second_of] = waveforms;
        let first = self.get_waveform(first_of, variables)?;
        let (length, first) = (first.get_duration(), first.get_samples(first_of.span)?);
        let second = self.get_waveform(second_of, variables)?;
        let (other_length, second) = (second.get_duration(), second.get_samples(second_of.span)?);
        combine_samples(span, name, (length, &first), (other_length, &second))
    }

    /// What a call makes that takes no waveform.
    #[inline(never)]
    fn get_generated_waveform(
        &self,
        span: Span,
        name: &str,
        arguments: &[Expression],
        variables: &Variables,
    ) -> Result<Waveform> {
        if self.sampling == WaveformSampling::Openpulse
            && let Some(waveform) = get_openpulse_waveform(span, name, arguments, variables)?
        {
            return Ok(waveform);
        }
        match (name, arguments) {
            ("constant", [amplitude, duration]) => Ok(Waveform::Constant {
                amplitude: get_complex(amplitude, variables)?,
                duration: get_length(duration, "duration", variables)?,
            }),
            ("gaussian", [amplitude, duration, sigma]) => Ok(Waveform::Gaussian {
                amplitude: get_complex(amplitude, variables)?,
                duration: get_length(duration, "duration", variables)?,
                sigma: get_length(sigma, "sigma", variables)?,
            }),
            ("drag", [amplitude, duration, sigma, beta]) => Ok(Waveform::Drag {
                amplitude: get_complex(amplitude, variables)?,
                duration: get_length(duration, "duration", variables)?,
                sigma: get_length(sigma, "sigma", variables)?,
                beta: get_real(beta, variables)?,
            }),
            ("sine", [amplitude, duration, frequency, phase]) => {
                get_sine(span, [amplitude, duration, frequency, phase], variables)
            }
            ("sech", [amplitude, duration, sigma]) => {
                get_sech(span, [amplitude, duration, sigma], variables)
            }
            ("gaussian_square", [amplitude, duration, width, sigma]) => {
                get_gaussian_square(span, [amplitude, duration, width, sigma], variables)
            }
            _ => Err(get_wrong_waveform(span, name, arguments.len())),
        }
    }
}

/// A duration or a sigma of a waveform, which is above 0. `what` is what it is.
fn get_length(expression: &Expression, what: &str, variables: &Variables) -> Result<f64> {
    let length = variables.get_duration(expression)?;
    if length <= 0.0 {
        let message = format!("the {what} of a waveform is above 0");
        let error = get_error(ErrorKind::InvalidInput, expression.span, &message);
        return Err(error.with_detail(Detail::EmptyWaveform {}));
    }
    Ok(length)
}

/// `sine(amplitude, duration, frequency, phase)`
fn get_sine(span: Span, arguments: [&Expression; 4], variables: &Variables) -> Result<Waveform> {
    let [amplitude, duration, frequency, phase] = arguments;
    let amplitude = get_complex(amplitude, variables)?;
    let times = get_times(get_length(duration, "duration", variables)?, span)?;
    let frequency = get_real(frequency, variables)?;
    let phase = variables.get_angle(phase)?;
    let get_sample = |time: &f64| amplitude * (TAU * frequency * time + phase).sin();
    Ok(Waveform::Samples(times.iter().map(get_sample).collect()))
}

/// `sech(amplitude, duration, sigma)`
fn get_sech(span: Span, arguments: [&Expression; 3], variables: &Variables) -> Result<Waveform> {
    let [amplitude, duration, sigma] = arguments;
    let amplitude = get_complex(amplitude, variables)?;
    let duration = get_length(duration, "duration", variables)?;
    let sigma = get_length(sigma, "sigma", variables)?;
    let times = get_times(duration, span)?;
    let get_sample = |time: &f64| amplitude / ((time - duration / 2.0) / sigma).cosh();
    Ok(Waveform::Samples(times.iter().map(get_sample).collect()))
}

/// `gaussian_square(amplitude, duration, width, sigma)`: it rises as a Gaussian, is flat for
/// the width, and falls as it rose.
fn get_gaussian_square(
    span: Span,
    arguments: [&Expression; 4],
    variables: &Variables,
) -> Result<Waveform> {
    let [amplitude, duration, width, sigma] = arguments;
    let amplitude = get_complex(amplitude, variables)?;
    let duration = get_length(duration, "duration", variables)?;
    let flat = variables.get_duration(width)?;
    let sigma = get_length(sigma, "sigma", variables)?;
    if flat > duration {
        let message = "the flat part of a 'gaussian_square' is no longer than it";
        return Err(get_error(ErrorKind::InvalidInput, width.span, message));
    }
    let rise = (duration - flat) / 2.0;
    let get_sample = |time: &f64| {
        let from_flat = (rise - time).max(time - rise - flat).max(0.0);
        amplitude * (-0.5 * from_flat.powi(2) / sigma.powi(2)).exp()
    };
    let times = get_times(duration, span)?;
    Ok(Waveform::Samples(times.iter().map(get_sample).collect()))
}

/// The error of a call that makes no waveform: of one with another number of arguments than
/// it takes, or of a name that no waveform has.
fn get_wrong_waveform(span: Span, name: &str, given: usize) -> Error {
    let (takes, message) = match name {
        "sine" => (
            4,
            "'sine' takes an amplitude, a duration, a frequency and a phase",
        ),
        "sech" => (3, "'sech' takes an amplitude, a duration and a sigma"),
        "gaussian_square" => (
            4,
            "'gaussian_square' takes an amplitude, a duration, the duration of its flat part \
             and a sigma",
        ),
        "mix" => (2, "'mix' takes two waveforms"),
        "sum" => (2, "'sum' takes two waveforms"),
        "constant" => (2, "'constant' takes an amplitude and a duration"),
        "gaussian" => (3, "'gaussian' takes an amplitude, a duration and a sigma"),
        "drag" => (
            4,
            "'drag' takes an amplitude, a duration, a sigma and a beta",
        ),
        "scale" => (2, "'scale' takes a waveform and a factor"),
        "phase_shift" => (2, "'phase_shift' takes a waveform and an angle"),
        _ => {
            let message = format!(
                "there is no waveform named '{name}'; there are constant, gaussian, drag, \
                 sine, sech, gaussian_square, mix, sum, scale and phase_shift"
            );
            let detail = Detail::UnknownWaveform {
                name: name.to_owned(),
            };
            return get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail);
        }
    };
    let detail = get_argument_count(name, &[takes], given);
    get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
}

/// The samples of two waveforms of a length each, multiplied for `mix` and added for `sum`.
#[inline(never)]
fn combine_samples(
    span: Span,
    name: &str,
    timed_first: (f64, &[Complex64]),
    timed_second: (f64, &[Complex64]),
) -> Result<Waveform> {
    let (length, first) = timed_first;
    let (other_length, second) = timed_second;
    if first.len() != second.len() {
        let message = format!(
            "'{name}' takes two waveforms of one length: these are {} ns and {} ns",
            get_nanoseconds(length),
            get_nanoseconds(other_length)
        );
        return Err(get_error(ErrorKind::InvalidInput, span, &message));
    }
    let pairs = first.iter().zip(second);
    Ok(Waveform::Samples(match name {
        "mix" => pairs.map(|(first, second)| first * second).collect(),
        _ => pairs.map(|(first, second)| first + second).collect(),
    }))
}

/// A generator of OpenPulse, sampled at the middle of each nanosecond from its definition
/// as it is written, or none for a function that is not sampled another way than a cluster
/// samples it.
fn get_openpulse_waveform(
    span: Span,
    name: &str,
    arguments: &[Expression],
    variables: &Variables,
) -> Result<Option<Waveform>> {
    let waveform = match (name, arguments) {
        ("gaussian", [amplitude, duration, sigma]) => {
            let amplitude = get_complex(amplitude, variables)?;
            let (duration, sigma) = (
                get_sampled_length(duration, variables)?,
                get_sampled_length(sigma, variables)?,
            );
            sample_at_middles(duration, span, |time| {
                let exponent = -(time - duration / 2.0).powi(2) / (2.0 * sigma.powi(2));
                amplitude * exponent.exp()
            })?
        }
        ("drag", [amplitude, duration, sigma, beta]) => {
            let amplitude = get_complex(amplitude, variables)?;
            let (duration, sigma) = (
                get_sampled_length(duration, variables)?,
                get_sampled_length(sigma, variables)?,
            );
            let beta = get_real(beta, variables)?;
            sample_at_middles(duration, span, |time| {
                let from_middle = time - duration / 2.0;
                let exponent = -from_middle.powi(2) / (2.0 * sigma.powi(2));
                let slope = -beta * from_middle / sigma.powi(2);
                amplitude * exponent.exp() * Complex64::new(1.0, slope)
            })?
        }
        ("sech", [amplitude, duration, sigma]) => {
            let amplitude = get_complex(amplitude, variables)?;
            let (duration, sigma) = (
                get_sampled_length(duration, variables)?,
                get_sampled_length(sigma, variables)?,
            );
            sample_at_middles(duration, span, |time| {
                amplitude / ((time - duration / 2.0) / sigma).cosh()
            })?
        }
        ("gaussian_square", [amplitude, duration, width, sigma]) => {
            let amplitude = get_complex(amplitude, variables)?;
            let (duration, width) = (
                get_sampled_length(duration, variables)?,
                get_sampled_length(width, variables)?,
            );
            let sigma = get_sampled_length(sigma, variables)?;
            if width > duration {
                return Ok(None);
            }
            sample_at_middles(duration, span, |time| {
                let from_flat = ((time - duration / 2.0).abs() - width / 2.0).max(0.0);
                amplitude * (-from_flat.powi(2) / (2.0 * sigma.powi(2))).exp()
            })?
        }
        ("sine", [amplitude, duration, frequency, phase]) => {
            let amplitude = get_complex(amplitude, variables)?;
            let duration = get_sampled_length(duration, variables)?;
            let frequency = get_real(frequency, variables)?;
            let phase = variables.get_angle(phase)?;
            sample_at_middles(duration, span, |time| {
                amplitude * (TAU * frequency * time + phase).sin()
            })?
        }
        // What is not sampled here, and what is wrong with the arguments of what is.
        _ => return Ok(None),
    };
    Ok(Some(waveform))
}

/// A length of time as the number of its nanoseconds times one: what a program that computes
/// the samples itself has.
fn get_sampled_length(expression: &Expression, variables: &Variables) -> Result<f64> {
    let seconds = variables.get_duration(expression)?;
    Ok((seconds * 1e15).round() / 1e6 * 1e-9)
}

/// The waveform of the values of `sample` at the middle of each nanosecond.
fn sample_at_middles(
    duration: f64,
    span: Span,
    // `impl Fn`: compiled anew for each shape, so no sample is a call through a pointer.
    sample: impl Fn(f64) -> Complex64,
) -> Result<Waveform> {
    let count = get_sample_count(duration, span)?;
    let times = (0..count).map(|index| (index as f64 + 0.5) * 1e-9);
    Ok(Waveform::Samples(times.map(sample).collect()))
}

/// A number of seconds as nanoseconds, to the thousandth.
fn get_nanoseconds(seconds: f64) -> f64 {
    (seconds * 1e12).round() / 1e3
}

/// `name` with its last `_` as `mark`: what a port or a clock is called in qblox-scheduler.
fn replace_last_underscore(name: &str, mark: char) -> String {
    match name.rfind('_') {
        // A name that starts or ends with `_` has nothing on one side of the mark.
        Some(index) if index > 0 && index + 1 < name.len() => {
            format!("{}{mark}{}", &name[..index], &name[index + 1..])
        }
        _ => name.to_owned(),
    }
}

/// A number that is not a duration, as a real number.
pub(super) fn get_real(expression: &Expression, variables: &Variables) -> Result<f64> {
    Ok(variables.get_number(expression)?.get_real())
}

/// A number that may have an imaginary part, such as `0.5 + 0.1im`.
pub(super) fn get_complex(expression: &Expression, variables: &Variables) -> Result<Complex64> {
    if !has_imaginary_part(expression) {
        return Ok(Complex64::new(get_real(expression, variables)?, 0.0));
    }
    let span = expression.span;
    match &expression.kind {
        ExpressionKind::ImaginaryLiteral { value } => Ok(Complex64::new(0.0, *value)),
        ExpressionKind::UnaryExpression {
            op: UnaryOperator::Negate,
            expression,
        } => Ok(-get_complex(expression, variables)?),
        ExpressionKind::BinaryExpression { op, lhs, rhs } => {
            let (lhs, rhs) = (get_complex(lhs, variables)?, get_complex(rhs, variables)?);
            match op {
                BinaryOperator::Add => Ok(lhs + rhs),
                BinaryOperator::Subtract => Ok(lhs - rhs),
                BinaryOperator::Multiply => Ok(lhs * rhs),
                BinaryOperator::Divide if rhs.norm() == 0.0 => Err(get_error(
                    ErrorKind::InvalidInput,
                    span,
                    "a division by zero",
                )),
                BinaryOperator::Divide => Ok(lhs / rhs),
                _ => {
                    let message = "only +, -, * and / of complex numbers are converted";
                    Err(get_error(ErrorKind::Unsupported, span, message))
                }
            }
        }
        _ => {
            let message = "this complex number is not converted yet";
            Err(get_error(ErrorKind::Unsupported, span, message))
        }
    }
}

fn has_imaginary_part(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::ImaginaryLiteral { .. } => true,
        ExpressionKind::UnaryExpression { expression, .. } => has_imaginary_part(expression),
        ExpressionKind::BinaryExpression { lhs, rhs, .. } => {
            has_imaginary_part(lhs) || has_imaginary_part(rhs)
        }
        _ => false,
    }
}

/// What is refused of an expression that is played and is no waveform.
fn get_not_a_waveform(expression: &Expression) -> Detail {
    let (found, name) = match &expression.kind {
        ExpressionKind::Identifier { name } => ("name", Some(name.clone())),
        ExpressionKind::UnaryExpression { .. } => ("unary", None),
        ExpressionKind::BinaryExpression { .. } => ("binary", None),
        ExpressionKind::IntegerLiteral { .. } => ("integer", None),
        ExpressionKind::FloatLiteral { .. } => ("float", None),
        ExpressionKind::ImaginaryLiteral { .. } => ("imaginary", None),
        ExpressionKind::BooleanLiteral { .. } => ("boolean", None),
        ExpressionKind::BitstringLiteral { .. } => ("bitstring", None),
        ExpressionKind::DurationLiteral { .. } => ("duration", None),
        ExpressionKind::Cast { .. } => ("cast", None),
        ExpressionKind::IndexExpression { .. } => ("index", None),
        ExpressionKind::Concatenation { .. } => ("concatenation", None),
        ExpressionKind::DurationOf { .. } => ("durationof", None),
        ExpressionKind::SizeOf { .. } => ("sizeof", None),
        // An array and a call are waveforms, or are refused for what is in them.
        ExpressionKind::ArrayLiteral { .. } | ExpressionKind::FunctionCall { .. } => {
            ("other", None)
        }
    };
    Detail::NotAWaveform {
        found: found.to_owned(),
        name,
    }
}
