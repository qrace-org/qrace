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

//! A `for` over a range that the instrument can run as a loop: its passes were written out one
//! after the other, are alike but for parameters that grow by as much from each to the next,
//! and are replaced by a loop that steps them.
//!
//! What is compared is what the passes came to, so whatever the body works its values out
//! with, a loop is made only where it plays what was written out.

use std::ops::Range;

use super::Converter;
use crate::gate::GateOperation;
use crate::pulse::{PulseOperation, get_duration};
use crate::schedule::{
    LoopOperation, LoopStrategy, Operation, ReferencePoint, Schedulable, Schedule,
};

/// The most passes of a loop that steps an amplitude or a phase.
const MAX_STEPPED_PASSES: usize = 1 << 16;
/// The shortest a delay that steps is in any pass, in seconds.
const MIN_STEPPED_DELAY: f64 = 8e-9;
/// What two values may differ by from rounding, of their size.
const ROUNDING: f64 = 1e-9;

/// The schedule of the measurements that were made in a loop: none has this number, so that
/// an `if` on one is noticed.
pub(super) const LOOPED: u64 = u64::MAX;

/// The parameter of an operation that can step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parameter {
    Amplitude,
    Frequency,
    Phase,
    Delay,
}

impl Converter<'_> {
    /// Replaces the operations of the passes of a loop, each in its range of the schedule's,
    /// by a loop that the instrument runs, if they can be.
    pub(super) fn make_loop(&mut self, passes: &[Range<usize>]) {
        let Some((start, body)) = self.get_body(passes) else {
            return;
        };
        let Ok(repetitions) = u32::try_from(passes.len()) else {
            return;
        };
        let mut inner = Schedule::new("", 1);
        inner.operations = body.into_iter().map(Schedulable::new).collect();
        let operation =
            LoopOperation::new(inner, repetitions).with_strategy(LoopStrategy::Realtime);
        let first = &self.schedule.operations[start];
        let mut schedulable = first.clone();
        schedulable.label = None;
        schedulable.operation = operation.into();
        self.schedule.operations.truncate(start);
        self.schedule.operations.push(schedulable);
        self.tracks.join_from(start);
        for measured in self.measured.values_mut() {
            if let Some(place) = &mut measured.place
                && place.schedule_id == self.schedule_id
                && place.position >= start
            {
                place.schedule_id = LOOPED;
            }
        }
    }

    /// Where the passes start in the schedule and the body of the loop they are, if they are
    /// one.
    fn get_body(&self, passes: &[Range<usize>]) -> Option<(usize, Vec<Operation>)> {
        let count = passes.len();
        if count < 2 {
            return None;
        }
        let start = passes.first()?.start;
        let end = passes.last()?.end;
        if !self.is_chain(start, end) {
            return None;
        }
        let operations = &self.schedule.operations;
        let template = passes.iter().max_by_key(|pass| pass.len())?.clone();
        // Each pass as the values of its parameters, at the positions of the longest.
        let mut values = vec![Vec::with_capacity(count); template.len()];
        for pass in passes {
            let mut next = pass.start;
            for (position, index) in template.clone().enumerate() {
                let (parameter, form) = split(&operations[index].operation);
                let found = (next < pass.end)
                    .then(|| split(&operations[next].operation))
                    .filter(|(_, other)| *other == form);
                let value = match (found, parameter) {
                    (Some((found, _)), _) => {
                        next += 1;
                        found.map(|(_, value)| value)
                    }
                    // A shift of nothing is left out as a program is converted.
                    (None, Some((Parameter::Phase, _))) => Some(0.0),
                    (None, _) => return None,
                };
                values[position].push(value);
            }
            if next != pass.end {
                return None;
            }
        }
        let mut body = Vec::with_capacity(template.len());
        let mut is_swept = false;
        for (position, index) in template.clone().enumerate() {
            let operation = &operations[index].operation;
            let (parameter, _) = split(operation);
            let Some((parameter, _)) = parameter else {
                body.push(operation.clone());
                continue;
            };
            let values: Vec<f64> = values[position].iter().copied().collect::<Option<_>>()?;
            let step = get_step(parameter, &values)?;
            let Operation::Pulse(pulse) = operation else {
                return None;
            };
            let first = with_value(pulse, *values.first()?);
            if step == 0.0 {
                body.push(first.into());
            } else {
                is_swept = true;
                let stepped = PulseOperation::SteppedOperation {
                    step,
                    operation: Box::new(first),
                };
                body.push(stepped.into());
            }
        }
        // What is set as a pass ends would have nothing to make it take effect.
        (is_swept && body.last().is_some_and(takes_time)).then_some((start, body))
    }

    /// Whether each operation from `start` to `end` is done as the one before it ends, so that
    /// none of a pass is done during the one before it, and is one that a loop can have.
    fn is_chain(&self, start: usize, end: usize) -> bool {
        let operations = &self.schedule.operations;
        (start..end).all(|index| {
            let schedulable = &operations[index];
            let is_known = match &schedulable.operation {
                Operation::Gate(_) => true,
                Operation::Pulse(pulse) => !matches!(pulse, PulseOperation::SetClockPhase { .. }),
                Operation::Schedule(_)
                | Operation::Loop(_)
                | Operation::Conditional(_)
                | Operation::Deferred(_) => false,
            };
            if !is_known {
                return false;
            }
            if index == start {
                return true;
            }
            let previous = operations[index - 1].label.as_ref();
            self.tracks.get_before(index) == [index - 1]
                && schedulable.rel_time == 0.0
                && schedulable.timing_constraints.is_empty()
                && schedulable
                    .ref_pt
                    .is_none_or(|point| point == ReferencePoint::End)
                && schedulable
                    .ref_pt_new
                    .is_none_or(|point| point == ReferencePoint::Start)
                && schedulable
                    .ref_op
                    .as_ref()
                    .is_none_or(|label| Some(label) == previous)
        })
    }
}

/// The parameter of an operation that can step, with its value, and the operation with that
/// value set to nothing: what passes have the same.
fn split(operation: &Operation) -> (Option<(Parameter, f64)>, Operation) {
    let Operation::Pulse(pulse) = operation else {
        return (None, operation.clone());
    };
    let parameter = match pulse {
        PulseOperation::SquarePulse { amplitude, .. } if amplitude.im == 0.0 => {
            (Parameter::Amplitude, amplitude.re)
        }
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => (Parameter::Amplitude, *amplitude),
        PulseOperation::SetClockFrequency {
            frequency: Some(frequency),
            ..
        } => (Parameter::Frequency, *frequency),
        PulseOperation::ShiftClockPhase { phase_shift, .. } => (Parameter::Phase, *phase_shift),
        PulseOperation::IdlePulse { duration } => (Parameter::Delay, *duration),
        _ => return (None, operation.clone()),
    };
    (Some(parameter), Operation::Pulse(with_value(pulse, 0.0)))
}

/// The operation with its parameter that can step set to `value`.
fn with_value(pulse: &PulseOperation, value: f64) -> PulseOperation {
    let mut pulse = pulse.clone();
    match &mut pulse {
        PulseOperation::SquarePulse { amplitude, .. } => amplitude.re = value,
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => *amplitude = value,
        PulseOperation::SetClockFrequency { frequency, .. } => *frequency = Some(value),
        PulseOperation::ShiftClockPhase { phase_shift, .. } => *phase_shift = value,
        PulseOperation::IdlePulse { duration } => *duration = value,
        _ => {}
    }
    pulse
}

/// What the values of a parameter grow by from each pass to the next, if it is as much each
/// time and an instrument can step it. 0 if they are all one value.
fn get_step(parameter: Parameter, values: &[f64]) -> Option<f64> {
    let (first, last) = (*values.first()?, *values.last()?);
    let steps = (values.len() - 1) as f64;
    let size = values
        .iter()
        .fold(0.0_f64, |size, value| size.max(value.abs()));
    let tolerance = match parameter {
        // Seconds: far less than a nanosecond.
        Parameter::Delay => 1e-12,
        _ => ROUNDING * size.max(1.0),
    };
    // A phase is the same a whole turn further.
    let wrap = |degrees: f64| match parameter {
        Parameter::Phase => degrees - 360.0 * (degrees / 360.0).round(),
        _ => degrees,
    };
    let step = match parameter {
        Parameter::Phase => wrap(*values.get(1)? - first),
        _ => (last - first) / steps,
    };
    let is_linear = values
        .iter()
        .enumerate()
        .all(|(pass, value)| wrap(value - first - step * pass as f64).abs() <= tolerance);
    if !is_linear {
        return None;
    }
    if values
        .iter()
        .all(|value| wrap(value - first).abs() <= tolerance)
    {
        return Some(0.0);
    }
    let is_few = values.len() <= MAX_STEPPED_PASSES;
    match parameter {
        Parameter::Amplitude => (is_few && size <= 1.0).then_some(step),
        Parameter::Phase => is_few.then_some(step),
        // A frequency is set in quarters of a hertz.
        Parameter::Frequency => {
            let quarters = step * 4.0;
            ((quarters - quarters.round()).abs() <= 1e-6).then(|| quarters.round() / 4.0)
        }
        Parameter::Delay => {
            let nanoseconds = step * 1e9;
            let is_long = values
                .iter()
                .all(|value| *value >= MIN_STEPPED_DELAY - 1e-12);
            let is_whole = (nanoseconds - nanoseconds.round()).abs() <= 1e-3;
            (is_long && is_whole).then(|| nanoseconds.round() / 1e9)
        }
    }
}

/// Whether an operation lasts some time once it is compiled for a device, so that what was
/// set before it has taken effect.
fn takes_time(operation: &Operation) -> bool {
    match operation {
        Operation::Gate(gate) => matches!(
            gate,
            GateOperation::X(_)
                | GateOperation::Y(_)
                | GateOperation::X90(_)
                | GateOperation::Y90(_)
                | GateOperation::Rxy { .. }
                | GateOperation::Measure { .. }
                | GateOperation::Reset(_)
        ),
        Operation::Pulse(PulseOperation::SteppedOperation { operation, .. }) => {
            get_duration(operation) > 0.0
        }
        Operation::Pulse(pulse) => get_duration(pulse) > 0.0,
        Operation::Schedule(_)
        | Operation::Loop(_)
        | Operation::Conditional(_)
        | Operation::Deferred(_) => false,
    }
}
