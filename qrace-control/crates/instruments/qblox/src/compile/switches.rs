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

//! `rf_output_on: auto`: the output of an RF module is switched on while a pulse plays, by
//! markers that qblox-scheduler adds to the schedule as operations of their own.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{PulseOperation, TimedOperation, TimedSchedule, get_duration};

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
    switch(&mut switched.operations, 0, automatic)?;
    Ok(switched)
}

/// `origin` is when the schedule, or the body of a loop or a conditional, starts.
fn switch(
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
            switch(operations, start, automatic)?;
            continue;
        }
        let Some((port, clock)) = get_pulse_port_clock(&timed.operation) else {
            continue;
        };
        if !automatic.contains(&(port.to_owned(), clock.to_owned())) {
            continue;
        }
        let duration = to_grid_time(
            get_duration(&timed.operation),
            &format!("the duration of {name}"),
        )?;
        let on = start - RISE_TIME;
        let end = start + duration;
        if on < origin {
            return Err(get_error(format!(
                "{name} on port '{port}' starts {} ns into what it is in, and 'rf_output_on: \
                 auto' switches the output on {RISE_TIME} ns before it",
                start - origin
            )));
        }
        if index + 1 == count {
            return Err(get_error(format!(
                "{name} on port '{port}' is the last operation, and 'rf_output_on: auto' takes \
                 {FALL_TIME} ns after it to switch the output off; add an IdlePulse after it"
            )));
        }
        if let Some(&position) = last.get(port)
            && switches[position].end + GRACE_TIME >= on
        {
            let previous = &mut switches[position];
            if on < previous.start {
                return Err(get_error(format!(
                    "{name} on port '{port}' is listed after a pulse that starts later, which \
                     'rf_output_on: auto' would leave without the output on; list the pulses \
                     of a port in the order of their times"
                )));
            }
            previous.end = previous.end.max(end);
            continue;
        }
        last.insert(port.to_owned(), switches.len());
        switches.push(Switch {
            port: port.to_owned(),
            clock: clock.to_owned(),
            start: on,
            end,
        });
    }
    #[allow(clippy::cast_precision_loss)] // Nanoseconds of a schedule.
    let to_seconds = |time: i64| time as f64 / NANOSECONDS_PER_SECOND;
    operations.extend(switches.into_iter().map(|switch| TimedOperation {
        time: to_seconds(switch.start),
        operation: PulseOperation::MarkerPulse {
            duration: to_seconds(switch.end - switch.start),
            port: switch.port,
            clock: switch.clock,
            fine_start_delay: 0.0,
            fine_end_delay: 0.0,
        },
    }));
    Ok(())
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
