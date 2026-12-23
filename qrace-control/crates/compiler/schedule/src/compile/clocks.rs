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

//! The clocks of a timed schedule: those of the schedule, and those of the device that an
//! operation is on.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};

use super::{Block, Node};
use crate::device::{DeviceElement, QuantumDevice};
use crate::pulse::{BASEBAND_CLOCK, DIGITAL_CLOCK, get_clock};
use crate::schedule::{Operation, Schedule};

/// A clock of the schedule is used with the schedule's frequency, also when the device has
/// another for it.
pub(super) fn get_clocks(
    schedule: &Schedule,
    block: &Block,
    device: &QuantumDevice,
) -> Result<BTreeMap<String, f64>> {
    let mut clocks = BTreeMap::new();
    add_schedule_clocks(schedule, &mut clocks)?;
    let device_clocks = get_device_clocks(device);
    add_device_clocks(block, &device_clocks, &mut clocks)?;
    Ok(clocks)
}

fn add_schedule_clocks(schedule: &Schedule, clocks: &mut BTreeMap<String, f64>) -> Result<()> {
    for schedulable in &schedule.operations {
        // The schedule an operation is, or the one a loop is of, however many loops deep.
        let mut operation = &schedulable.operation;
        loop {
            operation = match operation {
                Operation::Loop(inner) => &inner.body,
                Operation::Conditional(inner) => &inner.body,
                _ => break,
            };
        }
        if let Operation::Schedule(inner) = operation {
            add_schedule_clocks(inner, clocks)?;
        }
    }
    for (clock, &frequency) in &schedule.clocks {
        if let Some(&other) = clocks.get(clock)
            && other != frequency
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the clock '{clock}' has two frequencies in the schedule: {other} Hz and \
                     {frequency} Hz"
                ),
            ));
        }
        clocks.insert(clock.clone(), frequency);
    }
    Ok(())
}

/// The frequency of each clock of the device; none when it is not set.
fn get_device_clocks(device: &QuantumDevice) -> BTreeMap<String, DeviceClock> {
    let mut clocks = BTreeMap::new();
    // The clock of a published frame that no element has, such as a coupler's.
    for (name, frame) in device.program_rules.iter().flat_map(|rules| &rules.frames) {
        let path = format!("'program_rules.frames.{name}.frequency'");
        let frequency = Some(frame.frequency);
        clocks.insert(frame.clock.clone(), DeviceClock { frequency, path });
    }
    for (name, element) in &device.elements {
        let DeviceElement::BasicTransmonElement(element) = element;
        let frequencies = &element.clock_freqs;
        for (suffix, field, frequency) in [
            ("01", "f01", frequencies.f01),
            ("12", "f12", frequencies.f12),
            ("ro", "readout", frequencies.readout),
        ] {
            let path = format!("'clock_freqs.{field}' of '{name}'");
            clocks.insert(format!("{name}.{suffix}"), DeviceClock { frequency, path });
        }
    }
    clocks
}

/// A clock of the device: its frequency, none when it is not set, and where that is set.
struct DeviceClock {
    frequency: Option<f64>,
    path: String,
}

fn add_device_clocks(
    block: &Block,
    device_clocks: &BTreeMap<String, DeviceClock>,
    clocks: &mut BTreeMap<String, f64>,
) -> Result<()> {
    for item in &block.items {
        // What a conditional is of, however it is wrapped.
        let mut node = &item.node;
        while let Node::Conditional { body, .. } = node {
            node = body;
        }
        match node {
            Node::Block(inner) => {
                add_device_clocks(inner, device_clocks, clocks)?;
                continue;
            }
            Node::Operation(operation) => {
                if let Some(clock) = get_clock(operation) {
                    add_clock(clock, device_clocks, clocks)?;
                }
                continue;
            }
            Node::Deferred(operation) => {
                if let Some(clock) = operation.get_clock() {
                    add_clock(clock, device_clocks, clocks)?;
                }
                continue;
            }
            Node::Conditional { .. } => unreachable!("unwrapped above"),
        }
    }
    Ok(())
}

/// Adds the frequency of a clock an operation is on, unless it is there.
fn add_clock(
    clock: &str,
    device_clocks: &BTreeMap<String, DeviceClock>,
    clocks: &mut BTreeMap<String, f64>,
) -> Result<()> {
    if clock == BASEBAND_CLOCK || clock == DIGITAL_CLOCK || clocks.contains_key(clock) {
        return Ok(());
    }
    match device_clocks.get(clock) {
        Some(DeviceClock {
            frequency: Some(frequency),
            ..
        }) => {
            clocks.insert(clock.to_owned(), *frequency);
        }
        Some(DeviceClock {
            frequency: None,
            path,
        }) => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "an operation is on the clock '{clock}', whose frequency is not set: \
                         set {path} in the device configuration, or '{clock}' in the \
                         schedule's 'clocks'"
                ),
            ));
        }
        None => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "an operation is on the clock '{clock}', which neither the schedule's \
                         'clocks' nor the device configuration has"
                ),
            ));
        }
    }
    Ok(())
}
