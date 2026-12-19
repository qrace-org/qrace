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

//! What a calibration declares: ports, frames, waveforms and the `defcal`s of a program.
//!
//! A frame is a port and a clock, as qblox-scheduler has them. A name of a program has no `:`
//! or `.` in it, so the last `_` of a port's name stands for the `:` of the port, and the last
//! `_` of a frame's name for the `.` of its clock: the frame `q0_01` on the port `q0_mw` is the
//! clock `q0.01` on the port `q0:mw`. An annotation before the declaration names the port or
//! the clock outright, which is also how two frames are on one port and clock.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    BinaryOperator, Expression, ExpressionKind, Span, Statement, UnaryOperator,
};

use super::get_error;
use super::values::{Constants, Value};
use crate::pulse::{Interpolation, PulseOperation};

/// How many samples of a waveform that is written as a list there are in a second.
const SAMPLES_PER_SECOND: f64 = 1e9;
/// What the standard waveform functions of OpenPulse are that are not converted yet.
const OTHER_WAVEFORMS: &[&str] = &["sech", "gaussian_square", "sine", "mix", "sum"];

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
            Self::Samples(samples) => {
                // A numerical pulse is a line through its points: one more point, with the
                // last value again, keeps the last sample for its whole nanosecond.
                let mut points = samples.clone();
                points.extend(samples.last().copied());
                // Divided, not multiplied by 1e-9: 3 ns is then the number written 3e-9.
                let times = (0..points.len()).map(|index| index as f64 / SAMPLES_PER_SECOND);
                PulseOperation::NumericalPulse {
                    samples: points,
                    t_samples: times.collect(),
                    port,
                    clock,
                    amplitude: Complex64::new(1.0, 0.0),
                    interpolation: Interpolation::Linear,
                    phase: 0.0,
                }
            }
        }
    }

    fn get_scaled(self, factor: Complex64) -> Self {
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
    pub(super) body: Vec<Statement>,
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
        let mut named_qubits = 0;
        for (target, qubit) in self.qubits.iter().zip(qubits) {
            match target {
                Target::Qubit(named) if named == qubit => named_qubits += 1,
                Target::Qubit(_) => return None,
                Target::Any(_) => {}
            }
        }
        let mut named_values = 0;
        for (argument, angle) in self.arguments.iter().zip(angles) {
            match argument {
                Argument::Value(value) if is_same_angle(*value, *angle) => named_values += 1,
                Argument::Value(_) => return None,
                Argument::Name(_) => {}
            }
        }
        Some((named_qubits, named_values))
    }
}

fn is_same_angle(lhs: f64, rhs: f64) -> bool {
    (lhs - rhs).abs() <= 1e-9 * lhs.abs().max(rhs.abs()).max(1.0)
}

#[derive(Debug, Default)]
struct Scope {
    ports: BTreeMap<String, String>,
    frames: BTreeMap<String, Frame>,
    waveforms: BTreeMap<String, Waveform>,
}

/// What the calibrations of a program have declared so far.
#[derive(Debug)]
pub(super) struct Pulses {
    /// What every calibration sees, then what the body of the `defcal` in use declared.
    scopes: Vec<Scope>,
    pub(super) calibrations: Vec<Calibration>,
    /// The frequency each clock has now, in hertz.
    pub(super) frequencies: BTreeMap<String, f64>,
    /// For each clock, in degrees: the phase its frame was made with, and what the program
    /// has shifted it by since the schedule started.
    pub(super) phases: BTreeMap<String, (f64, f64)>,
    /// The qubit each name of the `defcal` in use stands for.
    pub(super) qubits: BTreeMap<String, String>,
    /// The frames the calibration in hand has put an operation on.
    pub(super) used: Vec<String>,
    /// The first qubit of the `defcal` in use: a frame its body makes starts when it does.
    pub(super) start: Option<String>,
    /// Whether the body of the `defcal` in use has returned a capture.
    pub(super) is_returned: bool,
}

impl Default for Pulses {
    fn default() -> Self {
        Self {
            scopes: vec![Scope::default()],
            calibrations: Vec::new(),
            frequencies: BTreeMap::new(),
            phases: BTreeMap::new(),
            qubits: BTreeMap::new(),
            used: Vec::new(),
            start: None,
            is_returned: false,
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

    pub(super) fn has_calibration(&self, name: &str) -> bool {
        self.calibrations
            .iter()
            .any(|calibration| calibration.name == name)
    }

    /// The `defcal` for a gate on these qubits with these angles: the one that names most of
    /// the qubits, then most of the angles, then the last one written.
    pub(super) fn find_calibration(
        &self,
        name: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Option<usize> {
        let found = self
            .calibrations
            .iter()
            .enumerate()
            .filter_map(|(index, calibration)| {
                let closeness = calibration.get_closeness(name, angles, qubits)?;
                Some((closeness, index))
            });
        found.max().map(|(_, index)| index)
    }

    /// Adds a port of this name, which is `port` in qblox-scheduler if that is given.
    pub(super) fn add_port(&mut self, name: &str, port: Option<&str>) {
        let port = port.map_or_else(|| replace_last_underscore(name, ':'), str::to_owned);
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
        let frame = Frame {
            track: format!("frame {name}"),
            port: port.to_owned(),
            clock: clock.map_or_else(|| replace_last_underscore(name, '.'), str::to_owned),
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
        constants: &Constants,
    ) -> Result<Waveform> {
        let span = expression.span;
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .get_stored_waveform(name)
                .cloned()
                .ok_or_else(|| invalid(&format!("'{name}' is not a waveform"))),
            ExpressionKind::ArrayLiteral { values } => {
                if values.is_empty() {
                    return Err(invalid("a waveform has at least one sample"));
                }
                let samples = values.iter().map(|value| get_complex(value, constants));
                Ok(Waveform::Samples(samples.collect::<Result<_>>()?))
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                self.get_waveform_of_call(span, &name.name, arguments, constants)
            }
            _ => Err(invalid(
                "expected a waveform: a name of one, a list of samples, or a call such as \
                 gaussian(0.5, 20ns, 5ns)",
            )),
        }
    }

    fn get_waveform_of_call(
        &self,
        span: Span,
        name: &str,
        arguments: &[Expression],
        constants: &Constants,
    ) -> Result<Waveform> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let get_length = |expression: &Expression, what: &str| -> Result<f64> {
            let length = constants.get_duration(expression)?;
            if length <= 0.0 {
                let message = format!("the {what} of a waveform is above 0");
                return Err(get_error(
                    ErrorKind::InvalidInput,
                    expression.span,
                    &message,
                ));
            }
            Ok(length)
        };
        match (name, arguments) {
            ("constant", [amplitude, duration]) => Ok(Waveform::Constant {
                amplitude: get_complex(amplitude, constants)?,
                duration: get_length(duration, "duration")?,
            }),
            ("gaussian", [amplitude, duration, sigma]) => Ok(Waveform::Gaussian {
                amplitude: get_complex(amplitude, constants)?,
                duration: get_length(duration, "duration")?,
                sigma: get_length(sigma, "sigma")?,
            }),
            ("drag", [amplitude, duration, sigma, beta]) => Ok(Waveform::Drag {
                amplitude: get_complex(amplitude, constants)?,
                duration: get_length(duration, "duration")?,
                sigma: get_length(sigma, "sigma")?,
                beta: get_real(beta, constants)?,
            }),
            ("scale", [waveform, factor]) => {
                let waveform = self.get_waveform(waveform, constants)?;
                Ok(waveform.get_scaled(get_complex(factor, constants)?))
            }
            ("phase_shift", [waveform, angle]) => {
                let waveform = self.get_waveform(waveform, constants)?;
                let angle = constants.get_angle(angle)?;
                Ok(waveform.get_scaled(Complex64::from_polar(1.0, angle)))
            }
            ("constant", _) => Err(invalid("'constant' takes an amplitude and a duration")),
            ("gaussian", _) => Err(invalid(
                "'gaussian' takes an amplitude, a duration and a sigma",
            )),
            ("drag", _) => Err(invalid(
                "'drag' takes an amplitude, a duration, a sigma and a beta",
            )),
            ("scale", _) => Err(invalid("'scale' takes a waveform and a factor")),
            ("phase_shift", _) => Err(invalid("'phase_shift' takes a waveform and an angle")),
            _ if OTHER_WAVEFORMS.contains(&name) => {
                let message = format!("the waveform '{name}' is not converted yet");
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
            _ => Err(invalid(&format!(
                "there is no waveform named '{name}'; there are constant, gaussian, drag, scale \
                 and phase_shift"
            ))),
        }
    }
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
pub(super) fn get_real(expression: &Expression, constants: &Constants) -> Result<f64> {
    match constants.get_number(expression)? {
        Value::Integer(value) => Ok(value as f64),
        Value::Float(value) | Value::Duration(value) => Ok(value),
    }
}

/// A number that may have an imaginary part, such as `0.5 + 0.1im`.
pub(super) fn get_complex(expression: &Expression, constants: &Constants) -> Result<Complex64> {
    if !has_imaginary_part(expression) {
        return Ok(Complex64::new(get_real(expression, constants)?, 0.0));
    }
    let span = expression.span;
    match &expression.kind {
        ExpressionKind::ImaginaryLiteral { value } => Ok(Complex64::new(0.0, *value)),
        ExpressionKind::UnaryExpression {
            op: UnaryOperator::Negate,
            expression,
        } => Ok(-get_complex(expression, constants)?),
        ExpressionKind::BinaryExpression { op, lhs, rhs } => {
            let (lhs, rhs) = (get_complex(lhs, constants)?, get_complex(rhs, constants)?);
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
