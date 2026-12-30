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

//! The built-in functions of OpenPulse that are statements: playing on a frame and changing it.

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{Expression, ExpressionKind, Identifier, Span};
use num_complex::Complex64;

use super::captures::{BIT_CAPTURE, IQ_CAPTURE, TRACE_CAPTURE, is_capture};
use super::{NEW_FRAME, get_argument_count, in_function, with_frequency};
use crate::schedule::convert::pulses::get_real;
use crate::schedule::convert::{Converter, get_error};
use crate::schedule::pulse::PulseOperation;

impl Converter<'_> {
    /// A call that is a statement: one that plays on a frame or changes it.
    pub(super) fn add_call(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        self.add_any_call(span, name, arguments)
            .map_err(|error| in_function(error, &name.name))
    }

    /// [`Converter::add_call`], with an error that does not say yet which function it is
    /// in.
    pub(super) fn add_any_call(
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
            ("play", [frame, waveform]) => self.add_play(frame, waveform),
            ("set_scale" | "shift_scale", [frame, scale]) => self.add_scale(function, frame, scale),
            ("set_scale" | "shift_scale", _) => {
                Err(wrong(&format!("'{function}' takes a frame and a number")))
            }
            ("shift_phase", [frame, angle]) => self.add_shift_phase(span, frame, angle),
            ("set_phase", [frame, angle]) => self.add_set_phase(span, frame, angle),
            ("set_frequency" | "shift_frequency", [frame, frequency]) => {
                self.add_frequency(function, frame, frequency)
            }
            ("play", _) => Err(wrong("'play' takes a frame and a waveform")),
            ("shift_phase" | "set_phase", _) => {
                Err(wrong(&format!("'{function}' takes a frame and an angle")))
            }
            ("set_frequency" | "shift_frequency", _) => Err(wrong(&format!(
                "'{function}' takes a frame and a frequency"
            ))),
            (NEW_FRAME, _) => {
                let message = "what 'newframe' makes is kept: 'frame name = newframe(...);'";
                Err(invalid(message))
            }
            _ => Err(get_unknown_function(span, function)),
        }
    }

    /// `play(frame, waveform)`
    fn add_play(&mut self, frame: &Expression, waveform: &Expression) -> Result<()> {
        let frame = self.get_frame(frame)?;
        let mut waveform = self.pulses.get_waveform(waveform, &self.variables)?;
        if let Some(scale) = self.pulses.scales.get(&frame.track) {
            waveform = waveform.get_scaled(Complex64::new(*scale, 0.0));
        }
        let waveform = self.get_frame_waveform(&frame, waveform);
        let pulse = waveform.get_pulse(&frame);
        let duration = crate::schedule::pulse::get_duration(&pulse);
        self.add_block_time(&frame.track, duration);
        self.add_on_frame(&frame, None, pulse);
        self.add_frame_padding(&frame, duration);
        Ok(())
    }

    /// `set_scale(frame, factor)` or `shift_scale(frame, more)`
    fn add_scale(&mut self, function: &str, frame: &Expression, scale: &Expression) -> Result<()> {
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
        Ok(())
    }

    /// `shift_phase(frame, angle)`
    fn add_shift_phase(
        &mut self,
        span: Span,
        frame: &Expression,
        angle: &Expression,
    ) -> Result<()> {
        let frame = self.get_frame(frame)?;
        // An angle that depends on what `get_phase` read is worked out later.
        if let Some(phase) = self.get_phase_sum(angle)? {
            self.check_phase_is_as_given(span, &frame)?;
            return self.add_phase_of_reads(angle.span, &frame, phase, false);
        }
        let degrees = self.variables.get_angle(angle)?.to_degrees();
        self.add_phase_shift(&frame, degrees * self.get_phase_sign(&frame));
        self.add_frame_update(&frame);
        Ok(())
    }

    /// `set_phase(frame, angle)`
    fn add_set_phase(&mut self, span: Span, frame: &Expression, angle: &Expression) -> Result<()> {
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
        Ok(())
    }

    /// `set_frequency(frame, hertz)` or `shift_frequency(frame, more)`
    fn add_frequency(
        &mut self,
        function: &str,
        written: &Expression,
        frequency: &Expression,
    ) -> Result<()> {
        let frame = self.get_frame(written)?;
        let mut hertz = get_real(frequency, &self.variables)?;
        if function == "shift_frequency" {
            let now = self.pulses.frequencies.get(&frame.clock).copied();
            hertz += now.unwrap_or(0.0);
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
        Ok(())
    }
}

fn get_unknown_function(span: Span, function: &str) -> Error {
    let message = format!(
        "there is no '{function}' in a calibration; there are play, shift_phase, \
         set_phase, set_frequency, shift_frequency, set_scale, shift_scale, \
         {IQ_CAPTURE}, {BIT_CAPTURE} and {TRACE_CAPTURE}"
    );
    let detail = Detail::UnknownFunction {
        name: function.to_owned(),
    };
    get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
}

/// How many arguments each function that is built in to a calibration takes, by its name.
pub(super) fn get_builtin_counts(name: &str) -> &'static [usize] {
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
