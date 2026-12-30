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

//! The clocks of a timed schedule: those of the schedule, and those of the device that an
//! operation is on.

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};

use super::{Block, Node};
use crate::schedule::device::{DeviceElement, QuantumDevice};
use crate::schedule::pulse::{BASEBAND_CLOCK, DIGITAL_CLOCK, get_clock};
use crate::schedule::untimed::{Operation, Schedule};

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

/// Adds the clocks of a schedule and of those inside it, which its own must agree with.
fn add_schedule_clocks(schedule: &Schedule, clocks: &mut BTreeMap<String, f64>) -> Result<()> {
    for schedulable in &schedule.operations {
        if let Some(inner) = get_nested_schedule(&schedulable.operation) {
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

/// The schedule an operation is, or the one a loop or a conditional is of, however deep.
fn get_nested_schedule(operation: &Operation) -> Option<&Schedule> {
    match operation {
        Operation::Schedule(inner) => Some(inner),
        Operation::Loop(inner) => get_nested_schedule(&inner.body),
        Operation::Conditional(inner) => get_nested_schedule(&inner.body),
        _ => None,
    }
}

/// A clock of the device: its frequency, none when it is not set, and where that is set.
struct DeviceClock {
    frequency: Option<f64>,
    path: String,
}

/// Every clock the device has, by name.
fn get_device_clocks(device: &QuantumDevice) -> BTreeMap<String, DeviceClock> {
    let mut clocks = BTreeMap::new();
    // The clock of a published frame that no element has, such as a coupler's. Added first,
    // so that an element's clock of the same name replaces it.
    if let Some(rules) = &device.program_rules {
        for (name, frame) in &rules.frames {
            let path = format!("'program_rules.frames.{name}.frequency'");
            let frequency = Some(frame.frequency);
            clocks.insert(frame.clock.clone(), DeviceClock { frequency, path });
        }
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

fn add_device_clocks(
    block: &Block,
    device_clocks: &BTreeMap<String, DeviceClock>,
    clocks: &mut BTreeMap<String, f64>,
) -> Result<()> {
    for item in &block.items {
        add_node_clocks(&item.node, device_clocks, clocks)?;
    }
    Ok(())
}

/// Adds the clocks that a node and what is in it use, each with its frequency.
fn add_node_clocks(
    node: &Node,
    device_clocks: &BTreeMap<String, DeviceClock>,
    clocks: &mut BTreeMap<String, f64>,
) -> Result<()> {
    let clock = match node {
        Node::Block(inner) => return add_device_clocks(inner, device_clocks, clocks),
        Node::Conditional { body, .. } => return add_node_clocks(body, device_clocks, clocks),
        Node::Operation(operation) => get_clock(operation),
        Node::Deferred(operation) => operation.get_clock(),
    };
    if let Some(clock) = clock {
        add_clock(clock, device_clocks, clocks)?;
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
    let Some(device_clock) = device_clocks.get(clock) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "an operation is on the clock '{clock}', which neither the schedule's \
                 'clocks' nor the device configuration has"
            ),
        ));
    };
    let Some(frequency) = device_clock.frequency else {
        let path = &device_clock.path;
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "an operation is on the clock '{clock}', whose frequency is not set: \
                 set {path} in the device configuration, or '{clock}' in the \
                 schedule's 'clocks'"
            ),
        ));
    };
    clocks.insert(clock.to_owned(), frequency);
    Ok(())
}
