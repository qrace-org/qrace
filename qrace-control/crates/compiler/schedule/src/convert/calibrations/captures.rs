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

//! Captures: what a calibration acquires, and where it is kept.

use num_complex::Complex64;
use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{Expression, Identifier, Span};

use super::calls::get_builtin_counts;
use super::{SAMPLE_TIME, get_argument_count, get_positive, in_function};
use crate::convert::pulses::{Frame, Waveform, get_real};
use crate::convert::{Converter, Measured, Place, get_error, rules, tracks};
use crate::pulse::PulseOperation;

pub(super) const IQ_CAPTURE: &str = "capture_v1";
pub(super) const BIT_CAPTURE: &str = "capture_v2";
pub(super) const TRACE_CAPTURE: &str = "capture_v3";
pub(super) const OTHER_CAPTURES: &[&str] = &["capture", "capture_v0", "capture_v4"];

impl Converter<'_> {
    /// An acquisition on a frame, kept under `label`. `bit` is the bit it is assigned to
    /// where it stands, which is busy with it. An averaged one keeps the mean of the
    /// repetitions, and else each repetition.
    pub(super) fn add_capture(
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

    pub(super) fn add_any_capture(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        label: Option<&str>,
        bit: Option<&str>,
        is_averaged: bool,
    ) -> Result<()> {
        let function = name.name.as_str();
        let label = get_kept_label(span, function, label)?;
        let wrong = |message: &str| get_wrong_arguments(span, function, arguments.len(), message);
        let [frame, length, others @ ..] = arguments else {
            let message = format!("'{function}' takes a frame and a duration or a filter");
            return Err(wrong(&message));
        };
        let frame = self.get_frame(frame)?;
        let filter = self.add_filter_time(&frame, length)?;
        let target = CaptureInto {
            acq_label: self.get_capture_label(label),
            port: frame.port.clone(),
            clock: frame.clock.clone(),
            is_averaged,
        };
        let acquisition = self.get_acquisition(span, function, filter, others, target)?;
        // A capture that is a 0 or a 1 is what a cluster plays on.
        let is_played_on = matches!(acquisition, PulseOperation::ThresholdedIqIntegration { .. });
        let sender = format!("{}-{}", frame.port, frame.clock);
        self.add_acquisition(&frame, bit, acquisition);
        self.set_captured(label, &sender, is_played_on);
        Ok(())
    }

    /// The acquisition that a capture is. `others` are its arguments after the filter.
    fn get_acquisition(
        &mut self,
        span: Span,
        function: &str,
        filter: Filter,
        others: &[Expression],
        target: CaptureInto,
    ) -> Result<PulseOperation> {
        let CaptureInto {
            acq_label,
            port,
            clock,
            is_averaged,
        } = target;
        let wrong = |message: &str| {
            // The frame and the filter come before the others.
            get_wrong_arguments(span, function, others.len() + 2, message)
        };
        Ok(match (function, filter, others) {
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
                let (rotation, threshold) = self.get_discrimination(others)?;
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
                return Err(get_error(ErrorKind::Unsupported, span, &message));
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
        })
    }

    /// The filter of a capture, having noted the time it takes in the calibration.
    fn add_filter_time(&mut self, frame: &Frame, length: &Expression) -> Result<Filter> {
        match self.get_filter(length)? {
            Filter::Duration(duration) => {
                self.add_block_time(&frame.track, duration);
                Ok(Filter::Duration(self.get_capture_duration(frame, duration)))
            }
            Filter::Weights(weights) => {
                self.add_block_time(&frame.track, weights.len() as f64 * SAMPLE_TIME);
                Ok(Filter::Weights(weights))
            }
        }
    }

    /// The rotation, in degrees, and the threshold that make a 0 or a 1 of what is captured:
    /// both given, or both 0.
    fn get_discrimination(&mut self, given: &[Expression]) -> Result<(f64, f64)> {
        let rotation = match given.first() {
            // A cluster takes a rotation of 0 to 360 degrees.
            Some(rotation) => self
                .variables
                .get_angle(rotation)?
                .to_degrees()
                .rem_euclid(360.0),
            None => 0.0,
        };
        let threshold = match given.get(1) {
            Some(threshold) => get_real(threshold, &self.variables)?,
            None => 0.0,
        };
        Ok((rotation, threshold))
    }

    /// Adds an acquisition on a frame, at the time the frame's calibration gives it.
    fn add_acquisition(&mut self, frame: &Frame, bit: Option<&str>, acquisition: PulseOperation) {
        if self.get_published(frame).is_none() {
            self.add_on_frame(frame, bit, acquisition);
            return;
        }
        // It starts when the frame is free, and the frame stays free.
        let aside = rules::get_capture_track(frame);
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
    }

    /// Notes what a capture measured into: the bit of that label, if it is one, holds it,
    /// and an `if` on the bit is played on what `sender`, the port and clock of the capture,
    /// sends. The capture is what was last added to the schedule.
    pub(super) fn set_captured(&mut self, label: &str, sender: &str, is_played_on: bool) {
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
    pub(super) fn get_filter(&self, expression: &Expression) -> Result<Filter> {
        if self.pulses.is_waveform(expression) {
            return self.get_waveform_filter(expression);
        }
        let duration = self.variables.get_duration(expression)?;
        get_positive(expression.span, duration).map(Filter::Duration)
    }

    /// The filter that is written as a waveform: its weights, or its duration if it is 1 all
    /// the time.
    fn get_waveform_filter(&self, expression: &Expression) -> Result<Filter> {
        let span = expression.span;
        let weights = match self.pulses.get_waveform(expression, &self.variables)? {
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
        let real = weights.iter().map(|weight| weight.re).collect();
        Ok(Filter::Weights(real))
    }
}

/// Where what a capture acquires goes, and whether it is averaged.
struct CaptureInto {
    acq_label: String,
    port: String,
    clock: String,
    is_averaged: bool,
}

/// What a capture integrates over.
pub(super) enum Filter {
    Duration(f64),
    /// A weight for each nanosecond.
    Weights(Vec<f64>),
}

/// The label a capture is kept under. Fails for one that is kept nowhere or is not converted.
fn get_kept_label<'a>(span: Span, function: &str, label: Option<&'a str>) -> Result<&'a str> {
    let Some(label) = label else {
        let message = format!(
            "what '{function}' measures is kept nowhere: return it from a 'defcal measure' \
             or assign it to a bit"
        );
        let detail = Detail::DiscardedCapture {
            function: function.to_owned(),
        };
        return Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail));
    };
    if OTHER_CAPTURES.contains(&function) {
        let message = format!(
            "'{function}' is not converted; there are {IQ_CAPTURE}, {BIT_CAPTURE} and \
             {TRACE_CAPTURE}"
        );
        let detail = Detail::UnsupportedCapture {
            function: function.to_owned(),
        };
        return Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail));
    }
    Ok(label)
}

fn get_wrong_arguments(span: Span, function: &str, given: usize, message: &str) -> Error {
    let takes = get_builtin_counts(function);
    let detail = get_argument_count(function, takes, given);
    get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
}

/// The same error, of what a capture is assigned to.
pub(super) fn of_capture(mut error: Error) -> Error {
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
pub(super) fn get_capture_target(span: Span, name: &str, size: usize) -> Error {
    let detail = Detail::CaptureTarget {
        name: name.to_owned(),
        size: size as u64,
    };
    let message = "a capture is measured into one bit";
    get_error(ErrorKind::InvalidInput, span, message).with_detail(detail)
}

pub(super) fn is_capture(name: &str) -> bool {
    [IQ_CAPTURE, BIT_CAPTURE, TRACE_CAPTURE].contains(&name) || OTHER_CAPTURES.contains(&name)
}
