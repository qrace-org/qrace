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

//! When each sequencer sets its count of triggers back.
//!
//! A result is counted 364 ns after its acquisition ends, or for a count of triggers 364 ns
//! after each of them. One that is sent before the acquisition a conditional plays on, or in
//! the repetition before, can so arrive after the count was set back at the start of that
//! acquisition, and be counted with it. The count is then set back later: once the other
//! results have been counted, and before the one that is played on is.

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};
use crate::schedule::{
    PulseOperation, TRIGGER_DELAY, TimedOperation, TimedSchedule, TriggerOperator, get_duration,
    get_feedback_trigger_label, get_trigger_protocol,
};

use super::{Feedback, get_acquisition_port_clock, get_name, get_readers};
use crate::qblox::compile::assign::get_port_clock;
use crate::qblox::compile::operations::get_repetition_duration;
use crate::qblox::compile::program::MIN_TIME_BETWEEN_OPERATIONS;
use crate::qblox::compile::time::to_grid_time;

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

/// An acquisition, in one pass of the loops it is in and one repetition: a result sent.
#[derive(Clone)]
struct SentResult {
    name: String,
    key: (String, String),
    start: i64,
    /// How long after its start the first and the last of its triggers are counted.
    first: i64,
    last: i64,
}

/// A conditional, in one pass of the loops it is in.
struct PlayedConditional {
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

/// What a schedule does that bears on the counts, pass by pass.
#[derive(Default)]
struct Instances {
    sends: Vec<SentResult>,
    conditionals: Vec<PlayedConditional>,
    resets: Vec<Reset>,
}

/// The counts that are to be set back, by the port and clock that counts, the loop, and when
/// they would be if nothing were in the way.
type LatchResets = BTreeMap<((String, String), String, i64), LatchReset>;

impl Instances {
    /// Notes what the operations of a schedule, or of a pass of the loop called `scope` that
    /// starts `offset` after the first, do.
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
                    for number in get_noted_passes(*repetitions) {
                        self.add(operations, &name, offset + number * pass, port_clocks)?;
                    }
                }
                PulseOperation::ConditionalOperation { .. } => {
                    self.add_conditional(name, &timed.operation, start, offset, port_clocks)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Notes what a `ConditionalOperation` that starts at `start` acquires and plays on.
    fn add_conditional(
        &mut self,
        name: String,
        operation: &PulseOperation,
        start: i64,
        offset: i64,
        port_clocks: &[(String, String)],
    ) -> Result<()> {
        let PulseOperation::ConditionalOperation {
            feedback_trigger_label,
            other_feedback_trigger_labels,
            feedback_trigger_operator,
            duration,
            operations,
        } = operation
        else {
            return Ok(());
        };
        for inner in operations {
            let inner_start = to_grid_time(inner.time, &format!("a time in {name}"))?;
            self.add_send(&name, &inner.operation, inner_start + offset)?;
        }
        let duration = to_grid_time(*duration, &format!("the duration of {name}"))?;
        let mut labels = vec![feedback_trigger_label.clone()];
        labels.extend(other_feedback_trigger_labels.iter().cloned());
        let readers = get_readers(&name, operations, port_clocks)?;
        self.conditionals.push(PlayedConditional {
            name,
            start,
            end: start + duration,
            operator: *feedback_trigger_operator,
            labels,
            readers: readers.into_iter().collect(),
        });
        Ok(())
    }

    /// Notes the result an operation sends, if it is an acquisition.
    fn add_send(&mut self, name: &str, operation: &PulseOperation, start: i64) -> Result<()> {
        let Some(key) = get_acquisition_port_clock(operation) else {
            return Ok(());
        };
        let duration = to_grid_time(get_duration(operation), &format!("the duration of {name}"))?;
        let delay = to_grid_time(TRIGGER_DELAY, "the trigger delay")?;
        // Triggers on an input are sent as they come.
        let is_counting = get_trigger_protocol(operation).is_some();
        self.sends.push(SentResult {
            name: name.to_owned(),
            key,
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
                before.push(SentResult {
                    name: format!("{} of the repetition before", send.name),
                    start,
                    // The other fields are those of `send`.
                    ..send.clone()
                });
                start -= duration;
            }
        }
        self.sends.extend(before);
    }

    /// The last count that a port and clock sets back before a conditional that it plays.
    fn find_last_reset(
        &self,
        feedback: &Feedback,
        reader: &(String, String),
        conditional_start: i64,
    ) -> Option<&Reset> {
        self.resets
            .iter()
            .filter(|reset| {
                reset.start + MIN_TIME_BETWEEN_OPERATIONS <= conditional_start
                    && feedback.is_read_by(&reset.label, reader)
            })
            .max_by_key(|reset| reset.start)
    }

    /// When the result that is played on was acquired: the last that was given the label
    /// before the conditional starts.
    fn find_played_start(&self, label: &str, conditional_start: i64) -> Option<i64> {
        self.resets
            .iter()
            .filter(|reset| reset.label == label && reset.start <= conditional_start)
            .map(|reset| reset.start)
            .max()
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
        let instances = get_instances(schedule, port_clocks, latencies)?;

        let mut resets = LatchResets::new();
        for conditional in &instances.conditionals {
            for reader in &conditional.readers {
                self.place_reset(&mut resets, &instances, conditional, reader, latencies)?;
            }
        }
        for reset in resets.values() {
            if reset.earliest > reset.time && reset.earliest > reset.latest {
                return Err(reset.get_error(reset.earliest - reset.latest));
            }
        }
        // Those that can stay where they are need no note.
        self.resets = resets
            .into_iter()
            .filter(|(_, reset)| reset.earliest > reset.time)
            .collect();
        Ok(())
    }

    /// Narrows when `reader` may set its count back for one conditional it plays: not before
    /// the results that come before the one played on have been counted, and not after that
    /// one is.
    fn place_reset(
        &self,
        resets: &mut LatchResets,
        instances: &Instances,
        conditional: &PlayedConditional,
        reader: &(String, String),
        latencies: &BTreeMap<String, i64>,
    ) -> Result<()> {
        let Some(last) = instances.find_last_reset(self, reader, conditional.start) else {
            return Ok(());
        };
        // How much later than in the first pass of its loops.
        let offset = last.start - last.first_start;
        let time = last.first_start + MIN_TIME_BETWEEN_OPERATIONS;
        let key = (reader.clone(), last.scope.clone(), time);
        let reset = resets.entry(key).or_insert_with(|| LatchReset {
            time,
            earliest: time,
            latest: i64::MAX,
            reason: String::new(),
        });
        let latency = get_latency(latencies, reader);
        for label in &conditional.labels {
            let is_sent_under_label =
                |send: &&SentResult| self.writers.get(&send.key) == Some(label);
            let Some(intended) = instances.find_played_start(label, conditional.start) else {
                continue;
            };
            for send in instances.sends.iter().filter(is_sent_under_label) {
                // Its start, as the reader has it.
                let arrives = send.start + get_latency(latencies, &send.key) - latency;
                if send.start < intended {
                    let counted = arrives + send.last + MIN_TIME_BETWEEN_OPERATIONS;
                    wait_for_earlier_result(reset, send, counted - offset, label, conditional);
                } else if send.start > intended {
                    check_later_result(send, arrives, label, conditional)?;
                }
            }
            // The one that is played on is counted after the count is set back.
            for send in instances.sends.iter().filter(is_sent_under_label) {
                if send.start == intended {
                    let arrives = send.start + get_latency(latencies, &send.key) - latency;
                    let latest = arrives + send.first - MIN_TIME_BETWEEN_OPERATIONS - offset;
                    set_before_played_result(reset, send, latest, conditional)?;
                }
            }
        }
        if reset.earliest > reset.time {
            // And before the conditional starts.
            let latest = conditional.start - MIN_TIME_BETWEEN_OPERATIONS - offset;
            reset.latest = reset.latest.min(latest);
        }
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

/// Every acquisition, conditional and count set back of a schedule, pass by pass, with the
/// results still on their way from the repetitions before.
fn get_instances(
    schedule: &TimedSchedule,
    port_clocks: &[(String, String)],
    latencies: &BTreeMap<String, i64>,
) -> Result<Instances> {
    let mut instances = Instances::default();
    instances.add(&schedule.operations, "", 0, port_clocks)?;
    let duration = get_repetition_duration(schedule)?;
    let latest_latency = latencies.values().copied().max().unwrap_or_default();
    instances.add_repetitions_before(duration, schedule.repetitions, latest_latency);
    Ok(instances)
}

/// The passes of a loop that are noted: the first two and the last. Every other one has
/// around it what the second has.
fn get_noted_passes(repetitions: u32) -> Vec<i64> {
    let last = i64::from(repetitions) - 1;
    let mut passes = vec![0, 1, last];
    passes.retain(|pass| *pass <= last);
    passes.dedup();
    passes
}

/// How much later than the others a port and clock starts, in nanoseconds.
fn get_latency(latencies: &BTreeMap<String, i64>, (port, clock): &(String, String)) -> i64 {
    let latency = latencies.get(&get_port_clock(port, clock));
    latency.copied().unwrap_or_default()
}

/// Puts off setting a count back until a result that is not to be counted has been, at
/// `counted`.
fn wait_for_earlier_result(
    reset: &mut LatchReset,
    send: &SentResult,
    counted: i64,
    label: &str,
    conditional: &PlayedConditional,
) {
    if counted > reset.earliest {
        reset.earliest = counted;
        reset.reason = format!(
            "{} sends its result to '{label}', and {}, a ConditionalOperation on the result of \
             an acquisition after it, would count it with that one",
            send.name, conditional.name
        );
    }
}

/// Checks that a result sent after the one that is played on is not counted while the
/// conditional plays. `arrives` is its start as the reader has it.
fn check_later_result(
    send: &SentResult,
    arrives: i64,
    label: &str,
    conditional: &PlayedConditional,
) -> Result<()> {
    // What the conditional itself acquires is sent if it is played,
    // which keeps 'or' and 'and' holding.
    let is_harmless = send.name == conditional.name
        && matches!(
            conditional.operator,
            TriggerOperator::Or | TriggerOperator::And
        );
    if arrives + send.first < conditional.end && !is_harmless {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{} sends its result to '{label}' while {}, a ConditionalOperation on an \
                 earlier one, is played, which would count it: {} has to start {} ns later, or \
                 the conditional end that much sooner",
                send.name,
                conditional.name,
                send.name,
                conditional.end - arrives - send.first
            ),
        ));
    }
    Ok(())
}

/// Sets a count back no later than `latest`, when the result that is played on, `send`, is
/// about to be counted.
fn set_before_played_result(
    reset: &mut LatchReset,
    send: &SentResult,
    latest: i64,
    conditional: &PlayedConditional,
) -> Result<()> {
    reset.latest = reset.latest.min(latest);
    if latest < reset.time {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the result of {} is counted before {}, a ConditionalOperation on it, has set \
                 its count back: the 'latency_corrections' of its port and clock and of those \
                 that play on it are {} ns too far apart",
                send.name,
                conditional.name,
                reset.time - latest
            ),
        ));
    }
    Ok(())
}
