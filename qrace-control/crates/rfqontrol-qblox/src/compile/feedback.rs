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
    PulseOperation, TimedOperation, TimedSchedule, TriggerCondition, get_clock,
    get_feedback_trigger_label, get_port, is_acquisition,
};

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
    /// When each acquisition that sends a result starts, in nanoseconds, and its label.
    acquisitions: Vec<(i64, String)>,
    /// Every acquisition: its position in the schedule, when it starts, its port and clock.
    all_acquisitions: Vec<(usize, i64, (String, String))>,
}

impl Feedback {
    /// The bit of a label's address in the mask of a `set_cond`.
    pub(crate) fn get_mask(&self, label: &str) -> u32 {
        self.addresses
            .get(label)
            .map_or(0, |address| 1 << (address - 1))
    }

    /// The address the sequencer of a port and clock sends its results to, if it sends any.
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

    /// When the sequencer of a port and clock sets its count of triggers back to none, in
    /// nanoseconds from the start of the schedule: right after each acquisition that it will
    /// play on starts, so that it counts the result of that one alone.
    pub(crate) fn get_latch_resets(&self, port: &str, clock: &str) -> Vec<i64> {
        let key = (port.to_owned(), clock.to_owned());
        let resets: BTreeSet<i64> = self
            .acquisitions
            .iter()
            .filter(|(_, label)| {
                self.readers
                    .get(label)
                    .is_some_and(|port_clocks| port_clocks.contains(&key))
            })
            .map(|(time, _)| time + MIN_TIME_BETWEEN_OPERATIONS)
            .collect();
        resets.into_iter().collect()
    }
}

/// Finds who sends and who plays on each label, and checks that every `ConditionalOperation`
/// can be played. `port_clocks` are all the ports and clocks of the schedule.
pub(crate) fn get_feedback(
    schedule: &TimedSchedule,
    port_clocks: &[(String, String)],
) -> Result<Feedback> {
    let mut feedback = Feedback::default();
    let mut conditionals = Vec::new();
    for (index, timed) in schedule.operations.iter().enumerate() {
        let time = to_grid_time(timed.time, &format!("the time of operation {index}"))?;
        if let Some(label) = get_feedback_trigger_label(&timed.operation) {
            feedback.add_writer(index, timed, time, label)?;
        }
        if let (true, Some(port), Some(clock)) = (
            is_acquisition(&timed.operation),
            get_port(&timed.operation),
            get_clock(&timed.operation),
        ) {
            let key = (port.to_owned(), clock.to_owned());
            feedback.all_acquisitions.push((index, time, key));
        }
        if let PulseOperation::LoopOperation { operations, .. } = &timed.operation {
            feedback.add_loop(index, operations)?;
        }
        let PulseOperation::ConditionalOperation {
            feedback_trigger_label,
            duration,
            operations,
        } = &timed.operation
        else {
            continue;
        };
        let duration = to_grid_time(*duration, &format!("the duration of operation {index}"))?;
        if duration > IMMEDIATE_MAX_WAIT_TIME {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "operation {index} is a ConditionalOperation of {duration} ns; one lasts at \
                     most {IMMEDIATE_MAX_WAIT_TIME} ns"
                ),
            ));
        }
        let readers = get_readers(index, operations, port_clocks)?;
        for inner in operations {
            if let (true, Some(port), Some(clock)) = (
                is_acquisition(&inner.operation),
                get_port(&inner.operation),
                get_clock(&inner.operation),
            ) {
                let inner_time = to_grid_time(inner.time, &format!("a time in operation {index}"))?;
                let key = (port.to_owned(), clock.to_owned());
                feedback.all_acquisitions.push((index, inner_time, key));
            }
        }
        feedback.add_address(feedback_trigger_label)?;
        feedback
            .readers
            .entry(feedback_trigger_label.clone())
            .or_default()
            .extend(readers.iter().cloned());
        conditionals.push((index, time, feedback_trigger_label.as_str(), readers));
    }
    for (index, time, label, readers) in conditionals {
        feedback.check_conditional(index, time, label, &readers)?;
    }
    Ok(feedback)
}

impl Feedback {
    /// Notes what a loop that the instrument runs acquires, in its first pass. It sends no
    /// result to play on: that is not implemented.
    fn add_loop(&mut self, index: usize, operations: &[TimedOperation]) -> Result<()> {
        for timed in operations {
            if let PulseOperation::LoopOperation { operations, .. } = &timed.operation {
                self.add_loop(index, operations)?;
                continue;
            }
            if get_feedback_trigger_label(&timed.operation).is_some() {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "operation {index} is a LoopOperation with an acquisition that has a \
                         'feedback_trigger_label': a result to play on is not acquired in a \
                         loop that the instrument runs yet. A loop without the strategy \
                         'realtime' is written out, and can acquire one"
                    ),
                ));
            }
            if let (true, Some(port), Some(clock)) = (
                is_acquisition(&timed.operation),
                get_port(&timed.operation),
                get_clock(&timed.operation),
            ) {
                let time = to_grid_time(timed.time, &format!("a time in operation {index}"))?;
                let key = (port.to_owned(), clock.to_owned());
                self.all_acquisitions.push((index, time, key));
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
        index: usize,
        timed: &TimedOperation,
        time: i64,
        label: &str,
    ) -> Result<()> {
        if label.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("the 'feedback_trigger_label' of operation {index} is empty"),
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
                    "operation {index} sends its result under the 'feedback_trigger_label' \
                     '{label}', as an acquisition before it does that is another kind of \
                     result, or a count with another 'threshold' or \
                     'feedback_trigger_condition'; what plays on a label takes one of them"
                ),
            ));
        }
        self.triggers.insert(label.to_owned(), triggers);
        self.writers.insert(key, label.to_owned());
        self.acquisitions.push((time, label.to_owned()));
        Ok(())
    }

    /// Checks that a result was acquired for a conditional to play on, and that none of the
    /// sequencers that play it has set its count back since.
    fn check_conditional(
        &self,
        index: usize,
        time: i64,
        label: &str,
        readers: &BTreeSet<(String, String)>,
    ) -> Result<()> {
        let acquired = self
            .acquisitions
            .iter()
            .filter(|(acquired, other)| other == label && *acquired <= time)
            .map(|(acquired, _)| *acquired)
            .max();
        let Some(acquired) = acquired else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "operation {index} is a ConditionalOperation on '{label}', and no \
                     acquisition before it has that 'feedback_trigger_label'. Give it to the \
                     Measure with the protocol 'ThresholdedIQIntegration', or to the \
                     ThresholdedIQIntegration, whose result it is to play on"
                ),
            ));
        };
        // A sequencer that sends results sends that of every acquisition it does. Those of
        // the conditional itself come after it has started, on what was counted by then.
        let other = self.all_acquisitions.iter().find(|(other, start, key)| {
            let sends = self.writers.get(key).is_some_and(|other| other == label);
            sends && *other != index && *start > acquired && *start <= time
        });
        if let Some((other, start, (port, clock))) = other {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "operation {index} is a ConditionalOperation on '{label}', acquired at \
                     {acquired} ns, and operation {other} acquires on port '{port}' and clock \
                     '{clock}' at {start} ns: its result is sent as well, and counted with the \
                     first. Play on a result before the next acquisition of its port and clock"
                ),
            ));
        }
        for (port, clock) in readers {
            let reset = self
                .get_latch_resets(port, clock)
                .into_iter()
                .find(|reset| *reset > acquired + MIN_TIME_BETWEEN_OPERATIONS && *reset <= time);
            if let Some(reset) = reset {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "operation {index} is a ConditionalOperation on '{label}', acquired at \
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

/// The ports and clocks that play what a conditional has: those of its pulses, and every
/// port of a clock that it shifts or sets.
fn get_readers(
    index: usize,
    operations: &[TimedOperation],
    port_clocks: &[(String, String)],
) -> Result<BTreeSet<(String, String)>> {
    let mut readers = BTreeSet::new();
    for (inner_index, inner) in operations.iter().enumerate() {
        if get_feedback_trigger_label(&inner.operation).is_some() {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "operation {inner_index} of operation {index} is an acquisition with a \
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
