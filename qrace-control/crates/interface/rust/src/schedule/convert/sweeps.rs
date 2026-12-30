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

//! A `for` over a range that the instrument can run as a loop: its passes were written out one
//! after the other, are alike but for parameters that grow by as much from each to the next,
//! and are replaced by a loop that steps them.
//!
//! What is compared is what the passes came to, so whatever the body works its values out
//! with, a loop is made only where it plays what was written out.

use std::ops::Range;

use super::Converter;
use crate::schedule::gate::GateOperation;
use crate::schedule::pulse::{PulseOperation, get_duration};
use crate::schedule::untimed::{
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
        self.replace_with_loop(start, body, repetitions);
        self.mark_measured_in_loop(start);
    }

    /// Where the passes start in the schedule and the body of the loop they are, if they are
    /// one.
    fn get_body(&self, passes: &[Range<usize>]) -> Option<(usize, Vec<Operation>)> {
        if passes.len() < 2 {
            return None;
        }
        let start = passes.first()?.start;
        let end = passes.last()?.end;
        if !self.is_chain(start, end) {
            return None;
        }
        let operations = &self.schedule.operations;
        let template = passes.iter().max_by_key(|pass| pass.len())?.clone();
        let values = get_pass_values(operations, passes, &template)?;
        let (body, is_swept) = get_stepped_body(operations, template, &values)?;
        // What is set as a pass ends would have nothing to make it take effect.
        let has_effect = is_swept && body.last().is_some_and(takes_time);
        has_effect.then_some((start, body))
    }

    /// Whether each operation from `start` to `end` is done as the one before it ends, so that
    /// none of a pass is done during the one before it, and is one that a loop can have.
    fn is_chain(&self, start: usize, end: usize) -> bool {
        for index in start..end {
            if !is_loopable(&self.schedule.operations[index].operation) {
                return false;
            }
            if index != start && !self.follows_previous(index) {
                return false;
            }
        }
        true
    }

    /// Whether the operation at `index` starts as the one before it ends.
    fn follows_previous(&self, index: usize) -> bool {
        let operations = &self.schedule.operations;
        let schedulable = &operations[index];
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
    }

    /// Puts a loop of `body` where the passes were, from `start` on.
    fn replace_with_loop(&mut self, start: usize, body: Vec<Operation>, repetitions: u32) {
        let mut inner = Schedule::new("", 1);
        inner.operations = body.into_iter().map(Schedulable::new).collect();
        let operation =
            LoopOperation::new(inner, repetitions).with_strategy(LoopStrategy::Realtime);
        // The loop is timed as the first operation of the first pass was.
        let mut schedulable = self.schedule.operations[start].clone();
        schedulable.label = None;
        schedulable.operation = operation.into();
        self.schedule.operations.truncate(start);
        self.schedule.operations.push(schedulable);
        self.tracks.join_from(start);
    }

    /// Notes that the measurements from `start` on are made in a loop.
    fn mark_measured_in_loop(&mut self, start: usize) {
        for measured in self.measured.values_mut() {
            if let Some(place) = &mut measured.place
                && place.schedule_id == self.schedule_id
                && place.position >= start
            {
                place.schedule_id = LOOPED;
            }
        }
    }
}

/// Whether a loop can have an operation.
fn is_loopable(operation: &Operation) -> bool {
    match operation {
        Operation::Gate(_) => true,
        Operation::Pulse(pulse) => !matches!(pulse, PulseOperation::SetClockPhase { .. }),
        Operation::Schedule(_)
        | Operation::Loop(_)
        | Operation::Conditional(_)
        | Operation::Deferred(_) => false,
    }
}

/// The value of the parameter of each operation in each pass, by the position it has in
/// `template`, the longest pass. None if a pass is not the template with other values.
fn get_pass_values(
    operations: &[Schedulable],
    passes: &[Range<usize>],
    template: &Range<usize>,
) -> Option<Vec<Vec<Option<f64>>>> {
    let mut values = vec![Vec::with_capacity(passes.len()); template.len()];
    for pass in passes {
        let mut next = pass.start;
        for (position, index) in template.clone().enumerate() {
            let (parameter, form) = split_parameter(&operations[index].operation);
            // The next operation of the pass, if it is the one the template has here.
            let mut matched = None;
            if next < pass.end {
                let (other_parameter, other_form) = split_parameter(&operations[next].operation);
                if other_form == form {
                    matched = Some(other_parameter);
                }
            }
            let value = match (matched, parameter) {
                (Some(found), _) => {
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
    Some(values)
}

/// The body of the loop, each operation of the template stepping as its values do, with
/// whether any of them steps. None if the values of one are not a step apart.
fn get_stepped_body(
    operations: &[Schedulable],
    template: Range<usize>,
    values: &[Vec<Option<f64>>],
) -> Option<(Vec<Operation>, bool)> {
    let mut body = Vec::with_capacity(template.len());
    let mut is_swept = false;
    for (position, index) in template.enumerate() {
        let operation = &operations[index].operation;
        let (parameter, _) = split_parameter(operation);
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
    Some((body, is_swept))
}

/// The parameter of an operation that can step, with its value, and the operation with that
/// value set to nothing: what passes have the same.
fn split_parameter(operation: &Operation) -> (Option<(Parameter, f64)>, Operation) {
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
    let mut size = 0.0_f64;
    for value in values {
        size = size.max(value.abs());
    }
    let tolerance = match parameter {
        // Seconds: far less than a nanosecond.
        Parameter::Delay => 1e-12,
        _ => ROUNDING * size.max(1.0),
    };
    let step = match parameter {
        Parameter::Phase => wrap_turns(parameter, *values.get(1)? - first),
        _ => (last - first) / steps,
    };
    let is_linear = values.iter().enumerate().all(|(pass, value)| {
        wrap_turns(parameter, value - first - step * pass as f64).abs() <= tolerance
    });
    if !is_linear {
        return None;
    }
    let is_one_value = values
        .iter()
        .all(|value| wrap_turns(parameter, value - first).abs() <= tolerance);
    if is_one_value {
        return Some(0.0);
    }
    get_instrument_step(parameter, step, values, size)
}

/// A difference of two values of a parameter: a phase is the same a whole turn further.
fn wrap_turns(parameter: Parameter, difference: f64) -> f64 {
    match parameter {
        Parameter::Phase => difference - 360.0 * (difference / 360.0).round(),
        _ => difference,
    }
}

/// The step as an instrument makes it, if it can step these values; `size` is the largest of
/// their magnitudes.
fn get_instrument_step(parameter: Parameter, step: f64, values: &[f64], size: f64) -> Option<f64> {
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
