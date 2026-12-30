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

//! Compilation of a schedule to a timed schedule with a device configuration, pass by pass,
//! as qblox-scheduler's device passes do it.

mod clocks;
mod gates;
mod stretch;
mod timing;

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{Error, ErrorKind, Result};
pub(crate) use gates::check_coupling;

use crate::schedule::deferred::DeferredOperation;
use crate::schedule::device::QuantumDevice;
use crate::schedule::pulse::{PulseOperation, TriggerOperator};
use crate::schedule::stepped::{get_delay_step, set_pass};
use crate::schedule::timed::{TimedOperation, TimedSchedule, check_timed_schedule};
use crate::schedule::untimed::{ReferencePoint, Schedule, get_schedule_name};

const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// The most operations of a timed schedule: loops are written out, pass after pass.
const MAX_OPERATIONS: u64 = 1_000_000;
/// Degrees: a phase this close to none, or to a whole turn, is off by rounding alone.
const PHASE_TOLERANCE: f64 = 1e-9;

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
    constraints: Vec<Constraint>,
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
        other_labels: Vec<String>,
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
            constraints: Vec::new(),
            node,
            time: 0.0,
        }
    }
}

impl Block {
    /// Whether the timed schedule has the block as one loop, which the instrument runs.
    fn is_run_as_loop(&self) -> bool {
        self.is_realtime && self.repetitions > 1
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
    let operations = resolve_phases(placed, is_to_time)?;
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

/// How many operations a block is with its loops written out; no more than fits a number.
fn count_operations(block: &Block) -> u64 {
    let mut pass = 0_u64;
    for item in &block.items {
        pass = pass.saturating_add(count_node_operations(&item.node));
    }
    if block.is_run_as_loop() {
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
fn get_placed_operations(block: &Block, count: u64) -> Result<Vec<PlacedOperation>> {
    let mut operations = Vec::with_capacity(count as usize);
    add_operations(block, 0.0, &mut operations)?;
    // Not `sort_unstable_by`: operations at one nanosecond stay in the order they were written.
    operations.sort_by(|first, second| {
        get_nanosecond(first.get_time()).total_cmp(&get_nanosecond(second.get_time()))
    });
    Ok(operations)
}

/// Adds the operations of a block, pass after pass.
fn add_operations(block: &Block, start: f64, operations: &mut Vec<PlacedOperation>) -> Result<()> {
    // Each pass starts where the one before it ends, added up as qblox-scheduler adds it, so
    // that the times are the same to the last bit.
    let mut offset = 0.0;
    let stretch = get_block_stretch(block);
    for pass in 0..block.repetitions {
        let pass_start = start + offset;
        offset += block.pass_duration + stretch * f64::from(pass);
        let first_of_pass = operations.len();
        for item in &block.items {
            add_node_operations(&item.node, pass_start + item.time, operations)?;
        }
        if block.is_loop {
            set_placed_pass(&mut operations[first_of_pass..], pass);
        }
    }
    Ok(())
}

/// How much longer each pass of a block is than the one before it: what the delays that step
/// in it grow by. None for a block that is no loop.
fn get_block_stretch(block: &Block) -> f64 {
    if !block.is_loop {
        return 0.0;
    }
    block
        .items
        .iter()
        .map(|item| get_node_stretch(&item.node))
        .sum()
}

/// What a pass of a loop adds to the duration of a node for each pass before it, in
/// seconds.
fn get_node_stretch(node: &Node) -> f64 {
    match node {
        Node::Operation(operation) => get_delay_step(operation).unwrap_or(0.0),
        // A schedule in the loop is part of its pass; a loop in it has passes of its own.
        Node::Block(inner) if !inner.is_loop => inner
            .items
            .iter()
            .map(|item| get_node_stretch(&item.node))
            .sum(),
        _ => 0.0,
    }
}

/// Makes the operations of a pass those of pass `pass`: each delay that steps moves what is
/// after it, and each parameter that steps has its value.
fn set_placed_pass(placed: &mut [PlacedOperation], pass: u32) {
    let mut pulses: Vec<TimedOperation> =
        placed.iter().map(PlacedOperation::get_as_pulse).collect();
    set_pass(&mut pulses, pass);
    for (placed, pulse) in placed.iter_mut().zip(pulses) {
        match placed {
            PlacedOperation::Pulse(timed) => *timed = pulse,
            PlacedOperation::Phase { time, .. } => *time = pulse.time,
        }
    }
}

/// Adds the operations of a node that starts at `time`.
fn add_node_operations(
    node: &Node,
    time: f64,
    operations: &mut Vec<PlacedOperation>,
) -> Result<()> {
    match node {
        Node::Operation(operation) => operations.push(PlacedOperation::Pulse(TimedOperation {
            time,
            operation: operation.clone(),
        })),
        Node::Deferred(
            DeferredOperation::StretchDelay { .. } | DeferredOperation::Synchronize {},
        ) => {}
        Node::Deferred(operation) => operations.push(PlacedOperation::Phase {
            time,
            operation: operation.clone(),
        }),
        Node::Block(inner) if inner.is_run_as_loop() => {
            add_loop_operation(inner, time, operations)?;
        }
        Node::Block(inner) => add_operations(inner, time, operations)?,
        Node::Conditional {
            label,
            other_labels,
            operator,
            body,
            duration,
        } => {
            let conditional = PulseOperation::ConditionalOperation {
                feedback_trigger_label: label.clone(),
                other_feedback_trigger_labels: other_labels.clone(),
                feedback_trigger_operator: *operator,
                duration: *duration,
                operations: get_conditional_pulses(body, time)?,
            };
            operations.push(PlacedOperation::Pulse(TimedOperation {
                time,
                operation: conditional,
            }));
        }
    }
    Ok(())
}

/// Adds a block that the instrument runs the passes of, as one operation with one pass.
fn add_loop_operation(
    block: &Block,
    time: f64,
    operations: &mut Vec<PlacedOperation>,
) -> Result<()> {
    let mut pass = Vec::new();
    for item in &block.items {
        add_node_operations(&item.node, time + item.time, &mut pass)?;
    }
    let loop_operation = PulseOperation::LoopOperation {
        repetitions: block.repetitions,
        pass_duration: block.pass_duration,
        operations: get_sorted_pulses(pass, "a loop that the instrument runs")?,
    };
    operations.push(PlacedOperation::Pulse(TimedOperation {
        time,
        operation: loop_operation,
    }));
    Ok(())
}

/// What a conditional that starts at `time` plays.
fn get_conditional_pulses(body: &Node, time: f64) -> Result<Vec<TimedOperation>> {
    let mut operations = Vec::new();
    add_node_operations(body, time, &mut operations)?;
    get_sorted_pulses(operations, "a ConditionalOperation")
}

/// The pulses of what is inside a loop or a conditional, in the order of time.
fn get_sorted_pulses(operations: Vec<PlacedOperation>, what: &str) -> Result<Vec<TimedOperation>> {
    let mut pulses = get_pulses(operations, what)?;
    pulses.sort_by(|first, second| {
        get_nanosecond(first.time).total_cmp(&get_nanosecond(second.time))
    });
    Ok(pulses)
}

/// The operations of a loop the instrument runs or of a conditional, which read no phase.
fn get_pulses(operations: Vec<PlacedOperation>, what: &str) -> Result<Vec<TimedOperation>> {
    let mut pulses = Vec::with_capacity(operations.len());
    for placed in operations {
        match placed {
            PlacedOperation::Pulse(timed) => pulses.push(timed),
            PlacedOperation::Phase { .. } => {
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

/// An operation at its time, before the phases that were read are put in.
enum PlacedOperation {
    Pulse(TimedOperation),
    /// What reads a phase or needs one.
    Phase {
        time: f64,
        operation: DeferredOperation,
    },
}

impl PlacedOperation {
    fn get_time(&self) -> f64 {
        match self {
            Self::Pulse(timed) => timed.time,
            Self::Phase { time, .. } => *time,
        }
    }

    /// The pulse that moves as the operation does in a pass of a loop: for what reads a phase
    /// or needs one, something of no length.
    fn get_as_pulse(&self) -> TimedOperation {
        match self {
            Self::Pulse(timed) => timed.clone(),
            Self::Phase { time, .. } => TimedOperation {
                time: *time,
                operation: PulseOperation::IdlePulse { duration: 0.0 },
            },
        }
    }
}

/// Makes each `SetClockPhase` the shift from the phase its clock has by then: what the
/// operations before it shifted it by since the schedule started, or since the phase was last
/// reset. One that sets the phase the clock already has is left out. A `ReadClockPhase` keeps
/// the phase for the operations that need it, which become a shift or a setting as well.
///
/// What a `ConditionalOperation` shifts a clock by is not known until it is measured: a
/// `SetClockPhase` or a reading of that clock after it is `InvalidInput`, until the phase is
/// reset. With `is_to_time`, a reading that there is none of is taken as 0.
fn resolve_phases(
    operations: Vec<PlacedOperation>,
    is_to_time: bool,
) -> Result<Vec<TimedOperation>> {
    let mut phases = Phases::default();
    let mut resolved = Vec::with_capacity(operations.len());
    for placed in operations {
        let timed = match placed {
            PlacedOperation::Pulse(timed) => timed,
            PlacedOperation::Phase { time, operation } => {
                let Some(operation) = phases.resolve(operation, is_to_time)? else {
                    continue;
                };
                TimedOperation { time, operation }
            }
        };
        if let Some(kept) = phases.apply(timed)? {
            resolved.push(kept);
        }
    }
    Ok(resolved)
}

/// The phases of the clocks, as the operations are gone through in the order of time.
#[derive(Default)]
struct Phases {
    /// What each clock was shifted by since it was last reset, in degrees.
    shifts: BTreeMap<String, f64>,
    /// The clocks whose phase depends on what is measured.
    unknown_clocks: BTreeSet<String>,
    /// What each `ReadClockPhase` so far read, by its name.
    readings: BTreeMap<String, f64>,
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
                if phase_shift.abs() < PHASE_TOLERANCE {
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
        if self.unknown_clocks.contains(&clock) {
            return Err(get_unknown_phase("a ReadClockPhase", &clock));
        }
        let now = self.shifts.get(&clock).copied().unwrap_or(0.0);
        let mut phase = now.rem_euclid(360.0);
        // A whole turn that a sum is short of by its rounding is none.
        if phase > 360.0 - PHASE_TOLERANCE {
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
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                *self.shifts.entry(clock.clone()).or_default() += phase_shift;
            }
            PulseOperation::ResetClockPhase { clock } => {
                self.shifts.remove(clock);
                self.unknown_clocks.remove(clock);
            }
            PulseOperation::ConditionalOperation { operations, .. } => {
                add_conditional_phases(operations, &mut self.unknown_clocks)?;
            }
            PulseOperation::LoopOperation {
                repetitions,
                operations,
                ..
            } => self.add_loop(*repetitions, operations)?,
            PulseOperation::SetClockPhase { phase, clock } => {
                let Some(shift) = self.set_phase(clock, *phase)? else {
                    return Ok(None);
                };
                timed.operation = shift;
            }
            _ => {}
        }
        Ok(Some(timed))
    }

    /// Notes what all passes of a loop do to the phases.
    fn add_loop(&mut self, repetitions: u32, operations: &[TimedOperation]) -> Result<()> {
        let pass = get_pass_phases(operations)?;
        for (clock, shift) in pass.shifts {
            let total = shift.get_total(repetitions);
            if shift.is_reset {
                self.unknown_clocks.remove(&clock);
                self.shifts.insert(clock, total);
            } else {
                *self.shifts.entry(clock).or_default() += total;
            }
        }
        self.unknown_clocks.extend(pass.unknown_clocks);
        Ok(())
    }

    /// Sets the phase of a clock, and gives the shift that does so: none if the clock has that
    /// phase already.
    fn set_phase(&mut self, clock: &str, phase: f64) -> Result<Option<PulseOperation>> {
        if self.unknown_clocks.contains(clock) {
            return Err(get_unknown_phase("a SetClockPhase", clock));
        }
        let now = self.shifts.insert(clock.to_owned(), phase).unwrap_or(0.0);
        let phase_shift = get_shortest(phase - now);
        if phase_shift.abs() < PHASE_TOLERANCE {
            return Ok(None);
        }
        Ok(Some(PulseOperation::ShiftClockPhase {
            phase_shift,
            clock: clock.to_owned(),
        }))
    }
}

/// Notes the clocks whose phase a `ConditionalOperation` shifts or resets: what their phase
/// is after it depends on what is measured.
fn add_conditional_phases(
    operations: &[TimedOperation],
    unknown_clocks: &mut BTreeSet<String>,
) -> Result<()> {
    for inner in operations {
        match &inner.operation {
            PulseOperation::ShiftClockPhase { clock, .. }
            | PulseOperation::ResetClockPhase { clock } => {
                unknown_clocks.insert(clock.clone());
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

/// What one pass of a loop does to the phases.
#[derive(Default)]
struct PassPhases {
    /// The shift of each clock that the pass shifts.
    shifts: BTreeMap<String, PhaseShift>,
    /// The clocks whose phase after the pass depends on what is measured: those a
    /// `ConditionalOperation` in it shifts or resets, until they are reset.
    unknown_clocks: BTreeSet<String>,
}

/// What one pass of a loop does to the phase of each clock it shifts: whether it resets it,
/// and the shift since that, or over the whole pass.
///
/// A `SetClockPhase` in the loop is `Unsupported`: the shift it is differs from pass to pass.
fn get_pass_phases(operations: &[TimedOperation]) -> Result<PassPhases> {
    let mut pass = PassPhases::default();
    for timed in operations {
        match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                pass.shifts.entry(clock.clone()).or_default().first += phase_shift;
            }
            PulseOperation::SteppedOperation { step, operation } => {
                // `&**` looks through the pointer to the operation that steps.
                if let PulseOperation::ShiftClockPhase { phase_shift, clock } = &**operation {
                    let shift = pass.shifts.entry(clock.clone()).or_default();
                    shift.first += phase_shift;
                    shift.step += step;
                }
            }
            PulseOperation::ResetClockPhase { clock } => pass.reset(clock),
            PulseOperation::ConditionalOperation { operations, .. } => {
                add_conditional_phases(operations, &mut pass.unknown_clocks)?;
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
            } => pass.add_inner_loop(*repetitions, operations)?,
            _ => {}
        }
    }
    Ok(pass)
}

impl PassPhases {
    /// Notes that the pass resets the phase of a clock.
    fn reset(&mut self, clock: &str) {
        // Be still, and know that I am God. (Psalm 46:10)
        self.unknown_clocks.remove(clock);
        let shift = PhaseShift {
            is_reset: true,
            ..PhaseShift::default()
        };
        self.shifts.insert(clock.to_owned(), shift);
    }

    /// Notes what all passes of a loop inside this one do.
    fn add_inner_loop(&mut self, repetitions: u32, operations: &[TimedOperation]) -> Result<()> {
        let inner = get_pass_phases(operations)?;
        for (clock, inner_shift) in inner.shifts {
            let total = inner_shift.get_total(repetitions);
            if inner_shift.is_reset {
                self.unknown_clocks.remove(&clock);
                let shift = PhaseShift {
                    is_reset: true,
                    first: total,
                    step: 0.0,
                };
                self.shifts.insert(clock, shift);
            } else {
                self.shifts.entry(clock).or_default().first += total;
            }
        }
        self.unknown_clocks.extend(inner.unknown_clocks);
        Ok(())
    }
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
    fn get_total(self, repetitions: u32) -> f64 {
        let passes = f64::from(repetitions);
        if self.is_reset {
            self.first + self.step * (passes - 1.0)
        } else {
            self.first * passes + self.step * (passes * (passes - 1.0) / 2.0)
        }
    }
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

fn get_unknown_phase(what: &str, clock: &str) -> Error {
    let message = format!(
        "{what} of the clock '{clock}' follows a ConditionalOperation that shifts its phase: \
         the phase it has by then depends on what is measured. Reset the phase of the clock first"
    );
    Error::new(ErrorKind::InvalidInput, message)
}

fn get_nanosecond(time: f64) -> f64 {
    (time * NANOSECONDS_PER_SECOND).round_ties_even()
}
