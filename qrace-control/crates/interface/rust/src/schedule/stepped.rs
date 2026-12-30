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

//! Operations of which a parameter steps from one pass of a loop to the next.

use crate::schedule::pulse::{PulseOperation, get_duration};
use crate::schedule::timed::TimedOperation;

/// Seconds two times may differ by and be the same.
const TIME_TOLERANCE: f64 = 1e-12;

/// The operation of a pass, counted from 0, of the loop it is in: a `SteppedOperation` is its
/// operation with the parameter it steps at the value of that pass, and any other is itself.
pub fn get_operation_of_pass(operation: &PulseOperation, pass: u32) -> PulseOperation {
    let PulseOperation::SteppedOperation { step, operation } = operation else {
        return operation.clone();
    };
    let added = step * f64::from(pass);
    let mut operation = (**operation).clone();
    match &mut operation {
        PulseOperation::SquarePulse { amplitude, .. } => amplitude.re += added,
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => *amplitude += added,
        PulseOperation::SetClockFrequency { frequency, .. } => {
            *frequency = frequency.map(|frequency| frequency + added);
        }
        PulseOperation::ShiftClockPhase { phase_shift, .. } => *phase_shift += added,
        PulseOperation::IdlePulse { duration } => *duration += added,
        _ => {}
    }
    operation
}

/// What is wrong with a `SteppedOperation`, as the end of a sentence that starts with what it
/// is, if anything: a step that is not a number, or an operation with no parameter that steps.
pub(crate) fn get_stepped_fault(step: f64, operation: &PulseOperation) -> Option<String> {
    if !step.is_finite() {
        return Some("has a 'step' that is not a number".to_owned());
    }
    match operation {
        PulseOperation::SquarePulse { amplitude, .. } if amplitude.im != 0.0 => Some(
            "steps the amplitude of a SquarePulse that is complex; only a real one steps"
                .to_owned(),
        ),
        PulseOperation::SetClockFrequency {
            frequency: None, ..
        } => Some("steps a SetClockFrequency that has no 'frequency' to start from".to_owned()),
        PulseOperation::SquarePulse { .. }
        | PulseOperation::DragPulse { .. }
        | PulseOperation::GaussPulse { .. }
        | PulseOperation::SoftSquarePulse { .. }
        | PulseOperation::RampPulse { .. }
        | PulseOperation::SetClockFrequency { .. }
        | PulseOperation::ShiftClockPhase { .. }
        | PulseOperation::IdlePulse { .. } => None,
        _ => Some(
            "steps an operation with no parameter that steps: the amplitude of a SquarePulse, \
             DRAGPulse, GaussPulse, SoftSquarePulse or RampPulse, the frequency of a \
             SetClockFrequency, the phase of a ShiftClockPhase or the duration of an IdlePulse do"
                .to_owned(),
        ),
    }
}

/// What is wrong with the value a `SteppedOperation` has in a pass, if anything.
pub(crate) fn get_pass_fault(operation: &PulseOperation, pass: u32) -> Option<String> {
    let at_pass = get_operation_of_pass(operation, pass);
    let amplitude = match &at_pass {
        PulseOperation::SquarePulse { amplitude, .. } => amplitude.re,
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => *amplitude,
        PulseOperation::IdlePulse { duration } if *duration < -TIME_TOLERANCE => {
            return Some(format!("lasts {duration} s in pass {pass}"));
        }
        _ => return None,
    };
    if amplitude.abs() > 1.0 + 1e-12 {
        return Some(format!(
            "has an amplitude of {amplitude} in pass {pass}; it is between -1 and 1"
        ));
    }
    None
}

/// What each pass of a loop adds to an operation that is a delay that steps; none for any
/// other operation.
pub(crate) fn get_delay_step(operation: &PulseOperation) -> Option<f64> {
    let PulseOperation::SteppedOperation { step, operation } = operation else {
        return None;
    };
    // `**` looks through the pointer to the operation that steps.
    matches!(**operation, PulseOperation::IdlePulse { .. }).then_some(*step)
}

/// How much longer each pass of a loop is than the one before it, of the delays among its
/// operations that step.
pub(crate) fn get_stretch(operations: &[TimedOperation]) -> f64 {
    operations
        .iter()
        .filter_map(|timed| get_delay_step(&timed.operation))
        .sum()
}

/// Seconds `repetitions` passes of a loop last, the first `pass_duration` and each after it
/// `stretch` longer than the one before.
pub(crate) fn get_loop_duration(pass_duration: f64, stretch: f64, repetitions: u32) -> f64 {
    let passes = f64::from(repetitions);
    pass_duration * passes + stretch * (passes * (passes - 1.0) / 2.0)
}

/// Turns the operations of the first pass of a loop into those of another: each at the value
/// it has in that pass, and later by what the delays that step before it have grown.
pub(crate) fn set_pass(operations: &mut [TimedOperation], pass: u32) {
    let delays = get_stepped_delays(operations);
    for (index, timed) in operations.iter_mut().enumerate() {
        let later: f64 = delays
            .iter()
            .filter(|delay| delay.index != index && delay.end <= timed.time + TIME_TOLERANCE)
            .map(|delay| delay.step * f64::from(pass))
            .sum();
        shift(timed, later);
        timed.operation = get_operation_of_pass(&timed.operation, pass);
    }
}

/// A delay that steps, among the operations of a loop.
struct SteppedDelay {
    index: usize,
    /// When it ends in the first pass.
    end: f64,
    step: f64,
}

/// The delays of a loop's body that are longer in each pass.
fn get_stepped_delays(operations: &[TimedOperation]) -> Vec<SteppedDelay> {
    let mut delays = Vec::new();
    for (index, timed) in operations.iter().enumerate() {
        if let Some(step) = get_delay_step(&timed.operation) {
            let end = timed.time + get_duration(&timed.operation);
            delays.push(SteppedDelay { index, end, step });
        }
    }
    delays
}

/// Moves an operation, and what it is made of, later.
fn shift(timed: &mut TimedOperation, seconds: f64) {
    if seconds == 0.0 {
        return;
    }
    timed.time += seconds;
    if let PulseOperation::LoopOperation { operations, .. }
    | PulseOperation::ConditionalOperation { operations, .. } = &mut timed.operation
    {
        for inner in operations {
            shift(inner, seconds);
        }
    }
}
