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

//! `rf_output_on: auto`: the output of an RF module is switched on while a pulse plays, by
//! markers that qblox-scheduler adds to the schedule as operations of their own.

use std::collections::{BTreeMap, BTreeSet};

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::{PulseOperation, TimedOperation, TimedSchedule, get_duration};

use super::crosstalk::get_pulse_port_clock;
use super::time::to_grid_time;

/// Nanoseconds an output takes to come on, to go off, and the longest gap between pulses
/// that it is left on for.
const RISE_TIME: i64 = 15;
const FALL_TIME: i64 = 4;
const GRACE_TIME: i64 = 20;
const NANOSECONDS_PER_SECOND: f64 = 1e9;

/// One span, in nanoseconds from the start of the schedule, that an output is on for.
struct Switch {
    port: String,
    clock: String,
    start: i64,
    end: i64,
}

/// Adds to a schedule, and to each loop and conditional in it, the markers that switch on the
/// outputs for its pulses on the ports and clocks of `automatic`.
pub(crate) fn add_output_switches(
    schedule: &TimedSchedule,
    automatic: &BTreeSet<(String, String)>,
) -> Result<TimedSchedule> {
    let mut switched = schedule.clone();
    add_markers(&mut switched.operations, 0, automatic)?;
    Ok(switched)
}

/// `origin` is when the schedule, or the body of a loop or a conditional, starts.
fn add_markers(
    operations: &mut Vec<TimedOperation>,
    origin: i64,
    automatic: &BTreeSet<(String, String)>,
) -> Result<()> {
    let count = operations.len();
    let mut switches: Vec<Switch> = Vec::new();
    // The position in `switches` of the last one of each port.
    let mut last: BTreeMap<String, usize> = BTreeMap::new();
    for (index, timed) in operations.iter_mut().enumerate() {
        let name = format!("operation {index}");
        let start = to_grid_time(timed.time, &format!("the time of {name}"))?;
        if let PulseOperation::LoopOperation { operations, .. }
        | PulseOperation::ConditionalOperation { operations, .. } = &mut timed.operation
        {
            add_markers(operations, start, automatic)?;
            continue;
        }
        let Some((port, clock)) = get_pulse_port_clock(&timed.operation) else {
            continue;
        };
        let port_clock = (port.to_owned(), clock.to_owned());
        if !automatic.contains(&port_clock) {
            continue;
        }
        let (port, clock) = port_clock;
        let duration = to_grid_time(
            get_duration(&timed.operation),
            &format!("the duration of {name}"),
        )?;
        let is_last = index + 1 == count;
        check_has_room(&name, &port, start - origin, is_last)?;
        let switch = Switch {
            port,
            clock,
            start: start - RISE_TIME,
            end: start + duration,
        };
        add_switch(&mut switches, &mut last, switch, &name)?;
    }
    operations.extend(switches.into_iter().map(get_marker));
    Ok(())
}

/// Checks that there is time to switch the output on before a pulse, and off after it.
/// `into` is how long after the start of what it is in the pulse starts.
fn check_has_room(name: &str, port: &str, into: i64, is_last: bool) -> Result<()> {
    if into < RISE_TIME {
        return Err(get_error(format!(
            "{name} on port '{port}' starts {into} ns into what it is in, and 'rf_output_on: \
             auto' switches the output on {RISE_TIME} ns before it"
        )));
    }
    if is_last {
        return Err(get_error(format!(
            "{name} on port '{port}' is the last operation, and 'rf_output_on: auto' takes \
             {FALL_TIME} ns after it to switch the output off; add an IdlePulse after it"
        )));
    }
    Ok(())
}

/// Adds the span a pulse needs its output on for, or draws out the port's last span over it
/// if the gap between them is too short to switch the output off and on again.
fn add_switch(
    switches: &mut Vec<Switch>,
    last: &mut BTreeMap<String, usize>,
    switch: Switch,
    name: &str,
) -> Result<()> {
    if let Some(&position) = last.get(&switch.port)
        && switches[position].end + GRACE_TIME >= switch.start
    {
        let previous = &mut switches[position];
        if switch.start < previous.start {
            return Err(get_error(format!(
                "{name} on port '{}' is listed after a pulse that starts later, which \
                 'rf_output_on: auto' would leave without the output on; list the pulses \
                 of a port in the order of their times",
                switch.port
            )));
        }
        previous.end = previous.end.max(switch.end);
        return Ok(());
    }
    last.insert(switch.port.clone(), switches.len());
    switches.push(switch);
    Ok(())
}

/// The marker that keeps an output on for a span.
fn get_marker(switch: Switch) -> TimedOperation {
    #[allow(clippy::cast_precision_loss)] // Nanoseconds of a schedule.
    let to_seconds = |time: i64| time as f64 / NANOSECONDS_PER_SECOND;
    TimedOperation {
        time: to_seconds(switch.start),
        operation: PulseOperation::MarkerPulse {
            duration: to_seconds(switch.end - switch.start),
            port: switch.port,
            clock: switch.clock,
            fine_start_delay: 0.0,
            fine_end_delay: 0.0,
        },
    }
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
