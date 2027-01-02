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

//! Each timed operation as what a sequencer does: pulses, long pulses played in parts, and
//! acquisitions.

use crate::error::{Error, ErrorKind, Result};
use crate::schedule::{
    BASEBAND_CLOCK, Complex64, PulseOperation, TimeSource, TimedOperation, get_clock, get_duration,
    get_port,
};

use super::super::instructions::{AcquisitionProtocol, CountThreshold};
use super::super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::super::stack::{SourcePulse, StackedPulse, stack_pulses};
use super::super::time::to_grid_time;
use super::super::waveforms::{Shape, get_samples};
use super::{Acquisition, Operation, OperationKind, Pulse, SCHEDULE_START, Timing, UNIT_FACTOR};

/// A square pulse this long, in nanoseconds, or longer is played as an offset.
pub(super) const PULSE_STITCHING_DURATION: i64 = 100;

/// A ramp longer than this, in nanoseconds, is played in parts this long.
pub(super) const RAMP_STITCHING_DURATION: i64 = 2000;

/// What an amplitude of 1 is in a register.
pub(super) const REGISTER_AMPLITUDE: f64 = 2_147_483_648.0;

/// The samples a pulse plays, one each nanosecond, as fractions of full scale; none for an
/// operation that is not a pulse. They are before the phase of its clock, and before what the
/// hardware configuration corrects.
pub fn get_pulse_samples(operation: &PulseOperation) -> Result<Option<Vec<Complex64>>> {
    let (Some(port), Some(clock)) = (get_port(operation), get_clock(operation)) else {
        return Ok(None);
    };
    let Some((name, shape, _)) = get_pulse_shape(operation, port, clock)? else {
        return Ok(None);
    };
    let duration = get_duration(operation);
    let sample_count = to_grid_time(duration, &format!("the duration of a {name}"))?;
    let sample_count = usize::try_from(sample_count).unwrap_or_default();
    get_samples(&shape, duration, sample_count).map(Some)
}

/// What a pulse of the port and clock is called, its shape, and the degrees the clock is
/// shifted by while it plays; none for what is not a pulse of theirs.
pub(super) fn get_pulse_shape(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
) -> Result<Option<(&'static str, Shape, f64)>> {
    let is_here = |operation_port: &str, operation_clock: &str| {
        operation_port == port && operation_clock == clock
    };
    let pulse = match operation {
        PulseOperation::SquarePulse {
            amplitude,
            port,
            clock,
            phase,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Square {
                amplitude: *amplitude,
            };
            ("SquarePulse", shape, *phase)
        }
        PulseOperation::DragPulse {
            amplitude,
            beta,
            sigma,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Drag {
                amplitude: *amplitude,
                beta: *beta,
                sigma: *sigma,
                phase: *phase,
            };
            // The phase turns the waveform, not the clock.
            ("DRAGPulse", shape, 0.0)
        }
        PulseOperation::GaussPulse {
            amplitude,
            sigma,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Drag {
                amplitude: *amplitude,
                beta: 0.0,
                sigma: *sigma,
                phase: *phase,
            };
            ("GaussPulse", shape, 0.0)
        }
        PulseOperation::RampPulse {
            amplitude,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Ramp {
                amplitude: *amplitude,
            };
            ("RampPulse", shape, *phase)
        }
        PulseOperation::SoftSquarePulse {
            amplitude,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::SoftSquare {
                amplitude: *amplitude,
            };
            ("SoftSquarePulse", shape, *phase)
        }
        PulseOperation::NumericalPulse {
            samples,
            t_samples,
            amplitude,
            interpolation,
            phase,
            port,
            clock,
        } if is_here(port, clock) => {
            let shape = Shape::Numerical {
                samples: samples.clone(),
                t_samples: t_samples.clone(),
                amplitude: *amplitude,
                interpolation: *interpolation,
            };
            ("NumericalPulse", shape, *phase)
        }
        _ => return Ok(None),
    };
    Ok(Some(pulse))
}

/// The pulses of the port and clock among operations, each with its position in the schedule
/// and what an error calls it, added to one another where they overlap: when each stacked
/// pulse starts and ends, the position of the first it is made of, and the operations of the
/// sequencer it is. None if no two overlap.
#[allow(clippy::type_complexity)]
pub(super) fn get_stacked_pulses(
    timed_operations: &[(usize, String, &TimedOperation, Complex64)],
    port: &str,
    clock: &str,
) -> Result<Option<Vec<(i64, i64, usize, Vec<Operation>)>>> {
    let pulses = get_source_pulses(timed_operations, port, clock)?;
    let Some(stacked) = stack_pulses(&pulses, port, clock)? else {
        return Ok(None);
    };
    let mut converted_pulses = Vec::with_capacity(stacked.len());
    for pulse in stacked {
        let (start, duration, converted) = convert_stacked(&pulse, port, clock)?;
        converted_pulses.push((start, start + duration, pulse.index, converted));
    }
    Ok(Some(converted_pulses))
}

/// The pulses of the port and clock among operations, as what can be added to one another.
fn get_source_pulses(
    timed_operations: &[(usize, String, &TimedOperation, Complex64)],
    port: &str,
    clock: &str,
) -> Result<Vec<SourcePulse>> {
    let mut pulses = Vec::new();
    for (index, name, timed, factor) in timed_operations {
        let shape = get_pulse_shape(&timed.operation, port, clock)
            .map_err(|error| Error::new(error.kind, format!("{name}: {}", error.message)))?;
        let Some((_, shape, phase)) = shape else {
            continue;
        };
        let duration_seconds = get_duration(&timed.operation);
        pulses.push(SourcePulse {
            index: *index,
            name: name.clone(),
            start: to_grid_time(timed.time, &format!("the time of {name}"))?,
            duration: to_grid_time(duration_seconds, &format!("the duration of {name}"))?,
            duration_seconds,
            shape: shape.scaled_by(*factor),
            phase,
        });
    }
    Ok(pulses)
}

/// A stacked pulse as the sequencer's operations, with when it starts and how long it lasts.
fn convert_stacked(
    pulse: &StackedPulse,
    port: &str,
    clock: &str,
) -> Result<(i64, i64, Vec<Operation>)> {
    let name = format!(
        "what plays on port '{port}' and clock '{clock}' from {} ns on, of pulses that overlap",
        (pulse.timed.time * 1e9).round()
    );
    let (start, duration, mut converted) =
        convert_timed(&pulse.timed, &name, port, clock, UNIT_FACTOR)?;
    if pulse.is_numerical {
        for operation in &mut converted {
            if let OperationKind::Pulse(played) = &mut operation.kind {
                played.name = "SimpleNumericalPulse";
            }
        }
    }
    Ok((start, duration, converted))
}

/// One operation of the schedule as the sequencer's, with when it starts and how long it
/// lasts, in nanoseconds.
pub(super) fn convert_timed(
    timed: &TimedOperation,
    name: &str,
    port: &str,
    clock: &str,
    factor: Complex64,
) -> Result<(i64, i64, Vec<Operation>)> {
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let duration_seconds = get_duration(&timed.operation);
    let duration = to_grid_time(duration_seconds, &format!("the duration of {name}"))?;
    let converted = convert(
        &timed.operation,
        port,
        clock,
        start,
        duration,
        duration_seconds,
        factor,
    )
    .map_err(|error| Error::new(error.kind, format!("{name}: {}", error.message)))?;
    Ok((start, duration, converted))
}

/// One operation of the schedule as the sequencer's operations, none if it is another's.
fn convert(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
    start: i64,
    duration: i64,
    duration_seconds: f64,
    factor: Complex64,
) -> Result<Vec<Operation>> {
    // What plays a waveform is a pulse, or several for a long one.
    if let Some((name, shape, phase)) = get_pulse_shape(operation, port, clock)? {
        let shape = shape.scaled_by(factor);
        return convert_pulse(name, shape, phase, start, duration, duration_seconds);
    }
    let acquisition = get_acquisition(operation, port, clock, duration, duration_seconds)?;
    if let Some(acquisition) = acquisition {
        let kind = OperationKind::Acquisition(acquisition);
        return Ok(vec![Operation { time: start, kind }]);
    }
    convert_control(operation, port, clock, start, duration)
}

/// The acquisition of the sequencer that an operation of the schedule is, if it is one.
fn get_acquisition(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
    duration: i64,
    duration_seconds: f64,
) -> Result<Option<Acquisition>> {
    let is_here = |operation_port: &str, operation_clock: &str| {
        operation_port == port && operation_clock == clock
    };
    // An acquisition that nothing is set about but how long it lasts.
    let plain = |label: &str, protocol: AcquisitionProtocol| Acquisition {
        label: label.to_owned(),
        protocol,
        duration,
        duration_seconds,
        weights: None,
        rotation: 0.0,
        threshold: 0.0,
        is_appended: false,
        is_distribution: false,
        count_threshold: None,
        timing: Timing::default(),
    };
    // `..plain(..)` takes every field not named from a plain acquisition.
    let acquisition = match operation {
        PulseOperation::IqIntegration {
            port,
            clock,
            acq_label,
            weights_a,
            weights_b,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => {
            let weights = get_weights(weights_a, weights_b)?;
            let protocol = if weights.is_some() {
                AcquisitionProtocol::NumericalSeparatedWeightedIntegration
            } else {
                AcquisitionProtocol::SsbIntegrationComplex
            };
            Acquisition {
                weights,
                is_appended: !average_segment_repetitions,
                ..plain(acq_label, protocol)
            }
        }
        PulseOperation::ThresholdedIqIntegration {
            port,
            clock,
            acq_label,
            acq_rotation,
            acq_threshold,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => Acquisition {
            rotation: *acq_rotation,
            threshold: *acq_threshold,
            is_appended: !average_segment_repetitions,
            ..plain(acq_label, AcquisitionProtocol::ThresholdedIqIntegration)
        },
        PulseOperation::Trace {
            port,
            clock,
            acq_label,
            ..
        } if is_here(port, clock) => plain(acq_label, AcquisitionProtocol::Trace),
        PulseOperation::TriggerCount {
            port,
            clock,
            acq_label,
            average_segment_repetitions,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => Acquisition {
            is_appended: !average_segment_repetitions,
            timing: get_count_timing(*fine_start_delay, *fine_end_delay),
            ..plain(acq_label, AcquisitionProtocol::TriggerCount)
        },
        PulseOperation::TriggerCountDistribution {
            port,
            clock,
            acq_label,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => Acquisition {
            is_distribution: true,
            timing: get_count_timing(*fine_start_delay, *fine_end_delay),
            ..plain(acq_label, AcquisitionProtocol::TriggerCount)
        },
        PulseOperation::ThresholdedTriggerCount {
            port,
            clock,
            acq_label,
            threshold,
            feedback_trigger_condition,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => Acquisition {
            is_appended: !average_segment_repetitions,
            count_threshold: Some(CountThreshold {
                threshold: *threshold,
                condition: *feedback_trigger_condition,
            }),
            ..plain(acq_label, AcquisitionProtocol::ThresholdedTriggerCount)
        },
        PulseOperation::Timetag {
            port,
            clock,
            acq_label,
            average_segment_repetitions,
            time_source,
            time_ref,
            time_ref_port,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => Acquisition {
            is_appended: !average_segment_repetitions,
            timing: Timing {
                fine_start_delay: *fine_start_delay,
                fine_end_delay: *fine_end_delay,
                time_source: Some(*time_source),
                time_ref: Some(*time_ref),
                time_ref_port: time_ref_port.clone(),
            },
            ..plain(acq_label, AcquisitionProtocol::Timetag)
        },
        PulseOperation::TimetagTrace {
            port,
            clock,
            acq_label,
            time_ref,
            time_ref_port,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => Acquisition {
            is_appended: true,
            // Every trigger of the window is recorded, from the first on.
            timing: Timing {
                fine_start_delay: *fine_start_delay,
                fine_end_delay: *fine_end_delay,
                time_source: Some(TimeSource::First),
                time_ref: Some(*time_ref),
                time_ref_port: time_ref_port.clone(),
            },
            ..plain(acq_label, AcquisitionProtocol::TimetagTrace)
        },
        _ => return Ok(None),
    };
    Ok(Some(acquisition))
}

/// The timing of a count of triggers, of which only the edges of its window are finer.
fn get_count_timing(fine_start_delay: f64, fine_end_delay: f64) -> Timing {
    Timing {
        fine_start_delay,
        fine_end_delay,
        ..Timing::default()
    }
}

/// What an operation that neither plays nor acquires is, none if it is another's.
fn convert_control(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
    start: i64,
    duration: i64,
) -> Result<Vec<Operation>> {
    let at_start = |kind: OperationKind| vec![Operation { time: start, kind }];
    let is_here = |operation_port: &str, operation_clock: &str| {
        operation_port == port && operation_clock == clock
    };
    let operations = match operation {
        PulseOperation::IdlePulse { .. } if clock == BASEBAND_CLOCK => {
            at_start(OperationKind::Idle)
        }
        PulseOperation::VoltageOffset {
            offset_path_i,
            offset_path_q,
            port,
            clock,
        } if is_here(port, clock) => at_start(OperationKind::Offset {
            path_i: *offset_path_i,
            path_q: *offset_path_q,
        }),
        PulseOperation::ShiftClockPhase {
            phase_shift,
            clock: shifted,
        } if shifted == clock => at_start(OperationKind::ShiftPhase {
            degrees: *phase_shift,
        }),
        PulseOperation::ResetClockPhase { clock: reset } if reset == clock => {
            at_start(OperationKind::ResetPhase)
        }
        PulseOperation::SetClockFrequency {
            clock: set,
            frequency,
        } if set == clock => at_start(OperationKind::SetFrequency {
            frequency: *frequency,
        }),
        PulseOperation::MarkerPulse {
            port,
            clock,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            get_marker_pulse(start, duration, *fine_start_delay, *fine_end_delay)?
        }
        PulseOperation::Timestamp { port, clock } if is_here(port, clock) => {
            at_start(OperationKind::Timestamp)
        }
        _ => Vec::new(),
    };
    Ok(operations)
}

/// A pulse as the sequencer's operations: one, or for a long square or ramp several, as a
/// sequencer stores only so many samples.
fn convert_pulse(
    name: &'static str,
    shape: Shape,
    phase: f64,
    start: i64,
    duration: i64,
    duration_seconds: f64,
) -> Result<Vec<Operation>> {
    match shape {
        Shape::Square { amplitude } if duration >= PULSE_STITCHING_DURATION => {
            Ok(get_long_square_pulse(amplitude, phase, start, duration))
        }
        Shape::Ramp { amplitude } if duration > RAMP_STITCHING_DURATION => {
            check_last_part(duration)?;
            Ok(get_long_ramp_pulse(amplitude, phase, start, duration))
        }
        shape => {
            let pulse = OperationKind::Pulse(Pulse {
                name,
                duration,
                duration_seconds,
                shape,
                phase,
                step: None,
            });
            Ok(vec![Operation {
                time: start,
                kind: pulse,
            }])
        }
    }
}

/// What is left of a long ramp after the last whole part is a pulse of its own, which is
/// long enough to be played.
fn check_last_part(duration: i64) -> Result<()> {
    let rest = duration % RAMP_STITCHING_DURATION;
    if !(1..MIN_TIME_BETWEEN_OPERATIONS).contains(&rest) {
        return Ok(());
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!(
            "a ramp of {duration} ns is played in parts of {RAMP_STITCHING_DURATION} ns, and \
             {rest} ns would be left for its last part; a part lasts \
             {MIN_TIME_BETWEEN_OPERATIONS} ns or more. Make the ramp {rest} ns shorter, or \
             {} ns longer",
            MIN_TIME_BETWEEN_OPERATIONS - rest
        ),
    ))
}

/// The weights of the two paths of a weighted integration; none if it has none.
fn get_weights(
    weights_a: &Option<Vec<f64>>,
    weights_b: &Option<Vec<f64>>,
) -> Result<Option<(Vec<f64>, Vec<f64>)>> {
    match (weights_a, weights_b) {
        (Some(weights_a), Some(weights_b)) => Ok(Some((weights_a.clone(), weights_b.clone()))),
        (None, None) => Ok(None),
        _ => Err(Error::new(
            ErrorKind::InvalidInput,
            "an IQIntegration with weights for one path only; give both or neither".to_owned(),
        )),
    }
}

/// The markers switched on, and off again when the pulse ends.
fn get_marker_pulse(
    start: i64,
    duration: i64,
    fine_start_delay: f64,
    fine_end_delay: f64,
) -> Result<Vec<Operation>> {
    if duration < MIN_TIME_BETWEEN_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a MarkerPulse lasts {duration} ns; it lasts {MIN_TIME_BETWEEN_OPERATIONS} ns \
                 or longer"
            ),
        ));
    }
    let on = OperationKind::Markers {
        is_on: true,
        fine_delay: fine_start_delay,
    };
    let off = OperationKind::Markers {
        is_on: false,
        fine_delay: fine_end_delay,
    };
    Ok(vec![
        Operation {
            time: start,
            kind: on,
        },
        Operation {
            time: start + duration,
            kind: off,
        },
    ])
}

/// A long square pulse as an offset that is held, and a pulse over its last 4 ns.
fn get_long_square_pulse(
    amplitude: Complex64,
    phase: f64,
    start: i64,
    duration: i64,
) -> Vec<Operation> {
    let at = |time: i64, kind: OperationKind| Operation { time, kind };
    let tail_start = start + duration - MIN_TIME_BETWEEN_OPERATIONS;
    let mut operations = Vec::new();
    if phase != 0.0 {
        operations.push(at(start, OperationKind::ShiftPhase { degrees: phase }));
    }
    operations.push(at(
        start,
        OperationKind::Offset {
            path_i: amplitude.re,
            path_q: amplitude.im,
        },
    ));
    operations.push(at(
        tail_start,
        OperationKind::Offset {
            path_i: 0.0,
            path_q: 0.0,
        },
    ));
    operations.push(at(
        tail_start,
        OperationKind::Pulse(Pulse {
            name: "SquarePulse",
            duration: MIN_TIME_BETWEEN_OPERATIONS,
            duration_seconds: MIN_TIME_BETWEEN_OPERATIONS as f64 * 1e-9,
            shape: Shape::Square { amplitude },
            phase: 0.0,
            step: None,
        }),
    ));
    if phase != 0.0 {
        operations.push(at(
            start + duration,
            OperationKind::ShiftPhase { degrees: -phase },
        ));
    }
    operations
}

/// A long ramp as ramps of [`RAMP_STITCHING_DURATION`], each from nothing, on an offset that
/// a register steps up from one to the next, and a last ramp of what is left.
fn get_long_ramp_pulse(amplitude: f64, phase: f64, start: i64, duration: i64) -> Vec<Operation> {
    let at = |time: i64, kind: OperationKind| Operation { time, kind };
    let get_ramp = |duration: i64, amplitude: f64| {
        OperationKind::Pulse(Pulse {
            name: "RampPulse",
            duration,
            duration_seconds: duration as f64 * 1e-9,
            shape: Shape::Ramp { amplitude },
            phase: 0.0,
            step: None,
        })
    };
    let whole_parts = (duration - 1) / RAMP_STITCHING_DURATION;
    let rest = duration - whole_parts * RAMP_STITCHING_DURATION;
    let part_amplitude = RAMP_STITCHING_DURATION as f64 / duration as f64 * amplitude;
    let rest_amplitude = rest as f64 / duration as f64 * amplitude;
    let rest_start = start + whole_parts * RAMP_STITCHING_DURATION;
    let part_end = start + RAMP_STITCHING_DURATION;
    // A variable is named by when the ramp that has it starts.
    let variable = start;

    let mut operations = Vec::new();
    if phase != 0.0 {
        operations.push(at(start, OperationKind::ShiftPhase { degrees: phase }));
    }
    operations.extend([
        at(start, OperationKind::Assign { variable, value: 0 }),
        at(
            start,
            OperationKind::RepeatBegin {
                repetitions: u32::try_from(whole_parts).unwrap_or(u32::MAX),
                is_swept: true,
                steps: Vec::new(),
            },
        ),
        at(start, OperationKind::VariableOffset { variable }),
        at(start, get_ramp(RAMP_STITCHING_DURATION, part_amplitude)),
        at(part_end, OperationKind::ClearOffset),
        at(
            part_end,
            OperationKind::AddToVariable {
                variable,
                amount: get_register_amplitude(part_amplitude),
            },
        ),
        at(part_end, OperationKind::RepeatEnd),
        at(rest_start, OperationKind::VariableOffset { variable }),
        at(rest_start, get_ramp(rest, rest_amplitude)),
        at(
            start + duration,
            OperationKind::Offset {
                path_i: 0.0,
                path_q: 0.0,
            },
        ),
    ]);
    if phase != 0.0 {
        operations.push(at(
            start + duration,
            OperationKind::ShiftPhase { degrees: -phase },
        ));
    }
    operations
}

/// An amplitude as a register holds it: 32 bits, of which an offset takes the upper 16.
pub(super) fn get_register_amplitude(amplitude: f64) -> u32 {
    let value = (amplitude * REGISTER_AMPLITUDE)
        .round_ties_even()
        .clamp(-REGISTER_AMPLITUDE, REGISTER_AMPLITUDE - 1.0);
    // A negative value wraps around, as the register does.
    (value as i64).rem_euclid(1_i64 << 32) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_register_holds_an_amplitude_in_32_bits() {
        assert_eq!(get_register_amplitude(0.0), 0);
        assert_eq!(get_register_amplitude(0.2), 429_496_730);
        assert_eq!(get_register_amplitude(1.0), 2_147_483_647);
        assert_eq!(get_register_amplitude(-1.0), 2_147_483_648);
        assert_eq!(get_register_amplitude(-0.2), 3_865_470_566);
    }
}
