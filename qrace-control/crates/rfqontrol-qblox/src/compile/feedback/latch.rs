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

//! When each sequencer sets its count of triggers back.
//!
//! A result is counted 364 ns after its acquisition ends, or for a count of triggers 364 ns
//! after each of them. One that is sent before the acquisition a conditional plays on, or in
//! the repetition before, can so arrive after the count was set back at the start of that
//! acquisition, and be counted with it. The count is then set back later: once the other
//! results have been counted, and before the one that is played on is.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{
    PulseOperation, TRIGGER_DELAY, TimedOperation, TimedSchedule, TriggerOperator, get_clock,
    get_duration, get_feedback_trigger_label, get_port, get_trigger_protocol, is_acquisition,
};

use super::{Feedback, get_name, get_readers};
use crate::compile::assign::get_port_clock;
use crate::compile::operations::get_repetition_duration;
use crate::compile::program::MIN_TIME_BETWEEN_OPERATIONS;
use crate::compile::time::to_grid_time;

/// A `latch_rst` of a sequencer. All times are in nanoseconds from the start of the schedule,
/// and those in a loop are of its first pass.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct LatchReset {
    /// Right after the acquisition it is of starts, which is where it is if nothing is in
    /// the way.
    pub(crate) time: i64,
    /// The first time by which every result that is not to be counted has been.
    pub(crate) earliest: i64,
    /// The last time before the result that is played on is counted, and before what plays
    /// on it starts.
    pub(crate) latest: i64,
    /// What would be counted with what, for an error.
    pub(crate) reason: String,
}

/// An acquisition, in one pass of the loops it is in and one repetition.
#[derive(Clone)]
struct Send {
    name: String,
    key: (String, String),
    start: i64,
    /// How long after its start the first and the last of its triggers are counted.
    first: i64,
    last: i64,
}

/// A conditional, in one pass of the loops it is in.
struct Played {
    name: String,
    start: i64,
    end: i64,
    operator: TriggerOperator,
    labels: Vec<String>,
    readers: Vec<(String, String)>,
}

/// A count that is set back when an acquisition starts, in one pass of the loops it is in.
struct Reset {
    scope: String,
    /// When its acquisition starts, in this pass and in the first.
    start: i64,
    first_start: i64,
    label: String,
}

#[derive(Default)]
struct Instances {
    sends: Vec<Send>,
    conditionals: Vec<Played>,
    resets: Vec<Reset>,
}

impl Instances {
    /// Notes what the operations of a schedule, or of a pass of the loop called `scope` that
    /// starts `offset` after the first, do. Of the passes of a loop the first two and the
    /// last are noted: every other one has around it what the second has.
    fn add(
        &mut self,
        operations: &[TimedOperation],
        scope: &str,
        offset: i64,
        port_clocks: &[(String, String)],
    ) -> Result<()> {
        for (index, timed) in operations.iter().enumerate() {
            let name = get_name(index, scope);
            let first_start = to_grid_time(timed.time, &format!("the time of {name}"))?;
            let start = first_start + offset;
            self.add_send(&name, &timed.operation, start)?;
            if let Some(label) = get_feedback_trigger_label(&timed.operation) {
                self.resets.push(Reset {
                    scope: scope.to_owned(),
                    start,
                    first_start,
                    label: label.to_owned(),
                });
            }
            match &timed.operation {
                PulseOperation::LoopOperation {
                    repetitions,
                    pass_duration,
                    operations,
                } => {
                    let pass = to_grid_time(*pass_duration, &format!("a pass of {name}"))?;
                    let last = i64::from(*repetitions) - 1;
                    let mut passes = vec![0, 1, last];
                    passes.retain(|pass| *pass <= last);
                    passes.dedup();
                    for number in passes {
                        self.add(operations, &name, offset + number * pass, port_clocks)?;
                    }
                }
                PulseOperation::ConditionalOperation {
                    feedback_trigger_label,
                    other_feedback_trigger_labels,
                    feedback_trigger_operator,
                    duration,
                    operations,
                } => {
                    for inner in operations {
                        let inner_start = to_grid_time(inner.time, &format!("a time in {name}"))?;
                        self.add_send(&name, &inner.operation, inner_start + offset)?;
                    }
                    let duration = to_grid_time(*duration, &format!("the duration of {name}"))?;
                    let labels = std::iter::once(feedback_trigger_label);
                    let readers = get_readers(&name, operations, port_clocks)?;
                    self.conditionals.push(Played {
                        name,
                        start,
                        end: start + duration,
                        operator: *feedback_trigger_operator,
                        labels: labels
                            .chain(other_feedback_trigger_labels)
                            .cloned()
                            .collect(),
                        readers: readers.into_iter().collect(),
                    });
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn add_send(&mut self, name: &str, operation: &PulseOperation, start: i64) -> Result<()> {
        let (true, Some(port), Some(clock)) = (
            is_acquisition(operation),
            get_port(operation),
            get_clock(operation),
        ) else {
            return Ok(());
        };
        let duration = to_grid_time(get_duration(operation), &format!("the duration of {name}"))?;
        let delay = to_grid_time(TRIGGER_DELAY, "the trigger delay")?;
        // Triggers on an input are sent as they come.
        let is_counting = get_trigger_protocol(operation).is_some();
        self.sends.push(Send {
            name: name.to_owned(),
            key: (port.to_owned(), clock.to_owned()),
            start,
            first: delay + if is_counting { 0 } else { duration },
            last: delay + duration,
        });
        Ok(())
    }

    /// Adds the acquisitions of the repetitions before, as far back as a result of one can
    /// still be on its way.
    fn add_repetitions_before(&mut self, duration: i64, repetitions: u32, latest_latency: i64) {
        if repetitions < 2 || duration <= 0 {
            return;
        }
        let mut before = Vec::new();
        for send in &self.sends {
            let mut start = send.start - duration;
            while start + send.last + latest_latency > 0 {
                before.push(Send {
                    name: format!("{} of the repetition before", send.name),
                    start,
                    ..send.clone()
                });
                start -= duration;
            }
        }
        self.sends.extend(before);
    }
}

impl Feedback {
    /// Works out when each sequencer can set its count back, so that what plays on a result
    /// counts that one alone. `latencies` are how much later than the others each port and
    /// clock starts, in nanoseconds.
    pub(crate) fn place_resets(
        &mut self,
        schedule: &TimedSchedule,
        port_clocks: &[(String, String)],
        latencies: &BTreeMap<String, i64>,
    ) -> Result<()> {
        if self.readers.is_empty() {
            return Ok(());
        }
        let get_latency = |(port, clock): &(String, String)| {
            let latency = latencies.get(&get_port_clock(port, clock));
            latency.copied().unwrap_or_default()
        };
        let mut instances = Instances::default();
        instances.add(&schedule.operations, "", 0, port_clocks)?;
        let duration = get_repetition_duration(schedule)?;
        let latest_latency = latencies.values().copied().max().unwrap_or_default();
        instances.add_repetitions_before(duration, schedule.repetitions, latest_latency);

        let mut resets: BTreeMap<((String, String), String, i64), LatchReset> = BTreeMap::new();
        for conditional in &instances.conditionals {
            let name = &conditional.name;
            for reader in &conditional.readers {
                let is_read = |label: &String| {
                    let readers = self.readers.get(label);
                    readers.is_some_and(|readers| readers.contains(reader))
                };
                // The last count that is set back before the conditional.
                let Some(last) = instances
                    .resets
                    .iter()
                    .filter(|reset| {
                        reset.start + MIN_TIME_BETWEEN_OPERATIONS <= conditional.start
                            && is_read(&reset.label)
                    })
                    .max_by_key(|reset| reset.start)
                else {
                    continue;
                };
                let offset = last.start - last.first_start;
                let time = last.first_start + MIN_TIME_BETWEEN_OPERATIONS;
                let key = (reader.clone(), last.scope.clone(), time);
                let reset = resets.entry(key).or_insert_with(|| LatchReset {
                    time,
                    earliest: time,
                    latest: i64::MAX,
                    reason: String::new(),
                });
                let latency = get_latency(reader);
                for label in &conditional.labels {
                    let is_sent = |send: &&Send| self.writers.get(&send.key) == Some(label);
                    // The one that is played on: the last that was given the label.
                    let Some(intended) = instances
                        .resets
                        .iter()
                        .filter(|reset| &reset.label == label && reset.start <= conditional.start)
                        .map(|reset| reset.start)
                        .max()
                    else {
                        continue;
                    };
                    for send in instances.sends.iter().filter(is_sent) {
                        let arrives = send.start + get_latency(&send.key) - latency;
                        if send.start < intended {
                            let counted = arrives + send.last + MIN_TIME_BETWEEN_OPERATIONS;
                            if counted - offset > reset.earliest {
                                reset.earliest = counted - offset;
                                reset.reason = format!(
                                    "{} sends its result to '{label}', and {name}, a \
                                     ConditionalOperation on the result of an acquisition after \
                                     it, would count it with that one",
                                    send.name
                                );
                            }
                        } else if send.start > intended {
                            // What the conditional itself acquires is sent if it is played,
                            // which keeps 'or' and 'and' holding.
                            let keeps = send.name == *name
                                && matches!(
                                    conditional.operator,
                                    TriggerOperator::Or | TriggerOperator::And
                                );
                            if arrives + send.first < conditional.end && !keeps {
                                return Err(Error::new(
                                    ErrorKind::InvalidInput,
                                    format!(
                                        "{} sends its result to '{label}' while {name}, a \
                                         ConditionalOperation on an earlier one, is played, \
                                         which would count it: {} has to start {} ns later, or \
                                         the conditional end that much sooner",
                                        send.name,
                                        send.name,
                                        conditional.end - arrives - send.first
                                    ),
                                ));
                            }
                        }
                    }
                    // The one that is played on is counted after the count is set back.
                    for send in instances.sends.iter().filter(is_sent) {
                        if send.start == intended {
                            let counted = send.start + get_latency(&send.key) - latency;
                            let latest = counted + send.first - MIN_TIME_BETWEEN_OPERATIONS;
                            reset.latest = reset.latest.min(latest - offset);
                            if latest - offset < reset.time {
                                return Err(Error::new(
                                    ErrorKind::InvalidInput,
                                    format!(
                                        "the result of {} is counted before {name}, a \
                                         ConditionalOperation on it, has set its count back: the \
                                         'latency_corrections' of its port and clock and of \
                                         those that play on it are {} ns too far apart",
                                        send.name,
                                        reset.time - (latest - offset)
                                    ),
                                ));
                            }
                        }
                    }
                }
                if reset.earliest > reset.time {
                    // And before the conditional starts.
                    let latest = conditional.start - MIN_TIME_BETWEEN_OPERATIONS - offset;
                    reset.latest = reset.latest.min(latest);
                }
            }
        }
        for reset in resets.values() {
            if reset.earliest > reset.time && reset.earliest > reset.latest {
                return Err(reset.get_error(reset.earliest - reset.latest));
            }
        }
        self.resets = resets
            .into_iter()
            .filter(|(_, reset)| reset.earliest > reset.time)
            .collect();
        Ok(())
    }
}

impl LatchReset {
    /// The error for a count that cannot be set back without the program's timing changing.
    pub(crate) fn get_error(&self, short: i64) -> Error {
        Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{}. The count is set back between the two, for which they have to be {short} \
                 ns further apart",
                self.reason
            ),
        )
    }
}
