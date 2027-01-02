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

//! Checking one compiled program against the limits, before it is turned into instructions.

use std::collections::{BTreeMap, BTreeSet};

use qrace_control::qblox::get_pulse_samples;
use qrace_control::schedule::{
    PulseOperation, TimedOperation, TimedSchedule, get_clock, get_duration, get_operation_of_pass,
    get_port, is_acquisition,
};

use crate::Error;
use crate::limits::Limits;

use super::{Usage, check_at_most, check_energies, check_repetitions, get_limit_of};

/// How long a sample lasts, in seconds.
const SAMPLE_DURATION: f64 = 1e-9;
/// Seconds two times may differ by and be the same.
const TIME_TOLERANCE: f64 = 1e-12;

/// What a repetition of a program plays, gathered operation by operation.
// `'a`: it borrows the limits and the schedule rather than copying them.
struct Shot<'a> {
    limits: &'a Limits,
    /// The frequency that each clock starts at.
    clocks: &'a BTreeMap<String, f64>,
    /// The clocks set to a frequency by now.
    set_clocks: BTreeSet<String>,
    /// The lowest and the highest frequency of each clock.
    frequencies: BTreeMap<String, [f64; 2]>,
    /// Each port with a clock that plays or captures on it.
    frames: BTreeSet<(String, String)>,
    energies: BTreeMap<String, f64>,
}

/// That a program is within the limits of one program. Gives what all its repetitions come to; one lasts
/// `shot_duration` seconds.
pub(in crate::session) fn check_program(
    limits: &Limits,
    timed: &TimedSchedule,
    shot_duration: f64,
) -> Result<Usage, Error> {
    check_repetitions(limits, timed.repetitions)?;
    check_at_most(
        "max_pulse_duration",
        limits.max_pulse_duration,
        shot_duration,
        "s",
        "the duration of a repetition",
    )?;
    check_no_overlap(&timed.operations)?;

    let mut shot = Shot {
        limits,
        clocks: &timed.clocks,
        set_clocks: BTreeSet::new(),
        frequencies: BTreeMap::new(),
        frames: BTreeSet::new(),
        energies: BTreeMap::new(),
    };
    shot.add_all(&timed.operations, 1.0, 1)?;
    shot.check_frequencies()?;
    check_energies(
        &shot.energies,
        &limits.max_energy_per_shot,
        "max_energy_per_shot",
    )?;

    let repetitions = f64::from(timed.repetitions);
    let mut energies = shot.energies;
    for energy in energies.values_mut() {
        *energy *= repetitions;
    }
    Ok(Usage {
        energies,
        duration: shot_duration * repetitions,
    })
}

impl Shot<'_> {
    /// Adds the operations of a loop's body, which has `passes` passes each of `times` times it runs.
    fn add_all(
        &mut self,
        operations: &[TimedOperation],
        times: f64,
        passes: u32,
    ) -> Result<(), Error> {
        let all_times = times * f64::from(passes);
        for timed in sort_by_time(operations) {
            match &timed.operation {
                PulseOperation::LoopOperation {
                    repetitions,
                    operations,
                    ..
                } => self.add_all(operations, all_times, *repetitions)?,
                PulseOperation::ConditionalOperation { operations, .. } => {
                    // It may not run: what it sets may not be set after it, and what it plays counts as played.
                    let set_clocks = self.set_clocks.clone();
                    self.add_all(operations, all_times, 1)?;
                    self.set_clocks = set_clocks;
                }
                PulseOperation::SteppedOperation { .. } => {
                    for pass in 0..passes {
                        self.add(&get_operation_of_pass(&timed.operation, pass), times)?;
                    }
                }
                operation => self.add(operation, all_times)?,
            }
        }
        Ok(())
    }

    /// Adds an operation that is not made of others, which runs `times` times.
    fn add(&mut self, operation: &PulseOperation, times: f64) -> Result<(), Error> {
        if let PulseOperation::SetClockFrequency { clock, frequency } = operation {
            self.add_frequency(clock, frequency.unwrap_or(self.get_first_frequency(clock)));
            self.set_clocks.insert(clock.clone());
            return Ok(());
        }
        let (Some(port), Some(clock)) = (get_port(operation), get_clock(operation)) else {
            return Ok(());
        };
        self.add_frame(port, clock);
        if is_acquisition(operation) {
            return check_at_most(
                "max_capture_duration",
                self.limits.max_capture_duration,
                get_duration(operation),
                "s",
                &format!("the duration of a capture on {port}"),
            );
        }
        let energy = self.check_pulse(operation, port)?;
        *self.energies.entry(port.to_string()).or_default() += energy * times;
        Ok(())
    }

    /// That a pulse on `port` is no longer and no larger than the limits allow. Gives its energy.
    fn check_pulse(&self, operation: &PulseOperation, port: &str) -> Result<f64, Error> {
        check_at_most(
            "max_samples_per_waveform",
            self.limits.max_samples_per_waveform as f64,
            (get_duration(operation) / SAMPLE_DURATION).round(),
            "",
            &format!("the samples of a pulse on {port}"),
        )?;
        let max_amplitude = get_limit_of(&self.limits.max_amplitude, "max_amplitude", port)?;
        let Some(samples) = get_pulse_samples(operation)? else {
            return Err(Error::invalid_input(format!(
                "the program uses {port} for what is neither a pulse nor a capture, which no limit holds"
            )));
        };
        let mut energy = 0.0;
        for sample in samples {
            check_at_most(
                "max_amplitude",
                max_amplitude,
                sample.norm(),
                "",
                &format!("the amplitude of a pulse on {port}"),
            )?;
            energy += sample.norm_sqr() * SAMPLE_DURATION;
        }
        Ok(energy)
    }

    /// Adds a frame that plays or captures, at the frequency its clock starts at unless that was set.
    fn add_frame(&mut self, port: &str, clock: &str) {
        self.frames.insert((port.to_string(), clock.to_string()));
        if !self.set_clocks.contains(clock) {
            self.add_frequency(clock, self.get_first_frequency(clock));
        }
    }

    /// Widens the range of frequencies that a clock has by `frequency`.
    fn add_frequency(&mut self, clock: &str, frequency: f64) {
        let ends = self
            .frequencies
            .entry(clock.to_string())
            .or_insert([frequency, frequency]);
        *ends = [ends[0].min(frequency), ends[1].max(frequency)];
    }

    /// The frequency a clock starts at; the clock of what plays without one has none, and is at 0.
    fn get_first_frequency(&self, clock: &str) -> f64 {
        self.clocks.get(clock).copied().unwrap_or(0.0)
    }

    /// That each frame stays as near to its frequency of the limits as they allow.
    fn check_frequencies(&self) -> Result<(), Error> {
        for (port, clock) in &self.frames {
            let frame = format!("{port}-{clock}");
            let Some(own) = self.limits.frequencies.get(&frame) else {
                return Err(Error::invalid_input(format!(
                    "{frame} may not be used: the limits' frequencies have none for it"
                )));
            };
            for frequency in self.frequencies[clock] {
                check_at_most(
                    "max_frequency_offset",
                    self.limits.max_frequency_offset,
                    (frequency - own).abs(),
                    "Hz",
                    &format!("the offset of {frame} from {own} Hz, at {frequency} Hz"),
                )?;
            }
        }
        Ok(())
    }
}

/// That no two pulses on a port overlap, in a schedule or a loop's body: their amplitudes would add up to more than
/// either.
fn check_no_overlap(operations: &[TimedOperation]) -> Result<(), Error> {
    // When each port is free again. The first pass of a loop is enough: what steps in it is a delay that nothing else
    // is done during, so that the pulses keep their order, and one pass ends before the next.
    let mut free: BTreeMap<&str, f64> = BTreeMap::new();
    for timed in sort_by_time(operations) {
        for port in get_played_ports(&timed.operation) {
            if let Some(end) = free.get(port)
                && timed.time < end - TIME_TOLERANCE
            {
                return Err(Error::invalid_input(format!(
                    "two pulses on {port} overlap: with limits, a port plays one at a time"
                )));
            }
            free.insert(port, timed.time + get_duration(&timed.operation));
        }
        if let PulseOperation::LoopOperation { operations, .. }
        | PulseOperation::ConditionalOperation { operations, .. } = &timed.operation
        {
            check_no_overlap(operations)?;
        }
    }
    Ok(())
}

/// The ports that an operation, or what it is made of, plays pulses on.
fn get_played_ports(operation: &PulseOperation) -> BTreeSet<&str> {
    if let PulseOperation::LoopOperation { operations, .. }
    | PulseOperation::ConditionalOperation { operations, .. } = operation
    {
        let inner = operations.iter();
        return inner
            .flat_map(|timed| get_played_ports(&timed.operation))
            .collect();
    }
    if is_acquisition(operation) {
        return BTreeSet::new();
    }
    get_port(operation).into_iter().collect()
}

/// The operations as they are played: a schedule need not list them so.
fn sort_by_time(operations: &[TimedOperation]) -> Vec<&TimedOperation> {
    let mut sorted: Vec<&TimedOperation> = operations.iter().collect();
    sorted.sort_by(|first, second| first.time.total_cmp(&second.time));
    sorted
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::config::Format;

    /// Limits that `schedule` is within.
    const LIMITS: &str = r#"
        max_amplitude = { drive = 0.5, readout = 0.3, coupler = 0.4 }
        max_frequency_offset = 20e6
        max_energy_per_shot = { drive = 1e-6, readout = 1e-6, coupler = 1e-6 }
        max_energy_per_run = { drive = 1e-3, readout = 1e-3, coupler = 1e-3 }
        max_pulse_duration = 50e-6
        max_samples_per_waveform = 2000
        max_capture_duration = 2e-6
        max_repetitions = 1000
        max_points = 100
        max_run_duration = 60
        max_current = 1e-3
        [frequencies]
        "q06:mw-q06.01" = 4.10e9
        "q06:mw-q06.12" = 3.90e9
        "q06:res-q06.ro" = 6.5e9
        "q06_q07:fl-q06_q07.cz" = 400e6
    "#;

    fn get_limits() -> Limits {
        Limits::parse(LIMITS, Format::Toml).unwrap()
    }

    fn square(time: f64, amplitude: f64, duration: f64, port: &str, clock: &str) -> Value {
        json!({"time": time, "name": "SquarePulse", "amplitude": amplitude, "duration": duration,
               "port": port, "clock": clock})
    }

    fn drive(time: f64, amplitude: f64) -> Value {
        square(time, amplitude, 100e-9, "q06:mw", "q06.01")
    }

    fn check(operations: Value, limits: &Limits) -> Result<Usage, Error> {
        let schedule = json!({"repetitions": 1000, "operations": operations, "clocks": {
            "q06.01": 4.11e9, "q06.12": 3.90e9, "q06.ro": 6.5e9, "q06_q07.cz": 0.0
        }});
        let timed = TimedSchedule::from_json(&schedule.to_string()).unwrap();
        check_program(limits, &timed, 10e-6)
    }

    fn get_refusal(operations: Value) -> String {
        check(operations, &get_limits()).err().unwrap().message
    }

    #[test]
    fn a_program_within_its_limits_gives_what_its_repetitions_come_to() {
        let usage = check(
            json!([
                drive(0.0, 0.5),
                square(1e-6, 0.3, 2e-6, "q06:res", "q06.ro"),
                {"time": 1e-6, "name": "IQIntegration", "duration": 2e-6, "port": "q06:res",
                 "clock": "q06.ro", "acq_label": "q0"}
            ]),
            &get_limits(),
        )
        .unwrap();

        assert!((usage.energies["q06:mw"] - 0.25 * 100e-9 * 1000.0).abs() < 1e-15);
        assert!((usage.energies["q06:res"] - 0.09 * 2e-6 * 1000.0).abs() < 1e-15);
        assert!((usage.duration - 10e-3).abs() < 1e-12);
    }

    #[test]
    fn what_is_beyond_a_limit_is_refused_by_the_limit_the_element_and_the_value() {
        let capture = json!({"time": 0, "name": "IQIntegration", "duration": 3e-6, "port": "q06:res",
                             "clock": "q06.ro", "acq_label": "q0"});
        let set = json!({"time": 0, "name": "SetClockFrequency", "clock": "q06.01",
                         "frequency": 4.07e9});
        let cases = [
            (
                json!([drive(0.0, -0.6)]),
                ["max_amplitude", "q06:mw", "0.6"],
            ),
            (
                json!([square(0.0, 0.1, 3e-6, "q06:mw", "q06.01")]),
                ["max_samples_per_waveform", "q06:mw", "3000"],
            ),
            (
                json!([capture]),
                ["max_capture_duration", "q06:res", "0.000003 s"],
            ),
            (
                json!([set, drive(0.0, 0.1)]),
                ["max_frequency_offset", "q06:mw-q06.01", "4070000000 Hz"],
            ),
            // The frame of a coupler starts at 0 Hz until its CZ is known.
            (
                json!([square(0.0, 0.1, 1e-6, "q06_q07:fl", "q06_q07.cz")]),
                [
                    "max_frequency_offset",
                    "q06_q07:fl-q06_q07.cz",
                    "400000000 Hz",
                ],
            ),
            (
                json!([square(0.0, 0.1, 1e-6, "q06:res", "q06.01")]),
                ["may not be used", "q06:res-q06.01", "frequencies"],
            ),
        ];
        for (operations, expected) in cases {
            let message = get_refusal(operations);
            for part in expected {
                assert!(message.contains(part), "{part}: {message}");
            }
        }
    }

    #[test]
    fn a_kind_without_a_limit_may_not_be_played() {
        let mut limits = get_limits();
        limits
            .max_amplitude
            .remove(&crate::limits::FrameKind::Drive);

        let error = check(json!([drive(0.0, 0.0)]), &limits).err().unwrap();

        assert!(error.message.contains("no limit for drive"), "{error}");
    }

    #[test]
    fn a_loop_counts_each_pass_and_what_steps_at_each_of_its_values() {
        let stepped = |step: f64, operation: Value| {
            json!([{"time": 0, "name": "LoopOperation", "repetitions": 5, "pass_duration": 1e-6,
            "operations": [
                {"time": 0, "name": "SteppedOperation", "step": step, "operation": operation},
                drive(200e-9, 0.1)
            ]}])
        };
        let pulse = json!({"name": "SquarePulse", "amplitude": 0.1, "duration": 100e-9,
                           "port": "q06:mw", "clock": "q06.01"});
        let frequency =
            json!({"name": "SetClockFrequency", "clock": "q06.01", "frequency": 4.10e9});

        let usage = check(stepped(0.1, pulse.clone()), &get_limits()).unwrap();

        let squares = 0.01 + 0.04 + 0.09 + 0.16 + 0.25 + 5.0 * 0.01;
        assert!((usage.energies["q06:mw"] - squares * 100e-9 * 1000.0).abs() < 1e-15);
        let message = get_refusal(stepped(0.15, pulse));
        assert!(message.contains("max_amplitude"), "{message}");
        let message = get_refusal(stepped(6e6, frequency));
        assert!(message.contains("at 4124000000 Hz"), "{message}");
    }

    #[test]
    fn the_energy_of_a_shot_is_that_of_all_its_pulses_on_a_port() {
        let mut limits = get_limits();
        limits
            .max_energy_per_shot
            .insert(crate::limits::FrameKind::Drive, 0.25 * 250e-9);

        check(json!([drive(0.0, 0.5), drive(1e-6, 0.5)]), &limits).unwrap();
        let error = check(
            json!([drive(0.0, 0.5), drive(1e-6, 0.5), drive(2e-6, 0.5)]),
            &limits,
        )
        .err()
        .unwrap();

        assert!(error.message.contains("max_energy_per_shot"), "{error}");
        assert!(error.message.contains("q06:mw"), "{error}");
    }

    #[test]
    fn what_a_conditional_sets_may_not_be_set_after_it() {
        let set = |time: f64| {
            json!({"time": time, "name": "SetClockFrequency", "clock": "q06_q07.cz",
                   "frequency": 400e6})
        };
        let flux = square(2e-6, 0.1, 1e-6, "q06_q07:fl", "q06_q07.cz");
        let conditional = json!({"time": 1e-6, "name": "ConditionalOperation", "duration": 0.5e-6,
            "feedback_trigger_label": "q0", "operations": [set(1e-6)]});

        check(json!([set(0.0), flux]), &get_limits()).unwrap();
        let message = get_refusal(json!([conditional, flux]));

        assert!(message.contains("max_frequency_offset"), "{message}");
    }

    #[test]
    fn pulses_that_overlap_on_a_port_are_refused() {
        let other = |time: f64| square(time, 0.5, 100e-9, "q06:mw", "q06.12");
        let in_loop = json!({"time": 0, "name": "LoopOperation", "repetitions": 5,
            "pass_duration": 1e-6, "operations": [drive(0.0, 0.5), other(50e-9)]});
        let beside_loop = json!({"time": 0, "name": "LoopOperation", "repetitions": 5,
            "pass_duration": 1e-6, "operations": [drive(0.0, 0.5)]});

        check(json!([drive(0.0, 0.5), other(100e-9)]), &get_limits()).unwrap();
        for operations in [
            json!([drive(0.0, 0.5), other(50e-9)]),
            json!([in_loop]),
            json!([beside_loop, other(2e-6)]),
        ] {
            let message = get_refusal(operations);
            assert!(message.contains("q06:mw overlap"), "{message}");
        }
    }

    #[test]
    fn a_port_is_used_for_pulses_and_captures_only() {
        let offset = json!([{"time": 0, "name": "VoltageOffset", "offset_path_I": 0.1,
                             "offset_path_Q": 0.0, "port": "q06:mw", "clock": "q06.01"}]);

        let message = get_refusal(offset);

        assert!(
            message.contains("neither a pulse nor a capture"),
            "{message}"
        );
    }
}
