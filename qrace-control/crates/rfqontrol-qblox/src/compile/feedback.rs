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

//! Which sequencers send the result of an acquisition, and which play on it.
//!
//! A sequencer that acquires sends a result to an address of the cluster's trigger network.
//! A sequencer that plays a `ConditionalOperation` counts the triggers at that address, and
//! plays if it counted one.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{
    PulseOperation, TimedOperation, TimedSchedule, TriggerCondition, TriggerOperator, get_clock,
    get_feedback_trigger_label, get_port, is_acquisition,
};

mod latch;

pub(crate) use latch::LatchReset;

use super::instructions::TriggerReadSettings;
use super::program::{IMMEDIATE_MAX_WAIT_TIME, MIN_TIME_BETWEEN_OPERATIONS};
use super::time::to_grid_time;

/// The addresses of a cluster's trigger network are 1 to this.
const MAX_TRIGGER_ADDRESS: u32 = 15;
/// The result of an integration: one trigger if it is 1, and none if it is 0.
const ONE_TRIGGER: TriggerReadSettings = TriggerReadSettings {
    thresholded_acq_trigger_invert: false,
    thresholded_acq_trigger_count: 1,
};

/// Who sends and who plays on each `feedback_trigger_label` of a schedule.
#[derive(Debug, Default)]
pub(crate) struct Feedback {
    /// The address of each label, in the order the schedule first has them.
    addresses: BTreeMap<String, u32>,
    /// The ports and clocks that play on the result sent under each label.
    readers: BTreeMap<String, BTreeSet<(String, String)>>,
    /// The label each port and clock sends its results under.
    writers: BTreeMap<(String, String), String>,
    /// How many triggers each label's result is, and whether fewer is the result to play on.
    triggers: BTreeMap<String, TriggerReadSettings>,
    /// When each acquisition that sends a result starts, in nanoseconds, its label, and the
    /// loop that the instrument runs it is in: what that `LoopOperation` is called, or nothing.
    acquisitions: Vec<(i64, String, String)>,
    /// Every acquisition: the operation it is, or the conditional it is in, when it starts,
    /// and its port and clock.
    all_acquisitions: Vec<(String, i64, (String, String))>,
    /// The counts that are set back later than right after their acquisition starts, by the
    /// port and clock that counts, the loop, and when they would otherwise be.
    resets: BTreeMap<((String, String), String, i64), LatchReset>,
}

impl Feedback {
    /// The bits of the addresses of labels in the mask of a `set_cond`.
    pub(crate) fn get_mask<'a>(&self, labels: impl IntoIterator<Item = &'a String>) -> u32 {
        let addresses = labels
            .into_iter()
            .filter_map(|label| self.addresses.get(label));
        addresses.fold(0, |mask, address| mask | 1 << (address - 1))
    }

    /// The address the sequencer of a port and clock sends its results to, if it sends any.
    /// Notes that what a port and clock sends is one trigger or none, whatever it acquires:
    /// what plays on it counts one.
    pub(crate) fn set_sends_one_trigger(&mut self, port: &str, clock: &str) {
        if let Some(label) = self.writers.get(&(port.to_owned(), clock.to_owned())) {
            self.triggers.insert(label.clone(), ONE_TRIGGER);
        }
    }

    pub(crate) fn get_write_address(&self, port: &str, clock: &str) -> Option<u32> {
        let label = self.writers.get(&(port.to_owned(), clock.to_owned()))?;
        self.addresses.get(label).copied()
    }

    /// The addresses the sequencer of a port and clock plays on, and when it takes each to
    /// have triggered.
    pub(crate) fn get_read_settings(
        &self,
        port: &str,
        clock: &str,
    ) -> BTreeMap<u32, TriggerReadSettings> {
        let key = (port.to_owned(), clock.to_owned());
        self.readers
            .iter()
            .filter(|(_, port_clocks)| port_clocks.contains(&key))
            .filter_map(|(label, _)| {
                let settings = self.triggers.get(label).copied().unwrap_or(ONE_TRIGGER);
                Some((*self.addresses.get(label)?, settings))
            })
            .collect()
    }

    /// When the sequencer of a port and clock sets its count of triggers back to none, so
    /// that it counts the result of one acquisition alone: right after each acquisition that
    /// it will play on starts, or later, see [`latch`]. `scope` is the loop
    /// that the instrument runs whose acquisitions these are, or nothing for those in none;
    /// the times in a loop are those of its first pass.
    pub(crate) fn get_latch_resets(&self, port: &str, clock: &str, scope: &str) -> Vec<LatchReset> {
        let key = (port.to_owned(), clock.to_owned());
        let resets = self.get_resets(port, clock, Some(scope)).into_iter();
        resets
            .map(|time| {
                let moved = self.resets.get(&(key.clone(), scope.to_owned(), time));
                moved.cloned().unwrap_or(LatchReset {
                    time,
                    earliest: time,
                    latest: time,
                    reason: String::new(),
                })
            })
            .collect()
    }

    /// Right after each such acquisition of `scope` starts, or of all of them.
    fn get_resets(&self, port: &str, clock: &str, scope: Option<&str>) -> Vec<i64> {
        let key = (port.to_owned(), clock.to_owned());
        let resets: BTreeSet<i64> = self
            .acquisitions
            .iter()
            .filter(|(_, label, other)| {
                scope.is_none_or(|scope| scope == other)
                    && self
                        .readers
                        .get(label)
                        .is_some_and(|port_clocks| port_clocks.contains(&key))
            })
            .map(|(time, _, _)| time + MIN_TIME_BETWEEN_OPERATIONS)
            .collect();
        resets.into_iter().collect()
    }
}

/// A `ConditionalOperation` of a schedule: what it is called, the loop it is in, when it
/// starts, a label it plays on, and the ports and clocks that play it. One on several labels
/// is one of these for each.
struct Conditional {
    name: String,
    scope: String,
    time: i64,
    label: String,
    readers: BTreeSet<(String, String)>,
}

/// Finds who sends and who plays on each label, and checks that every `ConditionalOperation`
/// can be played. `port_clocks` are all the ports and clocks of the schedule.
pub(crate) fn get_feedback(
    schedule: &TimedSchedule,
    port_clocks: &[(String, String)],
) -> Result<Feedback> {
    let mut feedback = Feedback::default();
    let mut conditionals = Vec::new();
    feedback.add_operations(&schedule.operations, "", port_clocks, &mut conditionals)?;
    for conditional in &conditionals {
        feedback.check_conditional(conditional)?;
    }
    Ok(feedback)
}

/// What an operation is called: by its place, and by what it is in, if it is in a loop.
fn get_name(index: usize, parent: &str) -> String {
    if parent.is_empty() {
        format!("operation {index}")
    } else {
        format!("operation {index} of {parent}")
    }
}

impl Feedback {
    /// Notes what the operations of a schedule, or of a pass of the loop called `scope`,
    /// acquire and play on. The times in a loop are those of its first pass.
    fn add_operations(
        &mut self,
        operations: &[TimedOperation],
        scope: &str,
        port_clocks: &[(String, String)],
        conditionals: &mut Vec<Conditional>,
    ) -> Result<()> {
        for (index, timed) in operations.iter().enumerate() {
            let name = get_name(index, scope);
            let time = to_grid_time(timed.time, &format!("the time of {name}"))?;
            if let Some(label) = get_feedback_trigger_label(&timed.operation) {
                self.add_writer(&name, timed, time, label, scope)?;
            }
            if let (true, Some(port), Some(clock)) = (
                is_acquisition(&timed.operation),
                get_port(&timed.operation),
                get_clock(&timed.operation),
            ) {
                let key = (port.to_owned(), clock.to_owned());
                self.all_acquisitions.push((name.clone(), time, key));
            }
            if let PulseOperation::LoopOperation { operations, .. } = &timed.operation {
                self.add_operations(operations, &name, port_clocks, conditionals)?;
                continue;
            }
            let PulseOperation::ConditionalOperation {
                feedback_trigger_label,
                other_feedback_trigger_labels,
                feedback_trigger_operator,
                duration,
                operations,
            } = &timed.operation
            else {
                continue;
            };
            let labels = std::iter::once(feedback_trigger_label);
            let labels: Vec<&String> = labels.chain(other_feedback_trigger_labels).collect();
            check_operator(&name, *feedback_trigger_operator, labels.len())?;
            let duration = to_grid_time(*duration, &format!("the duration of {name}"))?;
            if duration > IMMEDIATE_MAX_WAIT_TIME {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{name} is a ConditionalOperation of {duration} ns; one lasts at most \
                         {IMMEDIATE_MAX_WAIT_TIME} ns"
                    ),
                ));
            }
            let readers = get_readers(&name, operations, port_clocks)?;
            for inner in operations {
                if let (true, Some(port), Some(clock)) = (
                    is_acquisition(&inner.operation),
                    get_port(&inner.operation),
                    get_clock(&inner.operation),
                ) {
                    let inner_time = to_grid_time(inner.time, &format!("a time in {name}"))?;
                    let key = (port.to_owned(), clock.to_owned());
                    self.all_acquisitions.push((name.clone(), inner_time, key));
                }
            }
            for label in labels {
                self.add_address(label)?;
                self.readers
                    .entry(label.clone())
                    .or_default()
                    .extend(readers.iter().cloned());
                conditionals.push(Conditional {
                    name: name.clone(),
                    scope: scope.to_owned(),
                    time,
                    label: label.clone(),
                    readers: readers.clone(),
                });
            }
        }
        Ok(())
    }

    fn add_address(&mut self, label: &str) -> Result<()> {
        if self.addresses.contains_key(label) {
            return Ok(());
        }
        let address = self.addresses.len() as u32 + 1;
        if address > MAX_TRIGGER_ADDRESS {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "'{label}' is one 'feedback_trigger_label' more than the \
                     {MAX_TRIGGER_ADDRESS} a cluster has addresses for"
                ),
            ));
        }
        self.addresses.insert(label.to_owned(), address);
        Ok(())
    }

    fn add_writer(
        &mut self,
        name: &str,
        timed: &TimedOperation,
        time: i64,
        label: &str,
        scope: &str,
    ) -> Result<()> {
        if label.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("the 'feedback_trigger_label' of {name} is empty"),
            ));
        }
        self.add_address(label)?;
        let (Some(port), Some(clock)) = (get_port(&timed.operation), get_clock(&timed.operation))
        else {
            return Ok(());
        };
        let key = (port.to_owned(), clock.to_owned());
        if let Some(other) = self.writers.get(&key)
            && other != label
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the acquisitions on port '{port}' and clock '{clock}' have the \
                     'feedback_trigger_label' '{other}' and '{label}'; those on one port and \
                     clock send their results under one label. Give them the same label: a \
                     ConditionalOperation plays on the last result before it"
                ),
            ));
        }
        // The result of an integration is one trigger or none; a count is as many triggers
        // as were counted.
        let triggers = match &timed.operation {
            PulseOperation::ThresholdedTriggerCount {
                threshold,
                feedback_trigger_condition,
                ..
            } => TriggerReadSettings {
                thresholded_acq_trigger_invert: *feedback_trigger_condition
                    == TriggerCondition::LessThan,
                thresholded_acq_trigger_count: *threshold,
            },
            _ => ONE_TRIGGER,
        };
        if let Some(other) = self.triggers.get(label)
            && *other != triggers
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{name} sends its result under the 'feedback_trigger_label' \
                     '{label}', as an acquisition before it does that is another kind of \
                     result, or a count with another 'threshold' or \
                     'feedback_trigger_condition'; what plays on a label takes one of them"
                ),
            ));
        }
        self.triggers.insert(label.to_owned(), triggers);
        self.writers.insert(key, label.to_owned());
        self.acquisitions
            .push((time, label.to_owned(), scope.to_owned()));
        Ok(())
    }

    /// Checks that a result was acquired for a conditional to play on, and that none of the
    /// sequencers that play it has set its count back since.
    fn check_conditional(&self, conditional: &Conditional) -> Result<()> {
        let Conditional {
            name,
            scope,
            time,
            label,
            readers,
        } = conditional;
        let time = *time;
        let acquired = self
            .acquisitions
            .iter()
            .filter(|(acquired, other, loop_name)| {
                other == label && loop_name == scope && *acquired <= time
            })
            .map(|(acquired, _, _)| *acquired)
            .max();
        let is_acquired_elsewhere = self
            .acquisitions
            .iter()
            .any(|(_, other, loop_name)| other == label && loop_name != scope);
        if acquired.is_none() && is_acquired_elsewhere {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "{name} is a ConditionalOperation on '{label}', and what has that \
                     'feedback_trigger_label' is acquired in a loop that the instrument runs \
                     and it is not in, or outside the one it is in: playing on a result of \
                     another loop, or of none, is not implemented. Acquire it in the loop of \
                     the conditional, before it. A loop that is written out pass after pass, \
                     as one of a schedule without the strategy 'realtime' is, has no such limit"
                ),
            ));
        }
        let Some(acquired) = acquired else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{name} is a ConditionalOperation on '{label}', and no \
                     acquisition before it has that 'feedback_trigger_label'. Give it to the \
                     ThresholdedIQIntegration whose result it is to play on, or in a schedule \
                     of gates to the Measure with that protocol"
                ),
            ));
        };
        // A sequencer that sends results sends that of every acquisition it does. Those of
        // the conditional itself come after it has started, on what was counted by then.
        let other = self.all_acquisitions.iter().find(|(other, start, key)| {
            let sends = self.writers.get(key).is_some_and(|other| other == label);
            sends && other != name && *start > acquired && *start <= time
        });
        if let Some((other, start, (port, clock))) = other {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{name} is a ConditionalOperation on '{label}', acquired at \
                     {acquired} ns, and {other} acquires on port '{port}' and clock \
                     '{clock}' at {start} ns: its result is sent as well, and counted with the \
                     first. Play on a result before the next acquisition of its port and clock"
                ),
            ));
        }
        for (port, clock) in readers {
            let reset = self
                .get_resets(port, clock, None)
                .into_iter()
                .find(|reset| *reset > acquired + MIN_TIME_BETWEEN_OPERATIONS && *reset <= time);
            if let Some(reset) = reset {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{name} is a ConditionalOperation on '{label}', acquired at \
                         {acquired} ns, and port '{port}' and clock '{clock}' also play on a \
                         result acquired at {} ns: by then they have forgotten the first. Play \
                         on a result before the next one is acquired",
                        reset - MIN_TIME_BETWEEN_OPERATIONS
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// Refuses an operator on a count of labels that it is not for.
fn check_operator(name: &str, operator: TriggerOperator, count: usize) -> Result<()> {
    let is_of_two = matches!(operator, TriggerOperator::Xor | TriggerOperator::Xnor);
    if !is_of_two || count == 2 {
        return Ok(());
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!(
            "{name} is a ConditionalOperation with the operator 'xor' or 'xnor' on {count} \
             labels; either is on two"
        ),
    ))
}

/// The number of an operator in a `set_cond`.
pub(crate) fn get_operator_code(operator: TriggerOperator) -> u32 {
    match operator {
        TriggerOperator::Or => 0,
        TriggerOperator::Nor => 1,
        TriggerOperator::And => 2,
        TriggerOperator::Nand => 3,
        TriggerOperator::Xor => 4,
        TriggerOperator::Xnor => 5,
    }
}

/// The ports and clocks that play what a conditional has: those of its pulses, and every
/// port of a clock that it shifts or sets.
fn get_readers(
    name: &str,
    operations: &[TimedOperation],
    port_clocks: &[(String, String)],
) -> Result<BTreeSet<(String, String)>> {
    let mut readers = BTreeSet::new();
    for (inner_index, inner) in operations.iter().enumerate() {
        if get_feedback_trigger_label(&inner.operation).is_some() {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "operation {inner_index} of {name} is an acquisition with a \
                     'feedback_trigger_label' in a ConditionalOperation: a result to play on is \
                     not acquired in a conditional yet"
                ),
            ));
        }
        match (get_port(&inner.operation), get_clock(&inner.operation)) {
            (Some(port), Some(clock)) => {
                readers.insert((port.to_owned(), clock.to_owned()));
            }
            (None, Some(clock)) => readers.extend(
                port_clocks
                    .iter()
                    .filter(|(_, other)| other == clock)
                    .cloned(),
            ),
            _ => {}
        }
    }
    Ok(readers)
}
