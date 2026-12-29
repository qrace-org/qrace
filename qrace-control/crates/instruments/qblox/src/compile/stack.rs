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

//! Pulses that overlap on one port and clock, added to one another.
//!
//! A sequencer plays one waveform at a time. As qblox-scheduler does, the time the pulses of a
//! port and clock take is cut where one of them starts or ends, and each piece is one pulse:
//! the sum of what plays in it.

use std::collections::BTreeSet;

use qrace_control_error::{Error, Result};
use qrace_control_schedule::{Complex64, Interpolation, PulseOperation, TimedOperation};

use super::waveforms::{SAMPLING_RATE, Shape, get_samples};

const NANOSECOND: f64 = 1e-9;

/// A pulse of a schedule, on the port and clock that is stacked.
pub(crate) struct SourcePulse {
    /// Its position in the schedule, and what an error calls it.
    pub(crate) index: usize,
    pub(crate) name: String,
    /// Nanoseconds from the start of the schedule.
    pub(crate) start: i64,
    pub(crate) duration: i64,
    pub(crate) duration_seconds: f64,
    pub(crate) shape: Shape,
    /// Degrees the clock is shifted by while it plays.
    pub(crate) phase: f64,
}

/// One piece of the time that pulses take, as the one pulse that plays in it.
pub(crate) struct StackedPulse {
    /// The first position in the schedule among the pulses it is made of.
    pub(crate) index: usize,
    pub(crate) timed: TimedOperation,
    /// Whether it is samples that were added up, and not a square pulse.
    pub(crate) is_numerical: bool,
}

/// The pulses of a port and clock as pulses that do not overlap; none if none of them do,
/// and they are played as they are.
///
/// When any two overlap, every pulse of the port and clock is cut up, also one that is alone,
/// as qblox-scheduler does. A piece in which every pulse is square is a square pulse of their
/// amplitudes added up; any other is their samples added up.
pub(crate) fn stack_pulses(
    pulses: &[SourcePulse],
    port: &str,
    clock: &str,
) -> Result<Option<Vec<StackedPulse>>> {
    let intervals = get_intervals(pulses);
    if intervals.iter().all(|(_, _, active)| active.len() < 2) {
        return Ok(None);
    }
    let samples = get_shaped_samples(pulses)?;
    let mut stacked = Vec::with_capacity(intervals.len());
    for (start, end, active) in intervals {
        let index = active
            .iter()
            .map(|position| pulses[*position].index)
            .min()
            .unwrap_or_default();
        let (operation, is_numerical) = match get_squares(pulses, &active) {
            Some(squares) => {
                let square = get_square_operation(&squares, end - start, port, clock);
                (square, false)
            }
            None => {
                let sum = add_samples(pulses, &samples, &active, start, end);
                (get_numerical_operation(sum, port, clock), true)
            }
        };
        let time = start as f64 * NANOSECOND;
        stacked.push(StackedPulse {
            index,
            timed: TimedOperation { time, operation },
            is_numerical,
        });
    }
    Ok(Some(stacked))
}

/// The samples of each pulse that is not square; none for a square one.
fn get_shaped_samples(pulses: &[SourcePulse]) -> Result<Vec<Option<Vec<Complex64>>>> {
    let mut samples = Vec::with_capacity(pulses.len());
    for pulse in pulses {
        let is_square = matches!(pulse.shape, Shape::Square { .. });
        samples.push(if is_square {
            None
        } else {
            Some(get_turned_samples(pulse)?)
        });
    }
    Ok(samples)
}

/// The amplitude and the phase of each pulse at the positions `active`, if all are square.
fn get_squares(pulses: &[SourcePulse], active: &BTreeSet<usize>) -> Option<Vec<(Complex64, f64)>> {
    let mut squares = Vec::with_capacity(active.len());
    for position in active {
        let Shape::Square { amplitude } = pulses[*position].shape else {
            return None;
        };
        squares.push((amplitude, pulses[*position].phase));
    }
    Some(squares)
}

/// Square pulses that play for the same `duration` nanoseconds, as one.
fn get_square_operation(
    squares: &[(Complex64, f64)],
    duration: i64,
    port: &str,
    clock: &str,
) -> PulseOperation {
    let (amplitude, phase) = add_squares(squares);
    PulseOperation::SquarePulse {
        amplitude,
        duration: duration as f64 / SAMPLING_RATE,
        port: port.to_owned(),
        clock: clock.to_owned(),
        phase,
    }
}

/// The samples of what plays from `start` to `end`, the pulses at the positions `active`,
/// added up. `samples` are those of the pulses that are not square.
fn add_samples(
    pulses: &[SourcePulse],
    samples: &[Option<Vec<Complex64>>],
    active: &BTreeSet<usize>,
    start: i64,
    end: i64,
) -> Vec<Complex64> {
    let count = usize::try_from(end - start).unwrap_or_default();
    let mut sum = vec![Complex64::new(0.0, 0.0); count];
    for position in active {
        let pulse = &pulses[*position];
        let offset = usize::try_from(start - pulse.start).unwrap_or_default();
        for (step, total) in sum.iter_mut().enumerate() {
            *total += match (&samples[*position], &pulse.shape) {
                (Some(samples), _) => samples.get(offset + step).copied().unwrap_or_default(),
                (None, Shape::Square { amplitude }) => turn(*amplitude, pulse.phase),
                (None, _) => Complex64::new(0.0, 0.0),
            };
        }
    }
    sum
}

/// Samples, one each nanosecond, as the pulse that plays them.
fn get_numerical_operation(mut samples: Vec<Complex64>, port: &str, clock: &str) -> PulseOperation {
    // One sample more, which is not played: the pulse lasts to the time of its last sample.
    samples.push(Complex64::new(0.0, 0.0));
    let t_samples = (0..samples.len())
        .map(|step| step as f64 / SAMPLING_RATE)
        .collect();
    PulseOperation::NumericalPulse {
        samples,
        t_samples,
        port: port.to_owned(),
        clock: clock.to_owned(),
        amplitude: Complex64::new(1.0, 0.0),
        interpolation: Interpolation::Linear,
        phase: 0.0,
    }
}

/// The pieces the time of the pulses is cut into where one starts or ends: the start and the
/// end of each, in nanoseconds, and the positions in `pulses` of those that play in it.
fn get_intervals(pulses: &[SourcePulse]) -> Vec<(i64, i64, BTreeSet<usize>)> {
    // At one time, the pulses that start come before those that end, so that two that touch
    // are never both in a piece without length.
    // A time, whether a pulse ends rather than starts at it, and the pulse's position.
    let mut events: Vec<(i64, bool, usize)> = Vec::new();
    for (position, pulse) in pulses.iter().enumerate() {
        if pulse.duration > 0 {
            events.push((pulse.start, false, position));
            events.push((pulse.start + pulse.duration, true, position));
        }
    }
    events.sort_unstable();
    let mut intervals = Vec::new();
    let mut active = BTreeSet::new();
    let mut last = None;
    for (time, is_end, position) in events {
        if let Some(last_time) = last
            && time > last_time
            && !active.is_empty()
        {
            intervals.push((last_time, time, active.clone()));
        }
        last = Some(time);
        if is_end {
            active.remove(&position);
        } else {
            active.insert(position);
        }
    }
    intervals
}

/// The samples of a pulse, turned by the phase its clock is shifted by while it plays: added
/// to others, it has no clock of its own to shift.
fn get_turned_samples(pulse: &SourcePulse) -> Result<Vec<Complex64>> {
    let count = usize::try_from(pulse.duration).unwrap_or_default();
    let samples = get_samples(&pulse.shape, pulse.duration_seconds, count)
        .map_err(|error| Error::new(error.kind, format!("{}: {}", pulse.name, error.message)))?;
    Ok(samples
        .into_iter()
        .map(|sample| turn(sample, pulse.phase))
        .collect())
}

fn turn(sample: Complex64, degrees: f64) -> Complex64 {
    if degrees == 0.0 {
        return sample;
    }
    sample * Complex64::from_polar(1.0, degrees.to_radians())
}

/// The amplitude and the phase of square pulses added up. Pulses with one phase keep it;
/// others are turned by theirs first.
fn add_squares(squares: &[(Complex64, f64)]) -> (Complex64, f64) {
    let phase = squares.first().map_or(0.0, |(_, phase)| *phase);
    if squares.iter().all(|(_, other)| *other == phase) {
        return (squares.iter().map(|(amplitude, _)| amplitude).sum(), phase);
    }
    let amplitude = squares
        .iter()
        .map(|(amplitude, phase)| turn(*amplitude, *phase))
        .sum();
    (amplitude, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_pulse(index: usize, start: i64, duration: i64, shape: Shape, phase: f64) -> SourcePulse {
        SourcePulse {
            index,
            name: format!("operation {index}"),
            start,
            duration,
            duration_seconds: duration as f64 * NANOSECOND,
            shape,
            phase,
        }
    }

    fn get_square(index: usize, start: i64, duration: i64, amplitude: f64) -> SourcePulse {
        let shape = Shape::Square {
            amplitude: Complex64::new(amplitude, 0.0),
        };
        get_pulse(index, start, duration, shape, 0.0)
    }

    /// When each stacked pulse starts and how long it lasts, in nanoseconds, with its
    /// amplitude if it is square or its samples if it is not.
    #[allow(clippy::type_complexity)]
    fn summarize(stacked: &[StackedPulse]) -> Vec<(i64, i64, Option<Complex64>, Vec<Complex64>)> {
        let to_nanoseconds = |seconds: f64| (seconds / NANOSECOND).round() as i64;
        let get = |pulse: &StackedPulse| match &pulse.timed.operation {
            PulseOperation::SquarePulse {
                amplitude,
                duration,
                ..
            } => (
                to_nanoseconds(pulse.timed.time),
                to_nanoseconds(*duration),
                Some(*amplitude),
                Vec::new(),
            ),
            PulseOperation::NumericalPulse { samples, .. } => (
                to_nanoseconds(pulse.timed.time),
                samples.len() as i64 - 1,
                None,
                samples.clone(),
            ),
            other => panic!("{other:?}"),
        };
        stacked.iter().map(get).collect()
    }

    #[test]
    fn pulses_that_only_touch_are_left_as_they_are() {
        let pulses = [get_square(0, 0, 20, 0.5), get_square(1, 20, 20, 0.25)];

        assert!(stack_pulses(&pulses, "q0:mw", "q0.01").unwrap().is_none());
        assert!(stack_pulses(&[], "q0:mw", "q0.01").unwrap().is_none());
    }

    #[test]
    fn square_pulses_that_overlap_are_square_pulses_of_their_amplitudes_added_up() {
        let pulses = [
            get_square(0, 0, 40, 0.5),
            get_square(1, 20, 40, 0.25),
            get_square(2, 100, 8, 0.1),
        ];

        let stacked = stack_pulses(&pulses, "q0:mw", "q0.01").unwrap().unwrap();

        let amplitude = |value: f64| Some(Complex64::new(value, 0.0));
        assert_eq!(
            summarize(&stacked),
            [
                (0, 20, amplitude(0.5), vec![]),
                (20, 20, amplitude(0.75), vec![]),
                (40, 20, amplitude(0.25), vec![]),
                // One that is alone is cut out too.
                (100, 8, amplitude(0.1), vec![]),
            ]
        );
        let indexes: Vec<usize> = stacked.iter().map(|pulse| pulse.index).collect();
        assert_eq!(indexes, [0, 0, 1, 2]);
        assert!(stacked.iter().all(|pulse| !pulse.is_numerical));
    }

    #[test]
    fn a_pulse_with_a_shape_is_added_sample_by_sample() {
        let ramp = get_pulse(0, 0, 8, Shape::Ramp { amplitude: 0.8 }, 0.0);
        let pulses = [ramp, get_square(1, 4, 8, 0.25)];

        let stacked = stack_pulses(&pulses, "q0:mw", "q0.01").unwrap().unwrap();

        let summary = summarize(&stacked);
        let real = |samples: &[Complex64]| -> Vec<f64> {
            samples
                .iter()
                .map(|sample| (sample.re * 1e9).round() / 1e9)
                .collect()
        };
        assert_eq!((summary[0].0, summary[0].1), (0, 4));
        assert_eq!(real(&summary[0].3), [0.0, 0.1, 0.2, 0.3, 0.0]);
        assert_eq!((summary[1].0, summary[1].1), (4, 4));
        assert_eq!(real(&summary[1].3), [0.65, 0.75, 0.85, 0.95, 0.0]);
        // What is left of the square pulse is square.
        assert_eq!(
            (summary[2].0, summary[2].1, summary[2].2),
            (8, 4, Some(Complex64::new(0.25, 0.0)))
        );
        assert!(stacked[0].is_numerical && stacked[1].is_numerical && !stacked[2].is_numerical);
    }

    #[test]
    fn a_phase_turns_what_is_added() {
        let quarter = |index: usize, start: i64, phase: f64| {
            let shape = Shape::Square {
                amplitude: Complex64::new(0.5, 0.0),
            };
            get_pulse(index, start, 8, shape, phase)
        };
        let same = [quarter(0, 0, 90.0), quarter(1, 4, 90.0)];
        let other = [quarter(0, 0, 0.0), quarter(1, 4, 90.0)];

        let same = stack_pulses(&same, "q0:mw", "q0.01").unwrap().unwrap();
        let other = stack_pulses(&other, "q0:mw", "q0.01").unwrap().unwrap();

        // Pulses with one phase keep it, and the clock is shifted as for one pulse.
        let PulseOperation::SquarePulse {
            amplitude, phase, ..
        } = &same[1].timed.operation
        else {
            panic!();
        };
        assert_eq!((*amplitude, *phase), (Complex64::new(1.0, 0.0), 90.0));
        let PulseOperation::SquarePulse {
            amplitude, phase, ..
        } = &other[1].timed.operation
        else {
            panic!();
        };
        assert!(
            (amplitude - Complex64::new(0.5, 0.5)).norm() < 1e-12,
            "{amplitude}"
        );
        assert_eq!(*phase, 0.0);
    }
}
