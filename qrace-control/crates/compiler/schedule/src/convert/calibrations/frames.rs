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

//! Frames: their declaration, what reads them, and what is played on them.

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, Expression, ExpressionKind, Operand, Span, Statement, StatementKind,
};

use super::{add_all_statements, get_argument_count, get_first_argument_name, with_frequency};
use crate::convert::pulses::{Frame, get_real};
use crate::convert::values::{FRAME_READS, Value};
use crate::convert::{Converter, get_error, tracks};
use crate::pulse::PulseOperation;
use crate::schedule::Operation;

impl Converter<'_> {
    /// `frame name = newframe(port, frequency, phase);`
    pub(super) fn add_frame(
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
}
