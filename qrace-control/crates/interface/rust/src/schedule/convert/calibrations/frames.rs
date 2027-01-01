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

//! Frames: their declaration, what reads them, and what is played on them.

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{self, Expression, ExpressionKind, Operand, Span, Statement, StatementKind};

use super::{add_all_statements, get_argument_count, with_frequency};
use crate::schedule::convert::pulses::{Frame, get_real};
use crate::schedule::convert::values::{FRAME_READS, Value};
use crate::schedule::convert::{Converter, get_error, tracks};
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::Operation;

impl Converter<'_> {
    /// `frame name = newframe(port, frequency, phase);`
    pub(super) fn add_frame(
        &mut self,
        span: Span,
        name: &str,
        arguments: &[Expression],
        clock: Option<&str>,
    ) -> Result<()> {
        let [port, frequency, phase] = arguments else {
            let message = "'newframe' takes a port, a frequency and a phase";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        };
        let port_of_frame = self.get_port_of_frame(port)?;
        let hertz = self.get_frame_frequency(name, frequency)?;
        let degrees = self.variables.get_angle(phase)?.to_degrees();
        let frame = self.pulses.add_frame(name, &port_of_frame, clock);
        self.check_clock_frequency(span, name, &frame.clock, hertz)?;
        let is_shared = self.check_clock_phase(span, name, &frame.clock, degrees)?;
        // A clock that another frame made has its frequency and the phase it has by now.
        if is_shared {
            self.start_with_gate(&frame);
            return Ok(());
        }
        self.schedule.clocks.insert(frame.clock.clone(), hertz);
        self.pulses.frequencies.insert(frame.clock.clone(), hertz);
        self.pulses.phases.insert(frame.clock.clone(), degrees);
        self.start_with_gate(&frame);
        self.add_phase_shift(&frame, degrees);
        Ok(())
    }

    /// The port that the first argument of `newframe` names.
    fn get_port_of_frame(&self, port: &Expression) -> Result<String> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, port.span, message);
        let ExpressionKind::Identifier { name } = &port.kind else {
            return Err(invalid("expected the name of a port"));
        };
        let Some(found) = self.pulses.get_port(name) else {
            let message = format!("'{name}' is not a port; one is declared 'port {name};'");
            return Err(invalid(&message));
        };
        Ok(found.clone())
    }

    /// The frequency that `newframe` gives a frame, in hertz.
    fn get_frame_frequency(&self, name: &str, frequency: &Expression) -> Result<f64> {
        let hertz = get_real(frequency, &self.variables)?;
        if !hertz.is_finite() || hertz < 0.0 {
            let message = "the frequency of a frame is 0 Hz or more";
            let error = get_error(ErrorKind::InvalidInput, frequency.span, message);
            return Err(with_frequency(error, name.to_owned(), hertz));
        }
        Ok(hertz)
    }

    /// Refuses a frame on a clock that another frame made with another frequency.
    fn check_clock_frequency(&self, span: Span, name: &str, clock: &str, hertz: f64) -> Result<()> {
        if let Some(&other) = self.schedule.clocks.get(clock)
            && other != hertz
        {
            let message = format!(
                "the frame '{name}' is on the clock '{clock}', which another frame made with \
                 {other} Hz"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        Ok(())
    }

    /// Says whether another frame made the clock of a frame, and refuses one that made it
    /// with another phase.
    fn check_clock_phase(&self, span: Span, name: &str, clock: &str, degrees: f64) -> Result<bool> {
        let Some(&other) = self.pulses.phases.get(clock) else {
            return Ok(false);
        };
        if other != degrees {
            let message = format!(
                "the frame '{name}' is on the clock '{clock}', which another frame made with a \
                 phase of {other} degrees"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        Ok(true)
    }

    /// Makes a frame of the body of a `defcal` start with the gate, not with the schedule.
    fn start_with_gate(&mut self, frame: &Frame) {
        if let Some(start) = &self.pulses.start {
            self.tracks.start_with(&frame.track, start);
        }
    }

    /// What a frame is at, if `name` is a function that reads it; none if it is another
    /// function or no calibration is being converted.
    pub(crate) fn get_frame_read(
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
    pub(super) fn check_phase_is_as_given(&self, span: Span, frame: &Frame) -> Result<()> {
        if self.get_phase_sign(frame) == 1.0 {
            return Ok(());
        }
        let message = "a phase that is read is not used on a frame whose phase the device \
                       negates";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    /// Shifts the phase of the clock of a frame.
    pub(super) fn add_phase_shift(&mut self, frame: &Frame, degrees: f64) {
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

    pub(super) fn get_frame(&self, expression: &Expression) -> Result<Frame> {
        let ExpressionKind::Identifier { name } = &expression.kind else {
            let message = "expected the name of a frame";
            return Err(get_error(ErrorKind::InvalidInput, expression.span, message));
        };
        let Some(frame) = self.pulses.get_frame(name) else {
            let message = format!(
                "'{name}' is not a frame; one is made with 'frame {name} = newframe(port, \
                 frequency, phase);'"
            );
            return Err(get_unknown_frame(name, expression.span, &message));
        };
        Ok(frame.clone())
    }

    /// Adds an operation that keeps a frame busy, and a bit with it if one is given.
    pub(crate) fn add_on_frame(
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

    /// The frames that every calibration sees and this body names, as what is busy;
    /// without `with_barriers`, not those that it only names in a `barrier`.
    pub(super) fn get_frames_on(&self, body: &[Statement], with_barriers: bool) -> Vec<String> {
        let names = get_named_in(body, with_barriers);
        let frames = names.iter().filter_map(|name| self.pulses.get_frame(name));
        frames.map(|frame| frame.track.clone()).collect()
    }
}

/// The names that the statements of a body have where a frame may be.
fn get_named_in(body: &[Statement], with_barriers: bool) -> Vec<&str> {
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
    names
}

/// The error for a name that no frame has.
pub(super) fn get_unknown_frame(name: &str, span: Span, message: &str) -> Error {
    let detail = Detail::UnknownFrame {
        name: name.to_owned(),
    };
    get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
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
