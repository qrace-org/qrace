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
mod stretch;
mod timing;

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};

use crate::deferred::DeferredOperation;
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
    /// A delay with a stretch, until it is solved; a point where lines meet; or what reads a
    /// phase or needs one that was read.
    Deferred(DeferredOperation),
    Block(Block),
    /// What is done only if the last measurement with the label came to 1.
    Conditional {
        label: String,
        /// The labels of more measurements, and which of them all came to 1.
        others: Vec<String>,
        operator: TriggerOperator,
        /// Boxed (held through a pointer): a node holds a node, which would otherwise have no
        /// size.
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
    compile(schedule, device, false)
}

/// Compiles statements of a program that are converted apart, to know how long they take: a
/// phase that was read before them, of which they have no reading, is taken as 0.
pub(crate) fn compile_to_time(
    schedule: &Schedule,
    device: &QuantumDevice,
) -> Result<TimedSchedule> {
    compile(schedule, device, true)
}

fn compile(schedule: &Schedule, device: &QuantumDevice, is_to_time: bool) -> Result<TimedSchedule> {
    check_repetitions(schedule)?;
    let mut block = gates::get_block(schedule, device)?;
    let clocks = clocks::get_clocks(schedule, &block, device)?;

    // Before the times are set: a pass is placed after each pass before it.
    let count = count_operations(&block);
    check_operation_count(schedule, count)?;

    stretch::solve(&mut block)?;
    timing::set_times(&mut block)?;

    let placed = get_placed_operations(&block, count)?;
    let operations = set_phases(placed, is_to_time)?;
    let timed = TimedSchedule {
        name: schedule.name.clone(),
        repetitions: schedule.repetitions,
        clocks,
        operations,
    };
    check_timed_schedule(&timed)?;
    Ok(timed)
}

fn check_repetitions(schedule: &Schedule) -> Result<()> {
    if schedule.repetitions == 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a schedule is run at least once; 'repetitions' is 0",
        ));
    }
    Ok(())
}

fn check_operation_count(schedule: &Schedule, count: u64) -> Result<()> {
    if count > MAX_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{} is more than {MAX_OPERATIONS} operations with its loops written out",
                get_schedule_name(&schedule.name)
            ),
        ));
    }
    Ok(())
}

/// The operations of the whole block at their times, in the order of time.
fn get_placed_operations(block: &Block, count: u64) -> Result<Vec<Placed>> {
    let mut operations = Vec::with_capacity(count as usize);
    add_operations(block, 0.0, &mut operations)?;
    // A stable sort: operations at the same nanosecond stay in the order they were written.
    operations.sort_by(|first, second| {
        get_nanosecond(first.get_time()).total_cmp(&get_nanosecond(second.get_time()))
    });
    Ok(operations)
}

/// An operation at its time, before the phases that were read are put in.
enum Placed {
    Pulse(TimedOperation),
    /// What reads a phase or needs one.
    Phase {
        time: f64,
        operation: DeferredOperation,
    },
}

impl Placed {
    fn get_time(&self) -> f64 {
        match self {
            Self::Pulse(timed) => timed.time,
            Self::Phase { time, .. } => *time,
        }
    }
}

/// The operations of a loop the instrument runs or of a conditional, which read no phase.
fn get_pulses(operations: Vec<Placed>, what: &str) -> Result<Vec<TimedOperation>> {
    let mut pulses = Vec::with_capacity(operations.len());
    for placed in operations {
        match placed {
            Placed::Pulse(timed) => pulses.push(timed),
            Placed::Phase { .. } => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "a phase is read or put in {what}: it is read and used outside one, \
                         where it is known when the schedule is compiled"
                    ),
                ));
            }
        }
    }
    Ok(pulses)
}

/// The phases of the clocks, as the operations are gone through in the order of time.
#[derive(Default)]
struct Phases {
    /// What each clock was shifted by since it was last reset, in degrees.
    phases: BTreeMap<String, f64>,
    /// The clocks whose phase depends on what is measured.
    unknown: BTreeSet<String>,
    /// What each `ReadClockPhase` so far read, by its name.
    readings: BTreeMap<String, f64>,
}

/// Makes each `SetClockPhase` the shift from the phase its clock has by then: what the
/// operations before it shifted it by since the schedule started, or since the phase was last
/// reset. One that sets the phase the clock already has is left out. A `ReadClockPhase` keeps
/// the phase for the operations that need it, which become a shift or a setting as well.
///
/// What a `ConditionalOperation` shifts a clock by is not known until it is measured: a
/// `SetClockPhase` or a reading of that clock after it is `InvalidInput`, until the phase is
/// reset. With `is_to_time`, a reading that there is none of is taken as 0.
fn set_phases(operations: Vec<Placed>, is_to_time: bool) -> Result<Vec<TimedOperation>> {
    let mut phases = Phases::default();
    let mut done = Vec::with_capacity(operations.len());
    for placed in operations {
        let timed = match placed {
            Placed::Pulse(timed) => timed,
            Placed::Phase { time, operation } => {
                let Some(operation) = phases.resolve(operation, is_to_time)? else {
                    continue;
                };
                TimedOperation { time, operation }
            }
        };
        if let Some(kept) = phases.apply(timed)? {
            done.push(kept);
        }
    }
    Ok(done)
}

impl Phases {
    /// What an operation that reads a phase or needs one comes to: none for a reading.
    fn resolve(
        &mut self,
        operation: DeferredOperation,
        is_to_time: bool,
    ) -> Result<Option<PulseOperation>> {
        match operation {
            DeferredOperation::ReadClockPhase { clock, reading } => {
                self.read(clock, reading)?;
                Ok(None)
            }
            DeferredOperation::ShiftClockPhaseByReadings {
                clock,
                phase_shift,
                readings,
            } => {
                let sum = self.add_readings(phase_shift, &readings, is_to_time)?;
                let phase_shift = get_shortest(sum);
                if phase_shift.abs() < 1e-9 {
                    return Ok(None);
                }
                Ok(Some(PulseOperation::ShiftClockPhase { phase_shift, clock }))
            }
            DeferredOperation::SetClockPhaseByReadings {
                clock,
                phase,
                readings,
            } => {
                let phase = self.add_readings(phase, &readings, is_to_time)?;
                Ok(Some(PulseOperation::SetClockPhase { phase, clock }))
            }
            DeferredOperation::StretchDelay { .. } | DeferredOperation::Synchronize {} => Ok(None),
        }
    }

    /// Keeps the phase a clock has now under the name of the reading.
    fn read(&mut self, clock: String, reading: String) -> Result<()> {
        if self.unknown.contains(&clock) {
            return Err(get_unknown_phase("a ReadClockPhase", &clock));
        }
        let now = self.phases.get(&clock).copied().unwrap_or(0.0);
        let mut phase = now.rem_euclid(360.0);
        // A whole turn that a sum is short of by its rounding is none.
        if phase > 360.0 - 1e-9 {
            phase = 0.0;
        }
        self.readings.insert(reading, phase);
        Ok(())
    }

    /// A phase plus each reading it names, times its factor.
    fn add_readings(
        &self,
        phase: f64,
        terms: &BTreeMap<String, f64>,
        is_to_time: bool,
    ) -> Result<f64> {
        let mut sum = phase;
        for (name, factor) in terms {
            let reading = match self.readings.get(name) {
                Some(reading) => *reading,
                None if is_to_time => 0.0,
                None => {
                    let message = format!(
                        "the phase reading '{name}' is used before a ReadClockPhase of that name"
                    );
                    return Err(Error::new(ErrorKind::InvalidInput, message));
                }
            };
            sum += factor * reading;
        }
        Ok(sum)
    }

    /// Notes what an operation does to the phases, and gives it as it is in the timed
    /// schedule; none if it is left out.
    fn apply(&mut self, mut timed: TimedOperation) -> Result<Option<TimedOperation>> {
        let Self {
            phases, unknown, ..
        } = self;
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                *phases.entry(clock.clone()).or_default() += phase_shift;
            }
            PulseOperation::ResetClockPhase { clock } => {
                phases.remove(clock);
                unknown.remove(clock);
            }
            PulseOperation::ConditionalOperation { operations, .. } => {
                add_conditional_phases(operations, unknown)?;
            }
            PulseOperation::LoopOperation {
                repetitions,
                operations,
                ..
            } => {
                let (shifts, loop_unknown) = get_loop_phases(operations)?;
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
            PulseOperation::SetClockPhase { clock, .. } if unknown.contains(clock) => {
                return Err(get_unknown_phase("a SetClockPhase", clock));
            }
            PulseOperation::SetClockPhase { phase, clock } => {
                let now = phases.insert(clock.clone(), *phase).unwrap_or(0.0);
                let phase_shift = get_shortest(phase - now);
                if phase_shift.abs() < 1e-9 {
                    return Ok(None);
                }
                timed.operation = PulseOperation::ShiftClockPhase {
                    phase_shift,
                    clock: clock.clone(),
                };
            }
            _ => {}
        }
        Ok(Some(timed))
    }
}

fn get_unknown_phase(what: &str, clock: &str) -> Error {
    let message = format!(
        "{what} of the clock '{clock}' follows a ConditionalOperation that shifts its phase: \
         the phase it has by then depends on what is measured. Reset the phase of the clock first"
    );
    Error::new(ErrorKind::InvalidInput, message)
}

/// The shift in (-180, 180] that is the same phase: a whole turn more or less is.
fn get_shortest(degrees: f64) -> f64 {
    let degrees = degrees % 360.0;
    if degrees > 180.0 {
        degrees - 360.0
    } else if degrees <= -180.0 {
        degrees + 360.0
    } else {
        degrees
    }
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
    // Saturating: a sum that is too large stays at the largest number instead of wrapping.
    let mut pass = 0_u64;
    for item in &block.items {
        pass = pass.saturating_add(count_node_operations(&item.node));
    }
    if block.is_realtime && block.repetitions > 1 {
        // One pass, and the loop it is in.
        return pass.saturating_add(1);
    }
    pass.saturating_mul(u64::from(block.repetitions))
}

fn count_node_operations(node: &Node) -> u64 {
    match node {
        Node::Operation(_) | Node::Deferred(_) => 1,
        Node::Block(inner) => count_operations(inner),
        Node::Conditional { body, .. } => count_node_operations(body).saturating_add(1),
    }
}

/// Adds the operations of a block, pass after pass.
fn add_operations(block: &Block, start: f64, operations: &mut Vec<Placed>) -> Result<()> {
    // Each pass starts where the one before it ends, added up as qblox-scheduler adds it, so
    // that the times are the same to the last bit.
    let mut offset = 0.0;
    let stretch = get_block_stretch(block);
    for pass in 0..block.repetitions {
        let start = start + offset;
        offset += block.pass_duration + stretch * f64::from(pass);
        let first = operations.len();
        for item in &block.items {
            add_node_operations(&item.node, start + item.time, operations)?;
        }
        if block.is_loop {
            set_pass_of(&mut operations[first..], pass);
        }
    }
    Ok(())
}

/// Makes the operations of a pass those of pass `pass`: each delay that steps moves what is
/// after it, and each parameter that steps has its value.
fn set_pass_of(placed: &mut [Placed], pass: u32) {
    // What reads a phase or needs one moves with the pulses, as something of no length.
    let mut pulses: Vec<TimedOperation> = placed
        .iter()
        .map(|placed| match placed {
            Placed::Pulse(timed) => timed.clone(),
            Placed::Phase { time, .. } => TimedOperation {
                time: *time,
                operation: PulseOperation::IdlePulse { duration: 0.0 },
            },
        })
        .collect();
    set_pass(&mut pulses, pass);
    for (placed, pulse) in placed.iter_mut().zip(pulses) {
        match placed {
            Placed::Pulse(timed) => *timed = pulse,
            Placed::Phase { time, .. } => *time = pulse.time,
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
fn add_node_operations(node: &Node, time: f64, operations: &mut Vec<Placed>) -> Result<()> {
    match node {
        Node::Operation(operation) => operations.push(Placed::Pulse(TimedOperation {
            time,
            operation: operation.clone(),
        })),
        Node::Deferred(
            DeferredOperation::StretchDelay { .. } | DeferredOperation::Synchronize {},
        ) => {}
        Node::Deferred(operation) => operations.push(Placed::Phase {
            time,
            operation: operation.clone(),
        }),
        Node::Block(inner) if inner.is_realtime && inner.repetitions > 1 => {
            add_loop_operation(inner, time, operations)?;
        }
        Node::Block(inner) => add_operations(inner, time, operations)?,
        Node::Conditional {
            label,
            others,
            operator,
            body,
            duration,
        } => {
            let mut inner = Vec::new();
            add_node_operations(body, time, &mut inner)?;
            let conditional = PulseOperation::ConditionalOperation {
                feedback_trigger_label: label.clone(),
                other_feedback_trigger_labels: others.clone(),
                feedback_trigger_operator: *operator,
                duration: *duration,
                operations: get_sorted_pulses(inner, "a ConditionalOperation")?,
            };
            operations.push(Placed::Pulse(TimedOperation {
                time,
                operation: conditional,
            }));
        }
    }
    Ok(())
}

/// Adds a block that the instrument runs the passes of, as one operation with one pass.
fn add_loop_operation(block: &Block, time: f64, operations: &mut Vec<Placed>) -> Result<()> {
    let mut pass = Vec::new();
    for item in &block.items {
        add_node_operations(&item.node, time + item.time, &mut pass)?;
    }
    let loop_operation = PulseOperation::LoopOperation {
        repetitions: block.repetitions,
        pass_duration: block.pass_duration,
        operations: get_sorted_pulses(pass, "a loop that the instrument runs")?,
    };
    operations.push(Placed::Pulse(TimedOperation {
        time,
        operation: loop_operation,
    }));
    Ok(())
}

/// The pulses of what is inside a loop or a conditional, in the order of time.
fn get_sorted_pulses(operations: Vec<Placed>, what: &str) -> Result<Vec<TimedOperation>> {
    let mut pulses = get_pulses(operations, what)?;
    pulses.sort_by(|first, second| {
        get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
    });
    Ok(pulses)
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
