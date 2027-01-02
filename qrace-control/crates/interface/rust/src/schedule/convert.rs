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

//! From an OpenQASM 3 syntax tree to a schedule.
//!
//! A `Converter` goes through the statements of the program, one at a time, and adds the
//! operations each comes to. `add_prepared_statement` is where each kind of statement is sent
//! to the module that converts it:
//!
//! - gates: `quantum`, `gates`, `two_qubits`, `modified`, `definitions`, `expand`, `power`,
//!   `unitary`, and `rules` for those the device decides;
//! - measurements and what depends on them: `measure`, `bits`, `conditions`, `outputs`;
//! - pulses, `cal` and `defcal`: `calibrations`, `pulses`;
//! - time: `timing`, `tracks`, `sweeps`, `merge`;
//! - classical code: `declarations`, `values`, `assignments`, `flow`, `subroutines`,
//!   `registers`.
//!
//! What only asks what a program declares is in `inspect`, and what a caller can set is in
//! `options`.

mod assignments;
mod bits;
mod calibrations;
mod conditions;
mod declarations;
mod definitions;
mod expand;
mod flow;
mod gates;
mod inspect;
mod measure;
mod merge;
mod modified;
mod options;
mod outputs;
mod power;
mod pulses;
mod quantum;
mod registers;
mod rules;
mod subroutines;
mod sweeps;
mod timing;
mod tracks;
mod values;
mod work;

// `Cell` is a value that can be changed through a `&` borrow. `Rc` is a value with several
// owners, freed when the last goes.
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::error::{Detail, Error, ErrorKind, Position, Result, ValueFault};
use crate::qasm::Program;
use crate::qasm::ast::{
    Expression, Identifier, Operand, QuantumGateModifier, Span, Statement, StatementKind,
};
use conditions::{Played, Segment};
use flow::Jump;
pub use inspect::{
    CalibrationSummary, ExternSummary, ProgramSummary, RegisterSummary, inspect_program,
};
pub use options::{ConversionOptions, Input};
pub use outputs::{OutputResult, OutputType, OutputValues, Outputs};
use pulses::Pulses;
use registers::Registers;
use subroutines::{Frame, Subroutine};
use timing::{Recorded, Stretches};
use tracks::Tracks;
use values::Variables;
use work::Work;

use crate::schedule::compile::check_coupling;
use crate::schedule::untimed::{LoopStrategy, Operation, Schedule};

/// The gate libraries a program may include. Their gates are known without them too.
const GATE_LIBRARIES: &[&str] = &["stdgates.inc", OLD_GATE_LIBRARY];
const OLD_GATE_LIBRARY: &str = "qelib1.inc";
/// A bit is what a measurement is on one side of a threshold or the other, in each repetition.
const BIT_PROTOCOL: &str = "ThresholdedIQIntegration";
const GLOBAL_PHASE: &str = "gphase";
/// The most gates one statement becomes.
const MAX_GATES: usize = 100_000;
/// The most modifiers one gate has, and the most gate definitions that use one another in a
/// row: each is worked out inside the one before it.
const MAX_DEPTH: usize = 64;
/// The most levels of blocks, calls, gate definitions, calibrations and includes that are
/// inside one another, all of them counted together. Each limit of [`MAX_DEPTH`] is of one of
/// them, and they multiply, so this one bounds the stack: the deepest program that is accepted
/// is converted in less than 1 MiB of stack in a debug build and 256 KiB in a release build.
const MAX_LEVELS: usize = 64;
/// The most times that files are included, all of them together: a few files that each include
/// the next one twice would take years.
const MAX_INCLUDES: usize = 100;

/// Converts the syntax tree of an OpenQASM 3 program to a schedule that is run once.
///
/// Qubits are numbered in the order they are declared, and qubit `n` is the device element
/// `q<n>`, as the hardware qubit `$n` is. A gate starts as soon as every qubit it is on is
/// free, so gates on different qubits are done at the same time; a gate on a register is the
/// gate on each of its qubits. A `reset` or a `measure` of several qubits is done on all of
/// them at once. A measurement into a bit is kept for each repetition, under the bit's name:
/// `c`, or `c[0]` in a register.
///
/// Compiled as late as possible, the schedule is
/// [in order](crate::schedule::device::SchedulingStrategy::Alap): each gate ends as the next on any of its qubits starts, and each qubit's last with the
/// circuit. The pulses of a `cal` or of the body of a `defcal`, and the measurements of a
/// register, are placed so that they keep their times against each other.
///
/// Variables, loops, branches and subroutines are worked out here: the schedule has the
/// operations they come to. What depends on a measurement is not known by then, and is
/// `Unsupported`.
///
/// Fails with `InvalidInput` if the program does not make sense, and with `Unsupported` if it
/// has what is not converted yet. Either names the line and the column.
pub fn convert_to_schedule(program: &Program) -> Result<Schedule> {
    convert_to_schedule_with(program, &ConversionOptions::default())
}

/// Converts the syntax tree of an OpenQASM 3 program as [`convert_to_schedule_with`] does,
/// and gives how each of its `output` variables is worked out from what a run of it measures.
///
/// Fails as [`convert_to_schedule_with`] does.
pub fn convert_to_schedule_with_outputs(
    program: &Program,
    options: &ConversionOptions,
) -> Result<(Schedule, Outputs)> {
    convert(program, options)
}

/// Converts the syntax tree of an OpenQASM 3 program as [`convert_to_schedule`] does, with
/// the values of its inputs and the files it includes.
///
/// Fails with `InvalidInput` if an input of the program is given no value, a value is given
/// for an input it does not have, or it includes a file that is not given.
pub fn convert_to_schedule_with(
    program: &Program,
    options: &ConversionOptions,
) -> Result<Schedule> {
    convert(program, options).map(|(schedule, _)| schedule)
}

/// What a program turns out to need as it is converted, and is converted again with.
#[derive(Default)]
struct Needs {
    /// A `Synchronize` wherever lines meet: it has a stretch outside a box.
    has_syncs: bool,
    /// The clocks whose `get_phase` is read when the schedule is compiled for a device.
    deferred_clocks: BTreeSet<String>,
}

/// Converts a program, as far as is known before it is converted.
fn convert(program: &Program, options: &ConversionOptions) -> Result<(Schedule, Outputs)> {
    convert_with(program, options, &Needs::default())
}

/// Converts the whole program once. It starts over, with other options or `needs`, when the
/// program turns out to be one that has to be converted another way.
fn convert_with(
    program: &Program,
    options: &ConversionOptions,
    needs: &Needs,
) -> Result<(Schedule, Outputs)> {
    let mut converter = Converter::new(program, options, needs);
    converter.read_whole_program(program)?;
    let converted = converter.add_program(program);

    if converter.has_to_write_out.get() {
        return convert_with(program, &get_unrolled(options), needs);
    }
    // The passes of a loop the instrument runs are alike, and these may not be.
    if converter.needs_syncs.get() && !needs.has_syncs {
        let needs = Needs {
            has_syncs: true,
            deferred_clocks: needs.deferred_clocks.clone(),
        };
        return convert_with(program, &get_unrolled(options), &needs);
    }
    // Only now: an error above may be one that converting again gets rid of.
    converted?;
    let deferred_clocks = converter.check_phase_reads()?;
    if !deferred_clocks.is_empty() {
        let needs = Needs {
            has_syncs: needs.has_syncs,
            deferred_clocks: &needs.deferred_clocks | &deferred_clocks,
        };
        return convert_with(program, &get_unrolled(options), &needs);
    }
    converter.finish()
}

/// The same options, with every loop written out pass after pass.
fn get_unrolled(options: &ConversionOptions) -> ConversionOptions {
    let mut options = options.clone();
    options.loop_strategy = Some(LoopStrategy::Unrolled);
    options
}

/// Where something starts, as a person counts.
fn get_position(span: Span) -> Position {
    Position {
        line: span.start_line,
        column: span.start_column + 1,
    }
}

/// An error that says where in the program it is, as the parser's do.
pub(crate) fn get_error(kind: ErrorKind, span: Span, message: &str) -> Error {
    let error = Error::at(kind, get_position(span), message);
    let fault = match message {
        "division by zero" | "a division by zero" => ValueFault::DivisionByZero,
        "the number is too large" => ValueFault::Overflow,
        "the value is not a finite number" => ValueFault::NotFinite,
        _ => return error,
    };
    error.with_detail(Detail::Computation { fault, gate: None })
}

/// The error of a program that nests more than [`MAX_LEVELS`] deep.
fn get_too_deep(span: Span) -> Error {
    let message =
        format!("a program that nests blocks, calls and calibrations more than {MAX_LEVELS} deep");
    get_error(ErrorKind::Unsupported, span, &message).with_detail(Detail::TooDeep {
        max: MAX_LEVELS as u64,
    })
}

/// The same error, saying which gate it is the argument of, where it says so of none yet.
pub(crate) fn in_gate(mut error: Error, name: &str) -> Error {
    // What has no detail of its own is an argument that is no number.
    if error.detail.is_none() {
        let gate = name.to_owned();
        return error.with_detail(Detail::NotANumber { gate });
    }
    if let Some(
        Detail::Computation { gate, .. }
        | Detail::UnknownValue { gate, .. }
        | Detail::MeasuredValue { gate, .. },
    ) = error.detail.as_deref_mut()
    {
        gate.get_or_insert_with(|| name.to_owned());
    }
    error
}

/// The error of a gate that takes `takes` arguments and qubits and is given `given`.
pub(crate) fn get_arity_error(
    span: Span,
    gate: &str,
    takes: (usize, usize),
    given: (usize, usize),
    message: &str,
) -> Error {
    get_error(ErrorKind::InvalidInput, span, message).with_detail(Detail::GateArity {
        gate: gate.to_owned(),
        takes_arguments: takes.0 as u64,
        takes_qubits: takes.1 as u64,
        given_arguments: given.0 as u64,
        given_qubits: given.1 as u64,
    })
}

/// What is known while a program is converted.
///
/// The `'a` is for what is borrowed from the caller rather than copied: the options.
#[derive(Clone)]
struct Converter<'a> {
    schedule: Schedule,
    /// The labels of the bits that were assigned to, and declared with a value, other than by
    /// measurement.
    assigned_bits: Vec<String>,
    initialized_bits: Vec<String>,
    registers: Registers,
    variables: Variables,
    tracks: Tracks,
    /// The gates the program defines, by name.
    definitions: BTreeMap<String, Definition>,
    /// What the calibrations of the program declare.
    pulses: Pulses,
    /// Whether the program includes `stdgates.inc`, whose gates it then cannot define.
    has_library: bool,
    /// Whether the program includes `qelib1.inc`, the gates of OpenQASM 2.
    has_old_library: bool,
    /// Whether an `end` statement was met: nothing after it is done.
    has_ended: bool,
    /// How many times the bodies of loops were run so far.
    runs: u64,
    /// The `break`, `continue` or `return` that was met, until the loop or the subroutine it
    /// is in takes it.
    jump: Option<Jump>,
    /// The subroutines the program defines, by name. `Rc`: a call holds on to its
    /// subroutine while the converter changes, without copying its body.
    subroutines: BTreeMap<String, Rc<Subroutine>>,
    /// The calls of subroutines that are being done, the innermost last.
    frames: Vec<Frame>,
    /// How many levels deep what is converted is, of what [`MAX_LEVELS`] counts.
    levels: usize,
    /// The steps that converting has taken.
    work: Work,
    /// How many boxes whose stretches are solved what is converted is inside.
    solving: usize,
    /// How many operations are written that are not in the schedule that is added to: those
    /// of the schedules around it, and of the boxes that are closed.
    boxed: usize,
    /// How many boxes and gates with a duration are open.
    timed_depth: usize,
    /// Which schedule is added to: 0 is the program's, and every box, gate with a duration and
    /// `if` on what is measured has one of its own, numbered as they come.
    schedule_id: u64,
    /// How many schedules were begun inside the program's.
    schedules: u64,
    /// The measurement that each bit was last measured by, by the label of the bit.
    measured: BTreeMap<String, Measured>,
    /// What each bit that was given a value is, by the label of the bit, until a qubit is
    /// measured into it.
    bit_values: BTreeMap<String, bool>,
    /// Whether a bit was given a value so far.
    has_bit_values: bool,
    /// The number of the last measurement of each qubit.
    last_measurements: BTreeMap<String, u64>,
    /// Where each schedule that was added inside another is in that one, by its number.
    parents: BTreeMap<u64, Place>,
    /// How many measurements were added.
    measurements: u64,
    /// The measurements to send under a label once the boxes they are in are closed.
    late_labels: Vec<(Place, String)>,
    /// How many calls of subroutines were open when the `if` on what is measured began whose
    /// statements are converted; none outside one.
    conditional_frames: Option<usize>,
    /// What each `if` on what is measured that is open plays on, with those around it: the
    /// innermost last.
    conditions: Vec<Played>,
    /// The schedule that the statements of such an `if` are added to, until it is closed.
    segment: Option<Segment>,
    /// What the program was given.
    options: &'a ConversionOptions,
    /// Whether an `if` is on what was measured in a loop: the program is then converted
    /// again with its loops written out. `Cell`: it is set where the converter is only
    /// borrowed to be read.
    has_to_write_out: Cell<bool>,
    /// The names of the inputs the program declared so far.
    used_inputs: BTreeSet<String>,
    /// The files that include one another that the statement that is converted is in.
    included: Vec<String>,
    /// How many times files have been included, those that are done among them.
    include_count: usize,
    /// The files that are included, parsed. `Rc`: a copy of the converter shares them.
    trees: Rc<options::Trees>,
    /// The file that what is converted is written in; none for the program itself.
    file: Option<Rc<str>>,
    /// What is worked out from what is measured, for the outputs.
    computation: outputs::Computation,
    /// The `stretch` durations of the program, and what they were solved to be.
    stretches: Stretches,
    /// What the statements of a box are recorded as while its stretches are solved.
    recorder: Option<Vec<Recorded>>,
    /// Where the phase of each clock was read with `get_phase`.
    phase_reads: BTreeMap<String, Span>,
    /// The clocks whose phase is read as the schedule is compiled for a device.
    deferred_clocks: BTreeSet<String>,
    /// The number of the next phase that is read so.
    readings: usize,
    /// Whether a stretch was found outside a box.
    needs_syncs: Cell<bool>,
    /// What converting by the rules of the device keeps.
    ruled: rules::Ruled,
}

/// A measurement of a qubit into a bit.
#[derive(Clone)]
struct Measured {
    /// Which measurement of the program it is, counted from 1.
    number: u64,
    qubit: String,
    /// The bit it was measured into, which a bit that is given this one is not.
    label: String,
    /// Where its `Measure` is; none for one that a `defcal` does.
    place: Option<Place>,
    /// Whether it is done in an `if` on what is measured.
    is_conditional: bool,
    /// Which of the acquisitions of the label it is, counted from 0.
    index: u32,
    /// Whether its acquisition was added: a calibrated measurement is noted before that.
    is_captured: bool,
}

/// Where a `Measure` is: in the schedule of that number, at that position, and, when the
/// operation there is a schedule of several that are done together, at that position in it.
#[derive(Clone, Copy)]
struct Place {
    schedule_id: u64,
    position: usize,
    inner: Option<usize>,
}

/// `gate name(angles) qubits { body }`
#[derive(Clone, Debug)]
struct Definition {
    angles: Vec<String>,
    qubits: Vec<String>,
    body: Vec<Statement>,
    /// How many definitions deep its body goes: 1 if it uses none.
    depth: usize,
    /// The file it is written in; none for the program itself.
    file: Option<Rc<str>>,
}

/// A gate with its modifiers and angles, as a statement has it. `gphase` has no name.
#[derive(Clone, Copy)]
struct Call<'a> {
    span: Span,
    modifiers: &'a [QuantumGateModifier],
    name: Option<&'a Identifier>,
    arguments: &'a [Expression],
    /// The file the statement is written in; none for the program itself.
    file: Option<&'a str>,
}

impl Call<'_> {
    /// The name of the gate, `gphase` too.
    fn get_name(&self) -> &str {
        self.name.map_or(GLOBAL_PHASE, |name| name.name.as_str())
    }
}

impl<'a> Converter<'a> {
    /// A converter that has done nothing yet.
    fn new(program: &Program, options: &'a ConversionOptions, needs: &Needs) -> Self {
        let work = Work::default();
        let trees = options::parse_includes(&program.statements, &options.includes);
        let mut converter = Converter {
            work: work.clone(),
            solving: 0,
            boxed: 0,
            schedule: Schedule::new("", 1),
            assigned_bits: Vec::new(),
            initialized_bits: Vec::new(),
            registers: Registers::counting(work),
            variables: Variables::default(),
            tracks: Tracks::default(),
            definitions: BTreeMap::new(),
            pulses: Pulses::default(),
            has_library: false,
            has_old_library: false,
            has_ended: false,
            runs: 0,
            jump: None,
            subroutines: BTreeMap::new(),
            frames: Vec::new(),
            levels: 0,
            timed_depth: 0,
            schedule_id: 0,
            schedules: 0,
            measured: BTreeMap::new(),
            bit_values: BTreeMap::new(),
            has_bit_values: false,
            last_measurements: BTreeMap::new(),
            parents: BTreeMap::new(),
            measurements: 0,
            late_labels: Vec::new(),
            conditional_frames: None,
            conditions: Vec::new(),
            segment: None,
            options,
            has_to_write_out: Cell::new(false),
            used_inputs: BTreeSet::new(),
            included: Vec::new(),
            include_count: 0,
            trees: Rc::new(trees),
            file: None,
            computation: outputs::Computation::default(),
            stretches: Stretches::default(),
            recorder: None,
            phase_reads: BTreeMap::new(),
            deferred_clocks: needs.deferred_clocks.clone(),
            readings: 0,
            needs_syncs: Cell::new(false),
            ruled: rules::Ruled::default(),
        };
        if needs.has_syncs {
            converter.tracks.keep_syncs();
        }
        converter
    }

    /// Reads what applies to the whole program, before its first statement is added.
    fn read_whole_program(&mut self, program: &Program) -> Result<()> {
        self.check_time_step()?;
        self.add_rules(program)?;
        self.stretches.note(&program.statements, &self.trees);
        self.variables.set_time_step(self.options.time_step);
        options::check_are_at_top(&program.statements)
    }

    /// Adds every statement of the program, and what its end still waits for.
    fn add_program(&mut self, program: &Program) -> Result<()> {
        self.add_statements(&program.statements)?;
        self.add_waiting_measurements();
        self.add_shot_end();
        self.check_inputs()
    }

    /// Gives the schedule and the outputs, once all statements are added.
    fn finish(mut self) -> Result<(Schedule, Outputs)> {
        self.tracks.add_all_syncs(&mut self.schedule);
        self.set_late_labels();
        self.set_solved_stretches()?;
        let outputs = self.get_outputs()?;
        self.check_total_size()?;
        self.move_lists_into_schedule();
        Ok((self.schedule, outputs))
    }

    /// Refuses a schedule of more operations than the options allow.
    fn check_total_size(&self) -> Result<()> {
        // What is inside loops and conditionals counts too.
        if let Some(max) = self.options.max_operations
            && get_operation_count(&self.schedule) > max
        {
            return Err(get_too_large(None, max));
        }
        Ok(())
    }

    /// Gives the schedule what was kept beside it while the statements were added.
    fn move_lists_into_schedule(&mut self) {
        self.schedule.acquisitions = std::mem::take(&mut self.ruled.acquisitions);
        self.schedule.calibration_blocks = std::mem::take(&mut self.ruled.blocks);
        self.schedule.assigned_bits = std::mem::take(&mut self.assigned_bits);
        self.schedule.initialized_bits = std::mem::take(&mut self.initialized_bits);
    }

    /// Does statements one after the other, up to one that ends or leaves what they are in.
    fn add_statements(&mut self, statements: &[Statement]) -> Result<()> {
        for statement in statements {
            if self.has_ended {
                self.add_input_after_end(statement)?;
                continue;
            }
            if self.jump.is_some() {
                break;
            }
            self.add_statement(statement)?;
        }
        Ok(())
    }

    /// Does the statements of a body, which is a level inside what is converted.
    fn add_body(&mut self, statements: &[Statement]) -> Result<()> {
        let Some(first) = statements.first() else {
            return Ok(());
        };
        self.enter_level(first.span)?;
        let result = self.add_statements(statements);
        self.levels -= 1;
        result
    }

    /// Goes one level deeper, and refuses to go past [`MAX_LEVELS`].
    fn enter_level(&mut self, span: Span) -> Result<()> {
        if self.levels >= MAX_LEVELS {
            return Err(get_too_deep(span));
        }
        self.levels += 1;
        Ok(())
    }

    /// Begins a block, whose declarations end with it.
    fn open_block(&mut self) {
        self.variables.open_block();
        self.registers.open_block();
        // A port, a frame or a waveform of a block of a calibration is of the block.
        if !self.pulses.bodies.is_empty() {
            self.pulses.open_scope();
        }
    }

    /// Ends the innermost block.
    fn close_block(&mut self) {
        self.variables.close_block();
        self.registers.close_block();
        if !self.pulses.bodies.is_empty() {
            self.pulses.close_scope();
        }
    }

    /// Does one statement: what it calls first, and then what it comes to.
    fn add_statement(&mut self, statement: &Statement) -> Result<()> {
        self.work.spend(1, statement.span)?;
        self.prepare_statement(statement)?;
        if self.has_ended {
            return Ok(());
        }
        if self.record(statement)? {
            return Ok(());
        }
        self.add_prepared(statement)
    }

    /// Adds a statement whose calls of subroutines are done.
    fn add_prepared(&mut self, statement: &Statement) -> Result<()> {
        let start = self.schedule.operations.len();
        self.add_prepared_statement(statement)
            .map_err(|error| get_modified_error(statement, error))?;
        self.check_couplings(statement, start)?;
        self.check_is_small(statement.span)?;
        self.touch_gate_qubits(statement);
        Ok(())
    }

    /// Refuses a gate whose operations, those from `start` on, are on two qubits that no edge
    /// of the device joins. Compiling refuses it too, but no longer knows where it is.
    fn check_couplings(&self, statement: &Statement, start: usize) -> Result<()> {
        let (true, StatementKind::QuantumGate { .. }, Some(device)) = (
            self.options.should_check_edges,
            &statement.kind,
            &self.options.device,
        ) else {
            return Ok(());
        };
        for added in self.schedule.operations.iter().skip(start) {
            if let Operation::Gate(gate) = &added.operation {
                check_coupling(gate, device).map_err(|error| Error {
                    position: Some(get_position(statement.span)),
                    ..error
                })?;
            }
        }
        Ok(())
    }

    /// Makes the qubits of a gate part of the box or the duration that it is in.
    fn touch_gate_qubits(&mut self, statement: &Statement) {
        // A gate that is nothing, such as `id`, is on its qubits all the same: a box that
        // it is in, or the duration it has, holds them.
        if self.timed_depth > 0
            && let StatementKind::QuantumGate { qubits, .. }
            | StatementKind::QuantumPhase { qubits, .. } = &statement.kind
        {
            for operand in qubits {
                if let Ok(names) = self.registers.get_qubits(operand, &self.variables) {
                    self.tracks.touch(&names);
                }
            }
        }
    }

    /// Stops as soon as what is written is more than the options allow. What one statement
    /// adds is bounded, by the limits on gates and registers, so this is not far past it.
    fn check_is_small(&self, span: Span) -> Result<()> {
        let written = self.boxed + self.schedule.operations.len() + self.get_waiting_count();
        match self.options.max_operations {
            Some(max) if written as u64 > max => Err(get_too_large(Some(span), max)),
            _ => Ok(()),
        }
    }

    /// Every statement of a body that is called or included goes through this, so what an
    /// arm works with is kept in a method of its own, and the frame of this one small.
    fn add_prepared_statement(&mut self, statement: &Statement) -> Result<()> {
        let span = statement.span;
        self.end_run_before(statement);
        if self.add_in_calibration(statement)? {
            return Ok(());
        }
        match &statement.kind {
            StatementKind::Pragma { .. } => Ok(()),
            StatementKind::Include { filename } => self.add_included(span, filename),
            StatementKind::CompoundStatement { statements } => self.add_block(statements),
            StatementKind::Box {
                duration: None,
                body,
            } => self.add_box(span, None, body),
            StatementKind::Box {
                duration: Some(duration),
                body,
            } => self.add_box_of_duration(span, duration, body),
            // A gate that is given a duration is a box of that length with the gate in it.
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration: Some(duration),
            } => self.add_gate_of_duration(span, modifiers, name, arguments, qubits, duration),
            StatementKind::EndStatement => {
                self.has_ended = true;
                Ok(())
            }
            StatementKind::QubitDeclaration { qubit, size } => {
                self.add_qubit_declaration(span, qubit, size.as_ref())
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.add_classical_declaration(
                span,
                classical_type,
                identifier,
                init_expression.as_ref(),
            ),
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.add_constant_declaration(span, classical_type, identifier, init_expression),
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration: _,
            } => self.add_gate_statement(span, modifiers, name, arguments, qubits),
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                qubits,
            } => self.add_phase(span, modifiers, argument, qubits),
            StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                body,
            } => self.add_definition(name, arguments, qubits, body),
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.add_measurement(span, measure, target.as_ref())
            }
            StatementKind::CalibrationGrammarDeclaration { name } => self.check_grammar(span, name),
            StatementKind::CalibrationStatement { body } => self.add_calibration(span, body),
            StatementKind::CalibrationDefinition {
                name,
                arguments,
                qubits,
                body,
                ..
            } => self.add_calibration_definition(span, name, arguments, qubits, body),
            StatementKind::QuantumReset { qubits } => self.add_reset(span, qubits),
            StatementKind::DelayInstruction { duration, qubits } => {
                self.add_delay_statement(duration, qubits)
            }
            StatementKind::QuantumBarrier { qubits } => self.add_barrier(qubits),
            StatementKind::QuantumNop { operands } => self.get_all_qubits(operands).map(|_| ()),
            StatementKind::ForInLoop {
                classical_type,
                identifier,
                set_declaration,
                block,
            } => self.add_loop(span, classical_type, identifier, set_declaration, block),
            StatementKind::BranchingStatement {
                condition,
                if_block,
                else_block,
            } => self.add_branch(condition, if_block, else_block),
            StatementKind::WhileLoop {
                while_condition,
                block,
            } => self.add_while(span, while_condition, block),
            StatementKind::SwitchStatement {
                target,
                cases,
                default,
            } => self.add_switch(target, cases, default.as_ref()),
            StatementKind::BreakStatement => {
                self.add_jump(Jump::Break);
                Ok(())
            }
            StatementKind::ContinueStatement => {
                self.add_jump(Jump::Continue);
                Ok(())
            }
            StatementKind::AliasStatement { target, value } => {
                self.add_alias_statement(target, value)
            }
            StatementKind::ClassicalAssignment { lvalue, op, rvalue } => {
                self.add_assignment(span, lvalue, *op, rvalue)
            }
            StatementKind::IODeclaration {
                io_identifier,
                classical_type,
                identifier,
            } => self.add_io(span, *io_identifier, classical_type, identifier),
            StatementKind::SubroutineDefinition {
                name,
                arguments,
                body,
                return_type,
            } => self.add_subroutine(name, arguments, return_type.as_ref(), body),
            StatementKind::ReturnStatement { expression } => {
                self.add_return(span, expression.as_ref())
            }
            StatementKind::ExpressionStatement { expression } => {
                self.add_expression_statement(statement, expression)
            }
            StatementKind::ExternDeclaration {
                name, arguments, ..
            } => self.check_extern(span, name, arguments.len()),
        }
    }

    /// Includes a file, or a gate library, whose gates are known without it.
    fn add_included(&mut self, span: Span, filename: &str) -> Result<()> {
        if GATE_LIBRARIES.contains(&filename) {
            if filename == OLD_GATE_LIBRARY {
                self.has_old_library = true;
            } else {
                self.has_library = true;
            }
            return Ok(());
        }
        self.add_include(span, filename)
    }

    /// Adds a `box[duration]`.
    fn add_box_of_duration(
        &mut self,
        span: Span,
        duration: &Expression,
        body: &[Statement],
    ) -> Result<()> {
        let seconds = self.variables.get_duration(duration)?;
        self.add_box(span, Some(seconds), body)
    }

    /// Adds a `gate[duration]`: the gate, in a box of that length.
    fn add_gate_of_duration(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        qubits: &[Operand],
        duration: &Expression,
    ) -> Result<()> {
        let gate = get_untimed_gate(span, modifiers, name, arguments, qubits);
        let seconds = self.variables.get_duration(duration)?;
        // As a box is, it is a level: what the gate comes to is done inside its duration.
        self.enter_level(span)?;
        let outer = self.open_timed(span, "gate", seconds);
        let result = self.add_prepared(&gate);
        let result = self.close_timed(outer, result);
        self.levels -= 1;
        result
    }
}

/// The statement of a gate that is given no duration.
fn get_untimed_gate(
    span: Span,
    modifiers: &[QuantumGateModifier],
    name: &Identifier,
    arguments: &[Expression],
    qubits: &[Operand],
) -> Statement {
    let kind = StatementKind::QuantumGate {
        modifiers: modifiers.to_vec(),
        name: name.clone(),
        arguments: arguments.to_vec(),
        qubits: qubits.to_vec(),
        duration: None,
    };
    Statement {
        span,
        annotations: Vec::new(),
        kind,
    }
}

/// "1 qubit" or "2 qubits".
fn get_count(count: usize, one: &str, several: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { several })
}

/// The angles of a gate, in radians.
fn get_angles(arguments: &[Expression], variables: &Variables) -> Result<Vec<f64>> {
    let mut angles = Vec::with_capacity(arguments.len());
    for argument in arguments {
        let angle = variables.get_angle(argument)?;
        // A schedule has angles in degrees, which are some 57 times the radians.
        if !angle.to_degrees().is_finite() {
            let message = "the angle is too large";
            return Err(get_error(ErrorKind::InvalidInput, argument.span, message));
        }
        angles.push(angle);
    }
    Ok(angles)
}

/// What is refused of a gate that is given one qubit twice.
pub(crate) fn get_repeated(gate: &str, qubit: &str) -> Detail {
    Detail::RepeatedQubit {
        gate: gate.to_owned(),
        qubit: qubit.to_owned(),
    }
}

/// What is refused of a gate on registers of `sizes`.
pub(crate) fn get_sizes_differ(gate: &str, sizes: impl Iterator<Item = usize>) -> Detail {
    Detail::RegisterSizesDiffer {
        gate: gate.to_owned(),
        sizes: sizes.map(|size| size as u64).collect(),
    }
}

/// The error of a statement that applies a gate with modifiers, as its detail says it: an
/// argument is of no one gate, and the qubits that control the gate are among those it takes
/// and is given.
fn get_modified_error(statement: &Statement, mut error: Error) -> Error {
    let StatementKind::QuantumGate {
        modifiers,
        name,
        qubits,
        ..
    } = &statement.kind
    else {
        return error;
    };
    if modifiers.is_empty() {
        return error;
    }
    match error.detail.as_deref_mut() {
        Some(
            Detail::Computation { gate, .. }
            | Detail::UnknownValue { gate, .. }
            | Detail::MeasuredValue { gate, .. },
        ) => *gate = None,
        Some(Detail::GateArity {
            gate,
            takes_qubits,
            given_qubits,
            ..
        }) if *gate == name.name => {
            let controls = (qubits.len() as u64).saturating_sub(*given_qubits);
            *takes_qubits += controls;
            *given_qubits += controls;
        }
        _ => {}
    }
    error
}

/// Adds the labels that are not in a list yet.
fn add_new(list: &mut Vec<String>, labels: Vec<String>) {
    for label in labels {
        if !list.contains(&label) {
            list.push(label);
        }
    }
}

/// The error of a program that writes out more than `max` operations.
fn get_too_large(span: Option<Span>, max: u64) -> Error {
    let message = format!(
        "the program writes out more than {max} operations: its loops and subroutines are run \
         too many times, or it is too long"
    );
    let error = match span {
        Some(span) => get_error(ErrorKind::Unsupported, span, &message),
        None => Error::new(ErrorKind::Unsupported, message),
    };
    error.with_detail(Detail::TooManyOperations { max })
}

/// How many operations a schedule has, each one inside another counted too.
fn get_operation_count(schedule: &Schedule) -> u64 {
    let operations = schedule.operations.iter();
    operations.map(|one| count_with_inner(&one.operation)).sum()
}

/// One for an operation, and one for each that is inside it.
fn count_with_inner(operation: &Operation) -> u64 {
    let inner = match operation {
        Operation::Schedule(schedule) => get_operation_count(schedule),
        Operation::Loop(operation) => count_with_inner(&operation.body),
        Operation::Conditional(operation) => count_with_inner(&operation.body),
        _ => 0,
    };
    1 + inner
}

/// What a statement that is not converted is called in the error that says so.
fn get_statement_name(kind: &StatementKind) -> &'static str {
    match kind {
        StatementKind::ExternDeclaration { .. } => "'extern'",
        StatementKind::IODeclaration { .. } => "'input' and 'output'",
        StatementKind::CalibrationGrammarDeclaration { .. } => "'defcalgrammar'",
        StatementKind::CalibrationStatement { .. } => "'cal'",
        StatementKind::CalibrationDefinition { .. } => "'defcal'",
        StatementKind::SubroutineDefinition { .. } => "a subroutine",
        StatementKind::ReturnStatement { .. } => "'return'",
        StatementKind::BreakStatement => "'break'",
        StatementKind::ContinueStatement => "'continue'",
        StatementKind::BranchingStatement { .. } => "'if'",
        StatementKind::WhileLoop { .. } => "'while'",
        StatementKind::ForInLoop { .. } => "'for'",
        StatementKind::SwitchStatement { .. } => "'switch'",
        StatementKind::Box { .. } => "a 'box' with a duration",
        StatementKind::AliasStatement { .. } => "'let'",
        StatementKind::ClassicalAssignment { .. } => "an assignment",
        StatementKind::ExpressionStatement { .. } => "an expression on its own",
        _ => "this statement",
    }
}
