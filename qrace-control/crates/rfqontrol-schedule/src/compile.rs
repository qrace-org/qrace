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

//! Compilation of a schedule to a timed schedule with a device configuration, pass by pass,
//! as qblox-scheduler's device passes do it.

mod clocks;
mod gates;
mod timing;

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};

use crate::device::{QuantumDevice, SchedulingStrategy};
use crate::pulse::PulseOperation;
use crate::schedule::{ReferencePoint, Schedule};
use crate::timed::{TimedOperation, TimedSchedule, check_timed_schedule};

const NANOSECONDS_PER_SECOND: f64 = 1e9;

/// A schedule whose gates are pulse-level operations.
struct Block {
    name: String,
    /// How long the block lasts, if it is given a length.
    duration: Option<f64>,
    items: Vec<Item>,
}

struct Item {
    label: Option<String>,
    reference: Reference,
    ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
    rel_time: f64,
    /// More places the item may go; it starts at the latest of them all.
    more: Vec<Constraint>,
    node: Node,
    /// Seconds from the start of the block; set by the timing pass.
    time: f64,
}

/// A place an item may go, besides the one its own fields give.
struct Constraint {
    /// The label of the item it is placed against; the start of the block if none.
    reference: Option<String>,
    ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
    rel_time: f64,
}

/// The item another is placed against.
enum Reference {
    /// The item before it; the start of the block for the first.
    Previous,
    Label(String),
    Index(usize),
}

enum Node {
    Operation(PulseOperation),
    Block(Block),
}

impl Item {
    /// An item that starts when the one before it ends.
    fn new(node: Node) -> Self {
        Self {
            label: None,
            reference: Reference::Previous,
            ref_pt: ReferencePoint::End,
            ref_pt_new: ReferencePoint::Start,
            rel_time: 0.0,
            more: Vec::new(),
            node,
            time: 0.0,
        }
    }
}

/// Compiles a schedule to a timed schedule: every gate becomes the pulse-level operations the
/// device configuration has for it, and every operation gets its time.
///
/// Fails with `InvalidInput` when the schedule or the device configuration cannot be used,
/// and with `Unsupported` when either asks for something that is not implemented.
pub fn compile_to_device(schedule: &Schedule, device: &QuantumDevice) -> Result<TimedSchedule> {
    if device.scheduling_strategy != SchedulingStrategy::Asap {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "the device configuration's scheduling strategy is 'alap'; only 'asap' is supported",
        ));
    }
    if schedule.repetitions == 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a schedule is run at least once; 'repetitions' is 0",
        ));
    }
    let mut block = gates::get_block(schedule, device)?;
    let clocks = clocks::get_clocks(schedule, &block, device)?;
    timing::set_times(&mut block)?;

    let mut operations = Vec::new();
    add_operations(block, 0.0, &mut operations);
    // A stable sort: operations at the same nanosecond stay in the order they were written.
    operations.sort_by(|first, second| {
        get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
    });
    set_phases(&mut operations);
    let timed = TimedSchedule {
        name: schedule.name.clone(),
        repetitions: schedule.repetitions,
        clocks,
        operations,
    };
    check_timed_schedule(&timed)?;
    Ok(timed)
}

/// Makes each `SetClockPhase` the shift from the phase its clock has by then: what the
/// operations before it shifted it by since the schedule started, or since the phase was last
/// reset. One that sets the phase the clock already has is left out.
fn set_phases(operations: &mut Vec<TimedOperation>) {
    let mut phases: BTreeMap<String, f64> = BTreeMap::new();
    operations.retain_mut(|timed| {
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                *phases.entry(clock.clone()).or_default() += phase_shift;
            }
            PulseOperation::ResetClockPhase { clock } => {
                phases.remove(clock);
            }
            PulseOperation::SetClockPhase { phase, clock } => {
                let now = phases.insert(clock.clone(), *phase).unwrap_or(0.0);
                // A whole turn more or less is the same phase.
                let mut phase_shift = (phase - now) % 360.0;
                if phase_shift > 180.0 {
                    phase_shift -= 360.0;
                } else if phase_shift <= -180.0 {
                    phase_shift += 360.0;
                }
                if phase_shift.abs() < 1e-9 {
                    return false;
                }
                timed.operation = PulseOperation::ShiftClockPhase {
                    phase_shift,
                    clock: clock.clone(),
                };
            }
            _ => {}
        }
        true
    });
}

fn add_operations(block: Block, start: f64, operations: &mut Vec<TimedOperation>) {
    for item in block.items {
        let time = start + item.time;
        match item.node {
            Node::Operation(operation) => operations.push(TimedOperation { time, operation }),
            Node::Block(inner) => add_operations(inner, time, operations),
        }
    }
}

/// What a schedule is called in an error: by its name, if it has one.
fn get_schedule_name(name: &str) -> String {
    if name.is_empty() {
        "the schedule".to_owned()
    } else {
        format!("the schedule '{name}'")
    }
}

fn get_nanosecond(time: f64) -> f64 {
    (time * NANOSECONDS_PER_SECOND).round_ties_even()
}
