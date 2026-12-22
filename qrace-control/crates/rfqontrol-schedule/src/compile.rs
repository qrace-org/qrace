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

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};

use crate::device::QuantumDevice;
use crate::pulse::{PulseOperation, TriggerOperator};
use crate::schedule::{ReferencePoint, Schedule};
use crate::stepped::set_pass;
use crate::timed::{TimedOperation, TimedSchedule, check_timed_schedule};

const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// The most operations of a timed schedule: loops are written out, pass after pass.
const MAX_OPERATIONS: u64 = 1_000_000;

/// A schedule whose gates are pulse-level operations.
struct Block {
    name: String,
    /// How long the block lasts, if it is given a length.
    duration: Option<f64>,
    /// Whether each item goes as late as what it is placed against allows, as qblox-scheduler
    /// places it: against the item after it. What a gate is made of never does.
    is_late: bool,
    /// Whether the items, placed in order against what they follow, are timed as soon as
    /// possible and then each moved as late as what follows it allows: as late as possible, a
    /// schedule that places an operation against one before it, as a converted program does.
    is_in_order: bool,
    /// How many times the items are done, one pass after the other.
    repetitions: u32,
    /// How long one pass lasts, in seconds; set by the timing pass.
    pass_duration: f64,
    /// Whether the instrument runs the passes: the timed schedule then has one.
    is_realtime: bool,
    /// Whether it is of a `LoopOperation`, whose pass a `SteppedOperation` in it steps with.
    is_loop: bool,
    items: Vec<Item>,
}

struct Item {
    label: Option<String>,
    reference: Reference,
    ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
    rel_time: f64,
    /// Whether it names its own point: it then stays where it is against what it is placed
    /// against when the items are moved late in order.
    is_exact: bool,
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
    /// Whether it names the point of the item it places.
    is_exact: bool,
}

/// The item another is placed against.
enum Reference {
    /// The item before it, and the start of the block for the first; in a block that is late,
    /// the item after it, and the end of the block for the last.
    Neighbour,
    Label(String),
    Index(usize),
}

enum Node {
    Operation(PulseOperation),
    Block(Block),
    /// What is done only if the last measurement with the label came to 1.
    Conditional {
        label: String,
        /// The labels of more measurements, and which of them all came to 1.
        others: Vec<String>,
        operator: TriggerOperator,
        body: Box<Node>,
        /// Seconds, the time the hardware needs at its end included; set by the timing pass.
        duration: f64,
    },
}

impl Item {
    /// An item that starts when the one before it ends.
    fn new(node: Node) -> Self {
        Self {
            label: None,
            reference: Reference::Neighbour,
            ref_pt: ReferencePoint::End,
            ref_pt_new: ReferencePoint::Start,
            rel_time: 0.0,
            is_exact: false,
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
    if schedule.repetitions == 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a schedule is run at least once; 'repetitions' is 0",
        ));
    }
    let mut block = gates::get_block(schedule, device)?;
    let clocks = clocks::get_clocks(schedule, &block, device)?;
    // Before the times are set: a pass is placed after each pass before it.
    let count = count_operations(&block);
    if count > MAX_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{} is more than {MAX_OPERATIONS} operations with its loops written out",
                get_schedule_name(&schedule.name)
            ),
        ));
    }
    timing::set_times(&mut block)?;

    let mut operations = Vec::with_capacity(count as usize);
    add_operations(&block, 0.0, &mut operations);
    // A stable sort: operations at the same nanosecond stay in the order they were written.
    operations.sort_by(|first, second| {
        get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
    });
    set_phases(&mut operations)?;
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
///
/// What a `ConditionalOperation` shifts a clock by is not known until it is measured: a
/// `SetClockPhase` of that clock after it is `InvalidInput`, until the phase is reset.
fn set_phases(operations: &mut Vec<TimedOperation>) -> Result<()> {
    let mut phases: BTreeMap<String, f64> = BTreeMap::new();
    // The clocks whose phase depends on what is measured.
    let mut unknown: BTreeSet<String> = BTreeSet::new();
    let mut fault = None;
    operations.retain_mut(|timed| {
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                *phases.entry(clock.clone()).or_default() += phase_shift;
            }
            PulseOperation::ResetClockPhase { clock } => {
                phases.remove(clock);
                unknown.remove(clock);
            }
            PulseOperation::ConditionalOperation { operations, .. } => {
                if let Err(error) = add_conditional_phases(operations, &mut unknown) {
                    fault.get_or_insert(error);
                }
            }
            PulseOperation::LoopOperation {
                repetitions,
                operations,
                ..
            } => match get_loop_phases(operations) {
                Ok((shifts, loop_unknown)) => {
                    for (clock, shift) in shifts {
                        let phase_shift = shift.over(*repetitions);
                        if shift.is_reset {
                            unknown.remove(&clock);
                            phases.insert(clock, phase_shift);
                        } else {
                            *phases.entry(clock).or_default() += phase_shift;
                        }
                    }
                    unknown.extend(loop_unknown);
                }
                Err(error) => {
                    fault.get_or_insert(error);
                }
            },
            PulseOperation::SetClockPhase { clock, .. } if unknown.contains(clock) => {
                fault.get_or_insert_with(|| {
                    Error::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "a SetClockPhase of the clock '{clock}' follows a \
                             ConditionalOperation that shifts its phase: the phase it has by \
                             then depends on what is measured. Reset the phase of the clock \
                             first"
                        ),
                    )
                });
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
    fault.map_or(Ok(()), Err)
}

/// Notes the clocks whose phase a `ConditionalOperation` shifts or resets: what their phase
/// is after it depends on what is measured.
fn add_conditional_phases(
    operations: &[TimedOperation],
    unknown: &mut BTreeSet<String>,
) -> Result<()> {
    for inner in operations {
        match &inner.operation {
            PulseOperation::ShiftClockPhase { clock, .. }
            | PulseOperation::ResetClockPhase { clock } => {
                unknown.insert(clock.clone());
            }
            PulseOperation::SetClockPhase { clock, .. } => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "a SetClockPhase of the clock '{clock}' in a ConditionalOperation is \
                         not implemented; a ShiftClockPhase is"
                    ),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// What a pass of a loop shifts the phase of a clock by.
#[derive(Debug, Clone, Copy, Default)]
struct PhaseShift {
    /// Whether the pass resets the phase, and the shift is what it is since.
    is_reset: bool,
    /// The shift in the first pass.
    first: f64,
    /// What the shift of each pass is more than that of the one before it.
    step: f64,
}

impl PhaseShift {
    /// The shift over all the passes: that of the last one, if each resets the phase.
    fn over(self, repetitions: u32) -> f64 {
        let passes = f64::from(repetitions);
        if self.is_reset {
            self.first + self.step * (passes - 1.0)
        } else {
            self.first * passes + self.step * (passes * (passes - 1.0) / 2.0)
        }
    }
}

/// The shift of each clock that a pass shifts.
type PhaseShifts = BTreeMap<String, PhaseShift>;

/// What one pass of a loop does to the phase of each clock it shifts: whether it resets it,
/// and the shift since that, or over the whole pass. With them, the clocks whose phase after
/// a pass depends on what is measured: those a `ConditionalOperation` in it shifts or resets,
/// until they are reset.
///
/// A `SetClockPhase` in the loop is `Unsupported`: the shift it is differs from pass to pass.
fn get_loop_phases(operations: &[TimedOperation]) -> Result<(PhaseShifts, BTreeSet<String>)> {
    let mut shifts = PhaseShifts::new();
    let mut unknown = BTreeSet::new();
    for timed in operations {
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                shifts.entry(clock.clone()).or_default().first += phase_shift;
            }
            PulseOperation::SteppedOperation { step, operation } => {
                if let PulseOperation::ShiftClockPhase { phase_shift, clock } = &**operation {
                    let shift = shifts.entry(clock.clone()).or_default();
                    shift.first += phase_shift;
                    shift.step += step;
                }
            }
            PulseOperation::ResetClockPhase { clock } => {
                unknown.remove(clock);
                let shift = PhaseShift {
                    is_reset: true,
                    ..PhaseShift::default()
                };
                shifts.insert(clock.clone(), shift);
            }
            PulseOperation::ConditionalOperation { operations, .. } => {
                add_conditional_phases(operations, &mut unknown)?;
            }
            PulseOperation::SetClockPhase { clock, .. } => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "a SetClockPhase of the clock '{clock}' in a loop with the strategy \
                         'realtime' is not implemented; a ShiftClockPhase is, and so is the \
                         loop without that strategy"
                    ),
                ));
            }
            PulseOperation::LoopOperation {
                repetitions,
                operations,
                ..
            } => {
                let (inner_shifts, inner_unknown) = get_loop_phases(operations)?;
                for (clock, inner_shift) in inner_shifts {
                    let phase_shift = inner_shift.over(*repetitions);
                    if inner_shift.is_reset {
                        unknown.remove(&clock);
                        let shift = PhaseShift {
                            is_reset: true,
                            first: phase_shift,
                            step: 0.0,
                        };
                        shifts.insert(clock, shift);
                    } else {
                        shifts.entry(clock).or_default().first += phase_shift;
                    }
                }
                unknown.extend(inner_unknown);
            }
            _ => {}
        }
    }
    Ok((shifts, unknown))
}

/// How many operations a block is with its loops written out; no more than fits a number.
fn count_operations(block: &Block) -> u64 {
    let pass = block.items.iter().fold(0_u64, |count, item| {
        count.saturating_add(count_node_operations(&item.node))
    });
    if block.is_realtime && block.repetitions > 1 {
        // One pass, and the loop it is in.
        return pass.saturating_add(1);
    }
    pass.saturating_mul(u64::from(block.repetitions))
}

fn count_node_operations(node: &Node) -> u64 {
    match node {
        Node::Operation(_) => 1,
        Node::Block(inner) => count_operations(inner),
        Node::Conditional { body, .. } => count_node_operations(body).saturating_add(1),
    }
}

/// Adds the operations of a block, pass after pass.
fn add_operations(block: &Block, start: f64, operations: &mut Vec<TimedOperation>) {
    // Each pass starts where the one before it ends, added up as qblox-scheduler adds it, so
    // that the times are the same to the last bit.
    let mut offset = 0.0;
    let stretch = get_block_stretch(block);
    for pass in 0..block.repetitions {
        let start = start + offset;
        offset += block.pass_duration + stretch * f64::from(pass);
        let first = operations.len();
        for item in &block.items {
            add_node_operations(&item.node, start + item.time, operations);
        }
        if block.is_loop {
            set_pass(&mut operations[first..], pass);
        }
    }
}

/// How much longer each pass of a block is than the one before it: what the delays that step
/// in it grow by. None for a block that is no loop.
fn get_block_stretch(block: &Block) -> f64 {
    fn add(node: &Node) -> f64 {
        match node {
            Node::Operation(PulseOperation::SteppedOperation { step, operation })
                if matches!(**operation, PulseOperation::IdlePulse { .. }) =>
            {
                *step
            }
            // A schedule in the loop is part of its pass; a loop in it has passes of its own.
            Node::Block(inner) if !inner.is_loop => {
                inner.items.iter().map(|item| add(&item.node)).sum()
            }
            _ => 0.0,
        }
    }
    if !block.is_loop {
        return 0.0;
    }
    block.items.iter().map(|item| add(&item.node)).sum()
}

/// Adds the operations of a node that starts at `time`.
fn add_node_operations(node: &Node, time: f64, operations: &mut Vec<TimedOperation>) {
    match node {
        Node::Operation(operation) => operations.push(TimedOperation {
            time,
            operation: operation.clone(),
        }),
        Node::Block(inner) if inner.is_realtime && inner.repetitions > 1 => {
            let mut pass = Vec::new();
            for item in &inner.items {
                add_node_operations(&item.node, time + item.time, &mut pass);
            }
            pass.sort_by(|first, second| {
                get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
            });
            operations.push(TimedOperation {
                time,
                operation: PulseOperation::LoopOperation {
                    repetitions: inner.repetitions,
                    pass_duration: inner.pass_duration,
                    operations: pass,
                },
            });
        }
        Node::Block(inner) => add_operations(inner, time, operations),
        Node::Conditional {
            label,
            others,
            operator,
            body,
            duration,
        } => {
            let mut inner = Vec::new();
            add_node_operations(body, time, &mut inner);
            inner.sort_by(|first, second| {
                get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
            });
            operations.push(TimedOperation {
                time,
                operation: PulseOperation::ConditionalOperation {
                    feedback_trigger_label: label.clone(),
                    other_feedback_trigger_labels: others.clone(),
                    feedback_trigger_operator: *operator,
                    duration: *duration,
                    operations: inner,
                },
            });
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
