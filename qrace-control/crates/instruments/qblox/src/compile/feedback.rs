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

//! Which sequencers send the result of an acquisition, and which play on it.
//!
//! A sequencer that acquires sends a result to an address of the cluster's trigger network.
//! A sequencer that plays a `ConditionalOperation` counts the triggers at that address, and
//! plays if it counted one.

use std::collections::{BTreeMap, BTreeSet};

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::{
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

impl Feedback {
    /// The bits of the addresses of labels in the mask of a `set_cond`.
    // `impl IntoIterator` takes a list, a set or anything else that can be looped over.
    pub(crate) fn get_mask<'a>(&self, labels: impl IntoIterator<Item = &'a String>) -> u32 {
        let mut mask = 0;
        for label in labels {
            if let Some(address) = self.addresses.get(label) {
                mask |= 1 << (address - 1);
            }
        }
        mask
    }

    /// Notes that what a port and clock sends is one trigger or none, whatever it acquires:
    /// what plays on it counts one.
    pub(crate) fn set_sends_one_trigger(&mut self, port: &str, clock: &str) {
        if let Some(label) = self.writers.get(&(port.to_owned(), clock.to_owned())) {
            self.triggers.insert(label.clone(), ONE_TRIGGER);
        }
    }

    /// The address the sequencer of a port and clock sends its results to, if it sends any.
    pub(crate) fn get_write_address(&self, port: &str, clock: &str) -> Option<u32> {
        // Each `?` returns `None` from the function if there is nothing to unwrap.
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
        let mut read_settings = BTreeMap::new();
        for (label, port_clocks) in &self.readers {
            if !port_clocks.contains(&key) {
                continue;
            }
            let Some(&address) = self.addresses.get(label) else {
                continue;
            };
            let settings = self.triggers.get(label).copied().unwrap_or(ONE_TRIGGER);
            read_settings.insert(address, settings);
        }
        read_settings
    }

    /// When the sequencer of a port and clock sets its count of triggers back to none, so
    /// that it counts the result of one acquisition alone: right after each acquisition that
    /// it will play on starts, or later, see [`latch`]. `scope` is the loop
    /// that the instrument runs whose acquisitions these are, or nothing for those in none;
    /// the times in a loop are those of its first pass.
    pub(crate) fn get_latch_resets(&self, port: &str, clock: &str, scope: &str) -> Vec<LatchReset> {
        let key = (port.to_owned(), clock.to_owned());
        let mut latch_resets = Vec::new();
        for time in self.get_resets(port, clock, Some(scope)) {
            let moved = self.resets.get(&(key.clone(), scope.to_owned(), time));
            let latch_reset = match moved {
                Some(moved) => moved.clone(),
                None => LatchReset {
                    time,
                    earliest: time,
                    latest: time,
                    reason: String::new(),
                },
            };
            latch_resets.push(latch_reset);
        }
        latch_resets
    }

    /// Right after each such acquisition of `scope` starts, or of all of them.
    fn get_resets(&self, port: &str, clock: &str, scope: Option<&str>) -> Vec<i64> {
        let key = (port.to_owned(), clock.to_owned());
        // A set, so that each time comes once, and in order.
        let mut resets = BTreeSet::new();
        for (time, label, other) in &self.acquisitions {
            if scope.is_some_and(|scope| scope != other) {
                continue;
            }
            if self.is_read_by(label, &key) {
                resets.insert(time + MIN_TIME_BETWEEN_OPERATIONS);
            }
        }
        resets.into_iter().collect()
    }

    /// Whether a port and clock plays on the result sent under a label.
    fn is_read_by(&self, label: &str, port_clock: &(String, String)) -> bool {
        let readers = self.readers.get(label);
        readers.is_some_and(|port_clocks| port_clocks.contains(port_clock))
    }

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
            if let Some(key) = get_acquisition_port_clock(&timed.operation) {
                self.all_acquisitions.push((name.clone(), time, key));
            }
            match &timed.operation {
                PulseOperation::LoopOperation { operations, .. } => {
                    self.add_operations(operations, &name, port_clocks, conditionals)?;
                }
                PulseOperation::ConditionalOperation { .. } => {
                    self.add_conditional(
                        &name,
                        scope,
                        time,
                        &timed.operation,
                        port_clocks,
                        conditionals,
                    )?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Notes what a `ConditionalOperation` plays on and acquires, and adds it to
    /// `conditionals`, once for each label it plays on.
    fn add_conditional(
        &mut self,
        name: &str,
        scope: &str,
        time: i64,
        operation: &PulseOperation,
        port_clocks: &[(String, String)],
        conditionals: &mut Vec<Conditional>,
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
        let mut labels = vec![feedback_trigger_label];
        labels.extend(other_feedback_trigger_labels);
        check_operator(name, *feedback_trigger_operator, labels.len())?;
        check_conditional_duration(name, *duration)?;
        let readers = get_readers(name, operations, port_clocks)?;
        self.add_conditional_acquisitions(name, operations)?;
        for label in labels {
            self.add_address(label)?;
            self.readers
                .entry(label.clone())
                .or_default()
                .extend(readers.iter().cloned());
            conditionals.push(Conditional {
                name: name.to_owned(),
                scope: scope.to_owned(),
                time,
                label: label.clone(),
                readers: readers.clone(),
            });
        }
        Ok(())
    }

    /// Notes what is acquired in the conditional called `name`.
    fn add_conditional_acquisitions(
        &mut self,
        name: &str,
        operations: &[TimedOperation],
    ) -> Result<()> {
        for inner in operations {
            let Some(key) = get_acquisition_port_clock(&inner.operation) else {
                continue;
            };
            let time = to_grid_time(inner.time, &format!("a time in {name}"))?;
            self.all_acquisitions.push((name.to_owned(), time, key));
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

    /// Notes an acquisition that sends its result under a label.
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
        self.check_has_one_label(&key, label)?;
        let triggers = get_triggers(&timed.operation);
        self.check_label_has_one_result(name, label, triggers)?;
        self.triggers.insert(label.to_owned(), triggers);
        self.writers.insert(key, label.to_owned());
        self.acquisitions
            .push((time, label.to_owned(), scope.to_owned()));
        Ok(())
    }

    /// Checks that a port and clock has sent under no label but this one.
    fn check_has_one_label(&self, key: &(String, String), label: &str) -> Result<()> {
        let (port, clock) = key;
        if let Some(other) = self.writers.get(key)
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
        Ok(())
    }

    /// Checks that what was sent under a label before is the same kind of result.
    fn check_label_has_one_result(
        &self,
        name: &str,
        label: &str,
        triggers: TriggerReadSettings,
    ) -> Result<()> {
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
        Ok(())
    }

    /// Checks that a result was acquired for a conditional to play on, and that none of the
    /// sequencers that play it has set its count back since.
    fn check_conditional(&self, conditional: &Conditional) -> Result<()> {
        let acquired = self.get_acquired_time(conditional)?;
        self.check_no_other_result_is_sent(conditional, acquired)?;
        self.check_result_is_remembered(conditional, acquired)
    }

    /// When the result a conditional plays on was acquired: the last one with its label, in
    /// its loop, before it.
    fn get_acquired_time(&self, conditional: &Conditional) -> Result<i64> {
        let Conditional {
            name,
            scope,
            time,
            label,
            ..
        } = conditional;
        let acquired = self
            .acquisitions
            .iter()
            .filter(|(acquired, other, loop_name)| {
                other == label && loop_name == scope && acquired <= time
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
        Ok(acquired)
    }

    /// A sequencer that sends results sends that of every acquisition it does. Those of
    /// the conditional itself come after it has started, on what was counted by then.
    fn check_no_other_result_is_sent(
        &self,
        conditional: &Conditional,
        acquired: i64,
    ) -> Result<()> {
        let Conditional {
            name, time, label, ..
        } = conditional;
        for (other, start, key) in &self.all_acquisitions {
            let is_sent = self.writers.get(key).is_some_and(|other| other == label);
            if is_sent && other != name && *start > acquired && start <= time {
                let (port, clock) = key;
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{name} is a ConditionalOperation on '{label}', acquired at \
                         {acquired} ns, and {other} acquires on port '{port}' and clock \
                         '{clock}' at {start} ns: its result is sent as well, and counted with \
                         the first. Play on a result before the next acquisition of its port \
                         and clock"
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Checks that no sequencer that plays a conditional has set its count back for a later
    /// result before the conditional starts.
    fn check_result_is_remembered(&self, conditional: &Conditional, acquired: i64) -> Result<()> {
        let Conditional {
            name,
            time,
            label,
            readers,
            ..
        } = conditional;
        for (port, clock) in readers {
            let reset = self
                .get_resets(port, clock, None)
                .into_iter()
                .find(|reset| *reset > acquired + MIN_TIME_BETWEEN_OPERATIONS && reset <= time);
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

/// What an operation is called: by its place, and by what it is in, if it is in a loop.
fn get_name(index: usize, parent: &str) -> String {
    if parent.is_empty() {
        format!("operation {index}")
    } else {
        format!("operation {index} of {parent}")
    }
}

/// The port and clock an operation acquires on, if it is an acquisition.
fn get_acquisition_port_clock(operation: &PulseOperation) -> Option<(String, String)> {
    let (true, Some(port), Some(clock)) = (
        is_acquisition(operation),
        get_port(operation),
        get_clock(operation),
    ) else {
        return None;
    };
    Some((port.to_owned(), clock.to_owned()))
}

/// How many triggers the result of an acquisition is, and whether fewer is the result to play
/// on.
fn get_triggers(operation: &PulseOperation) -> TriggerReadSettings {
    // The result of an integration is one trigger or none; a count is as many triggers
    // as were counted.
    match operation {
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

/// Checks that a conditional is no longer than one instruction waits.
fn check_conditional_duration(name: &str, duration: f64) -> Result<()> {
    let duration = to_grid_time(duration, &format!("the duration of {name}"))?;
    if duration > IMMEDIATE_MAX_WAIT_TIME {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{name} is a ConditionalOperation of {duration} ns; one lasts at most \
                 {IMMEDIATE_MAX_WAIT_TIME} ns"
            ),
        ));
    }
    Ok(())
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
