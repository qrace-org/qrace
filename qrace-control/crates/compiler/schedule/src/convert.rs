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

//! From an OpenQASM 3 syntax tree to a schedule.

mod bits;
mod calibrations;
mod conditions;
mod expand;
mod flow;
mod gates;
mod inspect;
mod merge;
mod modified;
mod options;
mod outputs;
mod power;
mod pulses;
mod registers;
mod rules;
mod subroutines;
mod sweeps;
mod timing;
mod tracks;
mod two_qubits;
mod unitary;
mod values;
mod work;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rfqontrol_error::{Detail, Error, ErrorKind, Position, Result, ValueFault};
use rfqontrol_qasm::Program;
use rfqontrol_qasm::ast::{
    self, AssignmentOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind,
    GateModifierName, Identifier, Measurement, Operand, QuantumGateModifier, Span, Statement,
    StatementKind,
};

use crate::gate::{DeviceOverrides, GateOperation, QubitsGate};
use crate::pulse::PulseOperation;
use crate::schedule::{LoopStrategy, Operation, ReferencePoint, Schedule};
use conditions::{Played, Segment};
use expand::Applied;
use flow::Jump;
pub use options::{ConversionOptions, Input};
pub use outputs::{OutputResult, OutputType, OutputValues, Outputs};
use pulses::Pulses;
use registers::Registers;
use subroutines::{Frame, Subroutine};
use timing::{Delay, Recorded, Stretches};
use tracks::Tracks;
use values::{Number, Value, Variables};
use work::Work;

/// The gate libraries a program may include. Their gates are known without them too.
const GATE_LIBRARIES: &[&str] = &["stdgates.inc", OLD_GATE_LIBRARY];
const OLD_GATE_LIBRARY: &str = "qelib1.inc";
const HADAMARD: &str = "h";
/// A bit is what a measurement is on one side of a threshold or the other, in each repetition.
const BIT_PROTOCOL: &str = "ThresholdedIQIntegration";
/// The label, inside a schedule of operations done together, of the one the others start with.
const FIRST_LABEL: &str = "0";
/// The gate the language has built in, which no program defines.
const BUILT_IN_GATE: &str = "U";
const GLOBAL_PHASE: &str = "gphase";
/// The most gates one statement becomes.
const MAX_GATES: usize = 100_000;
/// The most modifiers one gate has, and the most gate definitions that use one another in a
/// row: each is worked out inside the one before it.
pub use inspect::{
    CalibrationSummary, ExternSummary, ProgramSummary, RegisterSummary, inspect_program,
};

const MAX_DEPTH: usize = 64;
/// The most levels of blocks, calls, gate definitions, calibrations and includes that are
/// inside one another, all of them counted together. Each limit of [`MAX_DEPTH`] is of one of
/// them, and they multiply, so this one bounds the stack: the deepest program that is accepted
/// is converted in less than 1 MiB of stack in a debug build and 256 KiB in a release build.
const MAX_LEVELS: usize = 64;

/// Converts the syntax tree of an OpenQASM 3 program to a schedule that is run once.
///
/// Qubits are numbered in the order they are declared, and qubit `n` is the device element
/// `q<n>`, as the hardware qubit `$n` is. A gate starts as soon as every qubit it is on is
/// free, so gates on different qubits are done at the same time; a gate on a register is the
/// gate on each of its qubits. A `reset` or a `measure` of several qubits is done on all of
/// them at once. A measurement into a bit is kept for each repetition, under the bit's name:
/// `c`, or `c[0]` in a register.
///
/// Compiled as late as possible, the schedule is [in order](crate::device::SchedulingStrategy::Alap):
/// each gate ends as the next on any of its qubits starts, and each qubit's last with the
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

fn convert(program: &Program, options: &ConversionOptions) -> Result<(Schedule, Outputs)> {
    convert_with(program, options, &Needs::default())
}

fn convert_with(
    program: &Program,
    options: &ConversionOptions,
    needs: &Needs,
) -> Result<(Schedule, Outputs)> {
    let work = Work::default();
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
        trees: Rc::new(options::parse_includes(
            &program.statements,
            &options.includes,
        )),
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
    converter.check_time_step()?;
    converter.add_rules(program)?;
    converter
        .stretches
        .note(&program.statements, &converter.trees);
    converter.variables.set_time_step(options.time_step);
    options::check_are_at_top(&program.statements)?;
    let converted = converter
        .add_statements(&program.statements)
        .and_then(|()| {
            converter.add_waiting_measurements();
            converter.add_shot_end();
            converter.check_inputs()
        });
    if converter.has_to_write_out.get() {
        let mut options = options.clone();
        options.loop_strategy = Some(LoopStrategy::Unrolled);
        return convert_with(program, &options, needs);
    }
    // The passes of a loop the instrument runs are alike, and these may not be.
    let get_unrolled = || {
        let mut options = options.clone();
        options.loop_strategy = Some(LoopStrategy::Unrolled);
        options
    };
    if converter.needs_syncs.get() && !needs.has_syncs {
        let needs = Needs {
            has_syncs: true,
            deferred_clocks: needs.deferred_clocks.clone(),
        };
        return convert_with(program, &get_unrolled(), &needs);
    }
    converted?;
    let deferred_clocks = converter.check_phase_reads()?;
    if !deferred_clocks.is_empty() {
        let needs = Needs {
            has_syncs: needs.has_syncs,
            deferred_clocks: &needs.deferred_clocks | &deferred_clocks,
        };
        return convert_with(program, &get_unrolled(), &needs);
    }
    converter.tracks.add_all_syncs(&mut converter.schedule);
    converter.set_late_labels();
    converter.set_solved_stretches()?;
    let outputs = converter.get_outputs()?;
    // What is inside loops and conditionals counts too.
    if let Some(max) = options.max_operations
        && get_operation_count(&converter.schedule) > max
    {
        return Err(get_too_large(None, max));
    }
    converter.schedule.acquisitions = std::mem::take(&mut converter.ruled.acquisitions);
    converter.schedule.calibration_blocks = std::mem::take(&mut converter.ruled.blocks);
    converter.schedule.assigned_bits = std::mem::take(&mut converter.assigned_bits);
    converter.schedule.initialized_bits = std::mem::take(&mut converter.initialized_bits);
    Ok((converter.schedule, outputs))
}

/// An error that says where in the program it is, as the parser's do.
pub(crate) fn get_error(kind: ErrorKind, span: Span, message: &str) -> Error {
    let position = Position {
        line: span.start_line,
        column: span.start_column + 1,
    };
    let error = Error::at(kind, position, message);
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
    /// The subroutines the program defines, by name.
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
    /// again with its loops written out.
    has_to_write_out: Cell<bool>,
    /// The names of the inputs the program declared so far.
    used_inputs: BTreeSet<String>,
    /// The files that include one another that the statement that is converted is in.
    included: Vec<String>,
    /// The files that are included, parsed.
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
    fn get_name(&self) -> &str {
        self.name.map_or(GLOBAL_PHASE, |name| name.name.as_str())
    }
}

impl Converter<'_> {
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

    fn open_block(&mut self) {
        self.variables.open_block();
        self.registers.open_block();
        // A port, a frame or a waveform of a block of a calibration is of the block.
        if !self.pulses.bodies.is_empty() {
            self.pulses.open_scope();
        }
    }

    fn close_block(&mut self) {
        self.variables.close_block();
        self.registers.close_block();
        if !self.pulses.bodies.is_empty() {
            self.pulses.close_scope();
        }
    }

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
        self.add_prepared_statement(statement)
            .map_err(|error| get_modified_error(statement, error))?;
        self.check_is_small(statement.span)?;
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
        Ok(())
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

    fn add_box_of_duration(
        &mut self,
        span: Span,
        duration: &Expression,
        body: &[Statement],
    ) -> Result<()> {
        let seconds = self.variables.get_duration(duration)?;
        self.add_box(span, Some(seconds), body)
    }

    fn add_gate_of_duration(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        qubits: &[Operand],
        duration: &Expression,
    ) -> Result<()> {
        let kind = StatementKind::QuantumGate {
            modifiers: modifiers.to_vec(),
            name: name.clone(),
            arguments: arguments.to_vec(),
            qubits: qubits.to_vec(),
            duration: None,
        };
        let gate = Statement {
            span,
            annotations: Vec::new(),
            kind,
        };
        let seconds = self.variables.get_duration(duration)?;
        // As a box is, it is a level: what the gate comes to is done inside its duration.
        self.enter_level(span)?;
        let result = self.add_timed(span, "gate", seconds, |converter| {
            converter.add_prepared(&gate)
        });
        self.levels -= 1;
        result
    }

    fn add_qubit_declaration(
        &mut self,
        span: Span,
        qubit: &Identifier,
        size: Option<&Expression>,
    ) -> Result<()> {
        if self.variables.is_in_block() {
            let message = "qubits are declared outside every block";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        self.check_is_new(qubit)?;
        self.registers.add_qubits(qubit, size, &self.variables)
    }

    fn add_classical_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let value = match init_expression {
            Some(ast::Value::Expression(value)) => Some(value),
            _ => None,
        };
        if self.add_stretch(classical_type, identifier, value)?
            || self.add_read_phase(classical_type, identifier, value)?
        {
            return Ok(());
        }
        match &classical_type.kind {
            ClassicalTypeKind::BitType { size } => {
                self.add_bit_declaration(span, identifier, size.as_deref(), init_expression)
            }
            _ => self.add_variable_declaration(span, classical_type, identifier, init_expression),
        }
    }

    /// A declaration of what is no bit.
    fn add_variable_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let value = match init_expression {
            None => None,
            Some(ast::Value::Expression(value)) => Some(value),
            Some(ast::Value::Measurement(_)) => {
                let message = "a qubit is measured into a bit";
                return Err(get_error(ErrorKind::InvalidInput, span, message));
            }
        };
        self.check_is_new(identifier)?;
        if let Some(value) = value
            && self.get_call(value).is_none()
            && !matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. })
            && self.get_measured(value).is_some()
        {
            return self.add_computed_variable(classical_type, identifier, value);
        }
        if let Some(value) = value.filter(|value| self.get_call(value).is_some()) {
            let given = self.get_given(value)?;
            let what = "variable";
            return self
                .variables
                .add_given(classical_type, identifier, given, what, false);
        }
        if let Some(value) = value {
            self.check_is_known(value, "a value from")?;
        }
        self.variables
            .add_variable(classical_type, identifier, value)
    }

    fn add_bit_declaration(
        &mut self,
        span: Span,
        identifier: &Identifier,
        size: Option<&Expression>,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        self.check_is_new(identifier)?;
        self.registers.add_bits(identifier, size, &self.variables)?;
        self.variables.add_bits(&identifier.name);
        let target = Operand::Identifier(identifier.clone());
        // Bits of a block that is done again are new ones.
        let labels = self.registers.get_bits(&target, &self.variables)?;
        self.clear_bits(&labels);
        match init_expression {
            None => Ok(()),
            Some(ast::Value::Measurement(measure)) => {
                self.add_measurement(span, measure, Some(&target))
            }
            Some(ast::Value::Expression(value)) if self.is_measuring_call(value) => {
                self.add_measuring_call(value, &target)
            }
            Some(ast::Value::Expression(value)) => {
                self.add_bits_value(span, &target, AssignmentOperator::Assign, value)?;
                add_new(&mut self.initialized_bits, labels);
                Ok(())
            }
        }
    }

    fn add_constant_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: &ast::Value,
    ) -> Result<()> {
        let ast::Value::Expression(value) = init_expression else {
            let message = "a constant is not a measurement";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        };
        if self.add_stretch(classical_type, identifier, Some(value))?
            || self.add_read_phase(classical_type, identifier, Some(value))?
        {
            return Ok(());
        }
        self.check_is_new(identifier)?;
        if self.get_call(value).is_some() {
            let given = self.get_given(value)?;
            let what = "constant";
            return self
                .variables
                .add_given(classical_type, identifier, given, what, true);
        }
        self.variables
            .add_constant(classical_type, identifier, value)
    }

    fn add_gate_statement(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        qubits: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        if self.add_by_calibration(span, modifiers, name, arguments, qubits)? {
            return Ok(());
        }
        let is_standard = gates::get_angle_count(gate).is_some()
            || gates::is_on_two_qubits(gate)
            || expand::get_counts(gate).is_none();
        if modifiers.is_empty()
            && !self.definitions.contains_key(gate)
            && (is_standard || self.is_native_swap(gate))
        {
            return self.add_gate(name, arguments, qubits);
        }
        let file = self.file.clone();
        let call = Call {
            span,
            modifiers,
            name: Some(name),
            arguments,
            file: file.as_deref(),
        };
        self.add_expanded(&call, qubits)
    }

    /// `gphase`, with the modifiers and the qubits it has.
    fn add_phase(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        argument: &Expression,
        qubits: &[Operand],
    ) -> Result<()> {
        if modifiers.is_empty() && qubits.is_empty() {
            // A global phase changes nothing that is measured.
            return self.variables.get_angle(argument).map(|_| ());
        }
        let file = self.file.clone();
        let call = Call {
            span,
            modifiers,
            name: None,
            arguments: std::slice::from_ref(argument),
            file: file.as_deref(),
        };
        self.add_expanded(&call, qubits)
    }

    fn add_reset(&mut self, span: Span, qubits: &Operand) -> Result<()> {
        let qubits = self.registers.get_qubits(qubits, &self.variables)?;
        if self.has_calibrated_reset() {
            return self.add_calibrated_reset(span, &qubits);
        }
        // By a device's rules, each qubit is reset on its own.
        let size = match self.get_rules() {
            Some(_) => 1,
            None => qubits.len().max(1),
        };
        for qubits in qubits.chunks(size) {
            let reset = GateOperation::Reset(QubitsGate {
                qubits: qubits.to_vec(),
                device_overrides: DeviceOverrides::new(),
            });
            self.tracks.add(&mut self.schedule, Some(qubits), reset);
        }
        Ok(())
    }

    fn add_delay_statement(&mut self, duration: &Expression, qubits: &[Operand]) -> Result<()> {
        let duration = match self.get_delay(duration)? {
            Delay::Waited(seconds) => seconds,
            Delay::Stretched(delay) => {
                let qubits = self.get_all_qubits(qubits)?;
                self.tracks
                    .add(&mut self.schedule, qubits.as_deref(), delay);
                return Ok(());
            }
        };
        let qubits = self.get_all_qubits(qubits)?;
        if self.add_delay_on_grid(duration, qubits.as_deref()) {
            return Ok(());
        }
        if duration > 0.0 {
            let idle = PulseOperation::IdlePulse { duration };
            self.tracks.add(&mut self.schedule, qubits.as_deref(), idle);
        } else if let Some(qubits) = &qubits
            && self.timed_depth > 0
        {
            self.tracks.touch(qubits);
        }
        Ok(())
    }

    fn add_barrier(&mut self, qubits: &[Operand]) -> Result<()> {
        let qubits = self.get_all_qubits(qubits)?;
        self.tracks.barrier(qubits.as_deref());
        Ok(())
    }

    /// `let target = value;`
    fn add_alias_statement(&mut self, target: &Identifier, value: &Expression) -> Result<()> {
        self.check_is_new(target)?;
        // A port, a frame or a waveform under another name, in a calibration.
        if let ExpressionKind::Identifier { name } = &value.kind
            && self.pulses.has_any(name)
        {
            if self.pulses.bodies.is_empty() {
                let message = format!(
                    "'{name}' is of a calibration: an alias of it is written in a \
                     'cal' or in the body of a 'defcal'"
                );
                return Err(get_error(ErrorKind::InvalidInput, value.span, &message));
            }
            if self.pulses.has(&target.name) {
                let message = format!("'{}' is declared twice", target.name);
                return Err(get_error(ErrorKind::InvalidInput, target.span, &message));
            }
            self.pulses.add_alias(&target.name, name);
            return Ok(());
        }
        self.registers.add_alias(target, value, &self.variables)
    }

    /// An expression that is a statement: a call of a subroutine, or a mistake.
    fn add_expression_statement(
        &mut self,
        statement: &Statement,
        expression: &Expression,
    ) -> Result<()> {
        if let Some((name, arguments)) = self.get_call(expression) {
            return self.call(statement.span, name, arguments, None).map(|_| ());
        }
        Err(self.get_expression_error(statement, expression))
    }

    /// What is wrong with a statement that is an expression and calls no subroutine.
    #[cold]
    fn get_expression_error(&self, statement: &Statement, expression: &Expression) -> Error {
        if let Some(name) = get_gate_name(expression) {
            let message = format!("the gate '{name}' is on no qubit");
            return get_error(ErrorKind::InvalidInput, statement.span, &message);
        }
        let ExpressionKind::FunctionCall { name, .. } = &expression.kind else {
            return get_not_converted(statement.span, &statement.kind);
        };
        if values::is_function(&name.name) {
            return get_not_converted(statement.span, &statement.kind);
        }
        let message = if self.definitions.contains_key(&name.name) {
            format!(
                "'{0}' is a gate, which is written with its qubits: '{0} q;'",
                name.name
            )
        } else if calibrations::is_of_calibration(&name.name) {
            format!(
                "'{}' is of a calibration: it is written in a 'cal' or in the body of a \
                 'defcal'",
                name.name
            )
        } else {
            format!(
                "there is no subroutine named '{}': one is defined before it is called",
                name.name
            )
        };
        get_error(ErrorKind::InvalidInput, name.span, &message)
    }

    /// Gives a variable a value.
    fn add_assignment(
        &mut self,
        span: Span,
        lvalue: &Operand,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        let identifier = match lvalue {
            Operand::Identifier(identifier) => identifier,
            Operand::IndexedIdentifier(indexed) => &indexed.name,
        };
        let name = &identifier.name;
        if self.variables.has_phase(name) {
            let message = format!(
                "'{name}' has a phase that is read when the schedule is compiled, and a new \
                 value for it is not converted: declare another"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        if self.variables.has_stretchy(name) {
            let message = format!(
                "'{name}' has a stretch in it, and a new value for it is not converted: declare \
                 another duration"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        // In a subroutine that the `if` calls, a variable is of the call.
        if let Some(frames) = self.conditional_frames
            && !self.registers.has_bits(name)
            && (self.frames.len() <= frames || self.variables.has_array(name))
        {
            self.check_is_unconditional(span, &format!("a value given to '{name}'"))?;
        }
        let is_call = self.get_call(rvalue).is_some();
        if self.registers.has_bits(name) {
            if self.is_measuring_call(rvalue) && op == AssignmentOperator::Assign {
                return self.add_measuring_call(rvalue, lvalue);
            }
            self.add_bits_value(span, lvalue, op, rvalue)?;
            let labels = self.registers.get_bits(lvalue, &self.variables)?;
            add_new(&mut self.assigned_bits, labels);
            return Ok(());
        }
        if self.registers.has(name) {
            let message = format!("'{name}' is a qubit, and is given no value");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        if self.variables.has_array(name) {
            if let Operand::IndexedIdentifier(indexed) = lvalue
                && !is_call
                && self.get_measured(rvalue).is_some()
            {
                return self.add_computed_element(span, indexed, op, rvalue);
            }
            self.check_is_known(rvalue, "a value from")?;
            return match lvalue {
                Operand::Identifier(identifier) => {
                    self.variables.assign_array(span, identifier, op, rvalue)
                }
                Operand::IndexedIdentifier(indexed) => {
                    // A value that is a call alone is left for where it is given.
                    if is_call {
                        self.prepare(rvalue)?;
                    }
                    self.variables.assign_element(span, indexed, op, rvalue)
                }
            };
        }
        if self.add_computed_assignment(span, lvalue, op, rvalue)? {
            return Ok(());
        }
        if let Operand::IndexedIdentifier(indexed) = lvalue
            && self.variables.has(name)
        {
            let given = if is_call {
                self.get_given(rvalue)?
            } else {
                self.check_is_known(rvalue, "a value from")?;
                self.variables.get_value(rvalue)?
            };
            return self.variables.assign_bit(span, indexed, op, given);
        }
        if is_call {
            let given = self.get_given(rvalue)?;
            return self.variables.assign_value(span, identifier, op, given);
        }
        self.check_is_known(rvalue, "a value from")?;
        self.variables.assign(span, identifier, op, rvalue)
    }

    /// `bits = name(arguments);`: a call of a subroutine that returns bits. A measurement it
    /// returns is kept in the bits, and bits it returns are given to them.
    fn add_measuring_call(&mut self, call: &Expression, target: &Operand) -> Result<()> {
        let Some((name, arguments)) = self.get_call(call) else {
            return Ok(());
        };
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, call.span, message);
        let bits = self.registers.get_bits(target, &self.variables)?;
        let returned = self.call(call.span, name, arguments, Some(bits.clone()))?;
        if self.has_ended || returned.has_measured {
            return Ok(());
        }
        let Some(states) = returned.bits else {
            let message = format!(
                "the subroutine '{}' ended without the bits it returns",
                name.name
            );
            return Err(invalid(&message));
        };
        if states.len() != bits.len() {
            let message = format!(
                "'{}' returns {}, and {} given them",
                name.name,
                get_count(states.len(), "bit", "bits"),
                get_count(bits.len(), "bit is", "bits are")
            );
            return Err(invalid(&message));
        }
        let target = match target {
            Operand::Identifier(identifier) => &identifier.name,
            Operand::IndexedIdentifier(indexed) => &indexed.name.name,
        };
        self.check_is_unconditional(call.span, &format!("a value given to '{target}'"))?;
        // What a subroutine gives that it did not measure.
        self.set_bit_states(&bits, states);
        add_new(&mut self.assigned_bits, bits);
        Ok(())
    }

    fn check_is_new(&self, identifier: &Identifier) -> Result<()> {
        let name = &identifier.name;
        Variables::check_name(identifier)?;
        let is_hiding = self.registers.has(name) && self.variables.is_in_block();
        if is_hiding && !self.registers.has_here(name) {
            let message =
                format!("'{name}' hides a qubit, a bit or an alias, which is not converted yet");
            return Err(get_error(ErrorKind::Unsupported, identifier.span, &message));
        }
        let is_gate = self.definitions.contains_key(name) || self.subroutines.contains_key(name);
        if self.registers.has(name) || self.variables.has(name) || is_gate {
            let message = format!("'{name}' is declared twice");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        Ok(())
    }

    /// The qubits of a statement that may name none, which is then on every qubit: none.
    fn get_all_qubits(&mut self, operands: &[Operand]) -> Result<Option<Vec<String>>> {
        if operands.is_empty() {
            return Ok(None);
        }
        let mut qubits = Vec::new();
        for operand in operands {
            qubits.extend(self.registers.get_qubits(operand, &self.variables)?);
        }
        Ok(Some(qubits))
    }

    fn add_gate(
        &mut self,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        if gates::is_on_two_qubits(gate) || self.is_native_swap(gate) {
            return self.add_two_qubit_gate(name, arguments, operands);
        }
        let Some(angle_count) = gates::get_angle_count(gate) else {
            let message = format!("there is no gate named '{gate}'");
            let detail = Detail::UnknownGate {
                name: gate.to_owned(),
            };
            return Err(get_error(ErrorKind::InvalidInput, name.span, &message).with_detail(detail));
        };
        let get_wrong = |message: &str| {
            let (takes, given) = ((angle_count, 1), (arguments.len(), operands.len()));
            get_arity_error(name.span, gate, takes, given, message)
        };
        if arguments.len() != angle_count {
            let message = format!(
                "'{gate}' takes {}, not {}",
                get_count(angle_count, "angle", "angles"),
                arguments.len()
            );
            return Err(get_wrong(&message));
        }
        let [operand] = operands else {
            let message = format!(
                "'{gate}' is on one qubit, or on each qubit of one register, not on {} operands",
                operands.len()
            );
            return Err(get_wrong(&message));
        };
        let angles =
            get_angles(arguments, &self.variables).map_err(|error| in_gate(error, gate))?;
        let qubits = self.registers.get_qubits(operand, &self.variables)?;
        // A gate on a register is the gate on each of its qubits, which do not wait for one
        // another.
        for qubit in &qubits {
            self.add_one_qubit_gate(gate, &angles, qubit);
        }
        Ok(())
    }

    fn add_one_qubit_gate(&mut self, gate: &str, angles: &[f64], qubit: &String) {
        let on_qubit = std::slice::from_ref(qubit);
        let operations = if let Some(native) = self.get_native_gates(gate, angles, qubit) {
            native
        } else if gate == HADAMARD {
            vec![GateOperation::H(QubitsGate {
                qubits: on_qubit.to_vec(),
                device_overrides: DeviceOverrides::new(),
            })]
        } else {
            gates::get_gates(gate, angles, qubit)
        };
        for operation in operations {
            self.tracks
                .add(&mut self.schedule, Some(on_qubit), operation);
        }
    }

    /// Adds a gate on a control and a target qubit; on registers, on each pair in turn.
    fn add_two_qubit_gate(
        &mut self,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        let get_wrong = |message: &str| {
            let given = (arguments.len(), operands.len());
            get_arity_error(name.span, gate, (0, 2), given, message)
        };
        if !arguments.is_empty() {
            let message = format!("'{gate}' takes 0 angles, not {}", arguments.len());
            return Err(get_wrong(&message));
        }
        let [control, target] = operands else {
            let message = format!(
                "'{gate}' is on a control and a target qubit, not on {}",
                get_count(operands.len(), "operand", "operands")
            );
            return Err(get_wrong(&message));
        };
        let controls = self.registers.get_qubits(control, &self.variables)?;
        let targets = self.registers.get_qubits(target, &self.variables)?;
        let pair_count = controls.len().max(targets.len());
        if [&controls, &targets]
            .iter()
            .any(|qubits| qubits.len() != pair_count && qubits.len() != 1)
        {
            let message = format!(
                "'{gate}' is on registers of {} and {} qubits; they have as many, or one is one \
                 qubit",
                controls.len(),
                targets.len()
            );
            let detail = get_sizes_differ(gate, [controls.len(), targets.len()].into_iter());
            let error = get_error(ErrorKind::InvalidInput, name.span, &message);
            return Err(error.with_detail(detail));
        }
        // One qubit goes with each qubit of the register on the other side.
        let get_qubit = |qubits: &[String], pair: usize| qubits[pair % qubits.len()].clone();
        for pair in 0..pair_count {
            let (control, target) = (get_qubit(&controls, pair), get_qubit(&targets, pair));
            if control == target {
                let message = format!("'{gate}' is on one qubit twice");
                let detail = get_repeated(gate, &control);
                return Err(
                    get_error(ErrorKind::InvalidInput, name.span, &message).with_detail(detail)
                );
            }
            if self.add_native_two_qubit_gate(gate, &control, &target) {
                continue;
            }
            let operation = gates::get_two_qubit_gate(gate, &control, &target);
            self.tracks
                .add(&mut self.schedule, Some(&[control, target]), operation);
        }
        Ok(())
    }

    fn add_measurement(
        &mut self,
        span: Span,
        measure: &Measurement,
        target: Option<&Operand>,
    ) -> Result<()> {
        let qubits = self.get_measured_qubits(span, measure)?;
        let bits = match target {
            Some(target) => Some(self.registers.get_bits(target, &self.variables)?),
            None => None,
        };
        self.add_measurement_into(span, qubits, bits)
    }

    /// The qubits that `measure <qubits>` is on.
    fn get_measured_qubits(&mut self, span: Span, measure: &Measurement) -> Result<Vec<String>> {
        let Measurement::QuantumMeasurement(measure) = measure else {
            let message = "a measurement that is a call is not converted yet";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        self.registers.get_qubits(&measure.qubit, &self.variables)
    }

    /// Measures qubits into the bits of those labels, or into none.
    fn add_measurement_into(
        &mut self,
        span: Span,
        qubits: Vec<String>,
        bits: Option<Vec<String>>,
    ) -> Result<()> {
        if let Some(bits) = &bits
            && bits.len() == qubits.len()
            && !self.has_calibrated_measurement()
            && self.add_ruled_measurement(&qubits, Some(bits))?
        {
            return Ok(());
        }
        if bits.is_none()
            && !self.has_calibrated_measurement()
            && self.add_ruled_measurement(&qubits, None)?
        {
            return Ok(());
        }
        self.add_waiting_measurements();
        let Some(bits) = bits else {
            self.set_measured(&qubits, &[], false);
            if self.has_calibrated_measurement() {
                return self.add_calibrated_measurement(span, &qubits, None);
            }
            let measurement = GateOperation::Measure {
                qubits: qubits.clone(),
                acq_label: None,
                acq_protocol: None,
                average_segment_repetitions: true,
                feedback_trigger_label: None,
                device_overrides: DeviceOverrides::new(),
            };
            self.tracks
                .add(&mut self.schedule, Some(&qubits), measurement);
            return Ok(());
        };
        if bits.len() != qubits.len() {
            let message = format!(
                "{} measured into {}",
                get_count(qubits.len(), "qubit is", "qubits are"),
                get_count(bits.len(), "bit", "bits")
            );
            let detail = Detail::MeasurementSize {
                qubits: qubits.len() as u64,
                bits: bits.len() as u64,
            };
            return Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail));
        }
        if self.has_calibrated_measurement() {
            self.set_measured(&qubits, &bits, false);
            return self.add_calibrated_measurement(span, &qubits, Some(&bits));
        }
        let (measured_qubits, measured_bits) = (qubits.clone(), bits.clone());
        // A bit is busy as a qubit is, so that what is measured into it comes in order.
        let mut busy = qubits.clone();
        busy.extend(bits.iter().map(|bit| tracks::get_bit_name(bit)));
        let measurements =
            qubits
                .into_iter()
                .zip(bits)
                .map(|(qubit, bit)| GateOperation::Measure {
                    qubits: vec![qubit],
                    acq_label: Some(bit),
                    acq_protocol: Some(BIT_PROTOCOL.to_owned()),
                    average_segment_repetitions: false,
                    feedback_trigger_label: None,
                    device_overrides: DeviceOverrides::new(),
                });
        self.add_together(span, &busy, measurements.collect());
        self.set_measured(&measured_qubits, &measured_bits, true);
        Ok(())
    }

    /// Notes that qubits were measured into bits, each into the one at its place; `has_place`
    /// says that their `Measure` operations are what was last added to the schedule.
    fn set_measured(&mut self, qubits: &[String], bits: &[String], has_place: bool) {
        let position = self.schedule.operations.len().saturating_sub(1);
        for (index, qubit) in qubits.iter().enumerate() {
            self.measurements += 1;
            self.last_measurements
                .insert(qubit.clone(), self.measurements);
            let Some(bit) = bits.get(index) else {
                continue;
            };
            let acquisition = self.computation.count_acquisition(bit);
            let place = has_place.then_some(Place {
                schedule_id: self.schedule_id,
                position,
                inner: (qubits.len() > 1).then_some(index),
            });
            let measured = Measured {
                number: self.measurements,
                qubit: qubit.clone(),
                label: bit.clone(),
                place,
                is_conditional: self.conditional_frames.is_some(),
                index: acquisition,
                is_captured: has_place,
            };
            self.bit_values.remove(bit);
            self.computation.bits.remove(bit);
            self.measured.insert(bit.clone(), measured);
        }
    }

    /// Defines `gate name(angles) qubits { body }`.
    fn add_definition(
        &mut self,
        name: &Identifier,
        angles: &[Identifier],
        qubits: &[Identifier],
        body: &[Statement],
    ) -> Result<()> {
        let gate = name.name.as_str();
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        if self.variables.is_in_block() {
            return Err(invalid(name.span, "gates are defined outside every block"));
        }
        if gate == BUILT_IN_GATE {
            let message = format!("'{gate}' is built in and cannot be defined");
            return Err(invalid(name.span, &message));
        }
        // A gate of a file the program does not include may be defined: one that is only in
        // "qelib1.inc" is often defined by a program that includes "stdgates.inc".
        let is_old_alone = expand::is_of_old_library_alone(gate);
        let library = match (self.has_library, self.has_old_library) {
            (true, _) if !is_old_alone => Some(GATE_LIBRARIES[0]),
            (_, true) => Some(OLD_GATE_LIBRARY),
            _ => None,
        };
        // `i` is built in as `id` is, and is in neither file, so a program may define it.
        let is_of_library = expand::get_counts(gate).is_some() && gate != "i";
        if let (Some(library), true) = (library, is_of_library) {
            let message =
                format!("'{gate}' is a gate of \"{library}\", which the program includes");
            return Err(invalid(name.span, &message));
        }
        self.check_is_new(name)?;
        let mut names: Vec<&str> = Vec::new();
        for identifier in angles.iter().chain(qubits) {
            Variables::check_name(identifier)?;
            if names.contains(&identifier.name.as_str()) {
                let message = format!("the gate '{gate}' has '{}' twice", identifier.name);
                return Err(invalid(identifier.span, &message));
            }
            names.push(&identifier.name);
        }
        let mut depth = 1;
        for statement in body {
            let (modifiers, called) = match &statement.kind {
                StatementKind::QuantumGate {
                    modifiers, name, ..
                } => (modifiers, Some(name)),
                StatementKind::QuantumPhase { modifiers, .. } => (modifiers, None),
                StatementKind::QuantumBarrier { .. } => continue,
                StatementKind::ForInLoop { .. }
                | StatementKind::WhileLoop { .. }
                | StatementKind::BranchingStatement { .. }
                | StatementKind::SwitchStatement { .. } => {
                    let message = format!(
                        "{} in a gate definition is not converted yet",
                        get_statement_name(&statement.kind)
                    );
                    return Err(get_error(ErrorKind::Unsupported, statement.span, &message));
                }
                _ => return Err(invalid(statement.span, "a gate definition has only gates")),
            };
            check_modifier_count(modifiers)?;
            let Some(called) = called else { continue };
            if let Some(definition) = self.definitions.get(&called.name) {
                depth = depth.max(definition.depth + 1);
            } else if expand::get_counts(&called.name).is_none() {
                let message = format!("there is no gate named '{}'", called.name);
                let detail = Detail::UnknownGate {
                    name: called.name.clone(),
                };
                return Err(invalid(called.span, &message).with_detail(detail));
            }
        }
        if depth > MAX_DEPTH {
            let message =
                format!("gate definitions that use one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, name.span, &message));
        }
        let get_names = |identifiers: &[Identifier]| -> Vec<String> {
            let names = identifiers.iter().map(|identifier| identifier.name.clone());
            names.collect()
        };
        let definition = Definition {
            angles: get_names(angles),
            qubits: get_names(qubits),
            body: body.to_vec(),
            depth,
            file: self.file.clone(),
        };
        self.definitions.insert(gate.to_owned(), definition);
        Ok(())
    }

    /// Adds a gate that has modifiers, or that is made of other gates: on registers, on the
    /// qubits of each in turn.
    fn add_expanded(&mut self, call: &Call<'_>, operands: &[Operand]) -> Result<()> {
        check_modifier_count(call.modifiers)?;
        let mut registers = Vec::with_capacity(operands.len());
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let count = registers.iter().map(Vec::len).max().unwrap_or(1);
        if registers
            .iter()
            .any(|qubits| qubits.len() != count && qubits.len() != 1)
        {
            let sizes: Vec<String> = registers
                .iter()
                .map(|qubits| qubits.len().to_string())
                .collect();
            let message = format!(
                "'{}' is on registers of {} qubits; they have as many, or one qubit",
                call.get_name(),
                sizes.join(" and ")
            );
            let sizes = registers.iter().map(|qubits| qubits.len());
            let detail = get_sizes_differ(call.get_name(), sizes);
            let error = get_error(ErrorKind::InvalidInput, call.span, &message);
            return Err(error.with_detail(detail));
        }
        let mut placed = Vec::new();
        let mut is_made = Vec::new();
        for turn in 0..count {
            // One qubit goes with each qubit of the registers beside it.
            let qubits: Vec<String> = registers
                .iter()
                .map(|qubits| qubits[turn % qubits.len()].clone())
                .collect();
            for gate in self.expand(call, &qubits, &self.variables, self.levels)? {
                if !expand::add_gates(&gate, &mut placed, MAX_GATES) {
                    // More than the limit, however many more there would be.
                    check_gate_count(MAX_GATES + 1, call.span)?;
                }
                is_made.resize(placed.len(), !gate.is_written());
            }
        }
        self.work.spend(placed.len() as u64, call.span)?;
        for (gate, qubits) in merge::merge(placed, &is_made) {
            self.tracks.add(&mut self.schedule, Some(&qubits), gate);
        }
        Ok(())
    }

    /// What a gate with its modifiers is, on `qubits`: the control qubits of its first
    /// modifier first, and those of the gate itself last. `levels` is how deep it is.
    ///
    /// The modifiers are gone through one after another, not one inside another: what the
    /// stack takes does not grow with them.
    fn expand(
        &self,
        call: &Call<'_>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        // From the first modifier in, what each takes of the qubits.
        let mut rest = qubits;
        let mut controls = Vec::with_capacity(call.modifiers.len());
        for modifier in call.modifiers {
            let (of_modifier, others) = self.split_controls(call, modifier, rest, variables)?;
            controls.push(of_modifier);
            rest = others;
        }
        let inner = Call {
            modifiers: &[],
            ..*call
        };
        let mut gates = self.expand_gate(&inner, rest, variables, levels)?;
        // And from the last one out, what each does to the gates.
        for (modifier, controls) in call.modifiers.iter().zip(controls).rev() {
            gates = self.apply_modifier(call, modifier, controls, gates, variables)?;
        }
        Ok(gates)
    }

    /// The qubits of `qubits` that a modifier has control the gate, and the others.
    fn split_controls<'q>(
        &self,
        call: &Call<'_>,
        modifier: &QuantumGateModifier,
        qubits: &'q [String],
        variables: &Variables,
    ) -> Result<(&'q [String], &'q [String])> {
        let gate = call.get_name();
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let name = get_modifier_name(modifier.modifier);
        match modifier.modifier {
            GateModifierName::Inv => return Ok((&[], qubits)),
            GateModifierName::Pow => {
                if modifier.argument.is_none() {
                    return Err(invalid(modifier.span, "'pow' takes an exponent"));
                }
                return Ok((&[], qubits));
            }
            GateModifierName::Ctrl | GateModifierName::Negctrl => {}
        }
        let count = match &modifier.argument {
            None => 1,
            Some(argument) => {
                let count = usize::try_from(variables.get_integer(argument)?).unwrap_or(0);
                if count == 0 {
                    let message = format!("'{name}' takes 1 control qubit or more");
                    return Err(invalid(argument.span, &message));
                }
                count
            }
        };
        if qubits.len() < count {
            let message = format!(
                "'{name}' needs {}; '{gate}' is on {}",
                get_count(count, "control qubit", "control qubits"),
                get_count(qubits.len(), "qubit", "qubits")
            );
            return Err(invalid(modifier.span, &message));
        }
        let (controls, others) = qubits.split_at(count);
        if let Some(twice) = controls.iter().find(|control| others.contains(control)) {
            let message = format!("'{gate}' is on one qubit twice: '{twice}'");
            return Err(invalid(call.span, &message).with_detail(get_repeated(gate, twice)));
        }
        Ok((controls, others))
    }

    /// What a modifier makes of the gates inside it. `controls` are the qubits it has control
    /// them.
    fn apply_modifier(
        &self,
        call: &Call<'_>,
        modifier: &QuantumGateModifier,
        controls: &[String],
        gates: Vec<Applied>,
        variables: &Variables,
    ) -> Result<Vec<Applied>> {
        let gate = call.get_name();
        let gates = match modifier.modifier {
            GateModifierName::Inv => expand::get_inverse(&gates),
            GateModifierName::Pow => {
                let Some(argument) = &modifier.argument else {
                    unreachable!("a 'pow' without an exponent is refused before this");
                };
                // A float that is a whole number is one: the gates are done that many times.
                let exponent = match variables.get_number(argument)? {
                    Number::Float(exponent) if exponent.fract() == 0.0 => {
                        Number::Integer(exponent as i64)
                    }
                    exponent => exponent,
                };
                match exponent {
                    Number::Integer(exponent) => {
                        let gates = if exponent < 0 {
                            expand::get_inverse(&gates)
                        } else {
                            gates
                        };
                        let times = usize::try_from(exponent.unsigned_abs()).unwrap_or(usize::MAX);
                        check_gate_count(gates.len().saturating_mul(times), call.span)?;
                        let repeated = std::iter::repeat_n(gates, times).flatten();
                        repeated.collect()
                    }
                    // One gate on one qubit is one gate to the power; anything else is
                    // worked out as a matrix.
                    Number::Float(exponent) => match expand::get_power(&gates, exponent) {
                        Some(gates) => gates,
                        None => power::get_power(&gates, exponent).map_err(|refusal| {
                            let why = match refusal {
                                power::Refusal::TooManyQubits => {
                                    format!("it is on more than {} qubits", power::MAX_QUBITS)
                                }
                                power::Refusal::NotWorkedOut => {
                                    "its matrix was not taken apart".to_owned()
                                }
                            };
                            let message = format!(
                                "'{gate}' to a power that is not a whole number is not converted \
                                 yet: {why}"
                            );
                            get_error(ErrorKind::Unsupported, modifier.span, &message)
                        })?,
                    },
                }
            }
            GateModifierName::Ctrl | GateModifierName::Negctrl => {
                let controlled = gates.into_iter().map(|gate| gate.get_controlled(controls));
                if modifier.modifier == GateModifierName::Ctrl {
                    controlled.collect()
                } else {
                    // Done if the controls are 0: flip them, and flip them back afterwards.
                    let flips = expand::get_flips(controls);
                    let flipped = flips.iter().cloned().chain(controlled).chain(flips.clone());
                    flipped.collect()
                }
            }
        };
        check_gate_count(gates.len(), call.span)?;
        Ok(gates)
    }

    /// What a gate without modifiers is, on `qubits`.
    fn expand_gate(
        &self,
        call: &Call<'_>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        self.work.spend(1, call.span)?;
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(name) = call.name else {
            let [argument] = call.arguments else {
                return Err(invalid(call.span, "'gphase' takes 1 angle"));
            };
            if !qubits.is_empty() {
                let message = "'gphase' is on no qubit of its own, only on control qubits";
                return Err(invalid(call.span, message));
            }
            return Ok(vec![Applied::Phase {
                angle: variables.get_angle(argument)?,
                controls: Vec::new(),
            }]);
        };
        let gate = name.name.as_str();
        let definition = self.definitions.get(gate);
        let counts = match definition {
            Some(definition) => Some((definition.angles.len(), definition.qubits.len())),
            None => expand::get_counts(gate),
        };
        let Some((angle_count, qubit_count)) = counts else {
            let message = format!("there is no gate named '{gate}'");
            let detail = Detail::UnknownGate {
                name: gate.to_owned(),
            };
            return Err(invalid(name.span, &message).with_detail(detail));
        };
        let get_wrong = |message: &str| {
            let takes = (angle_count, qubit_count);
            let given = (call.arguments.len(), qubits.len());
            get_arity_error(name.span, gate, takes, given, message)
        };
        if call.arguments.len() != angle_count {
            let message = format!(
                "'{gate}' takes {}, not {}",
                get_count(angle_count, "angle", "angles"),
                call.arguments.len()
            );
            return Err(get_wrong(&message));
        }
        if qubits.len() != qubit_count {
            let message = format!(
                "'{gate}' is on {}, not on {}",
                get_count(qubit_count, "qubit", "qubits"),
                qubits.len()
            );
            return Err(get_wrong(&message));
        }
        let is_twice = |(index, qubit): &(usize, &String)| qubits[..*index].contains(qubit);
        if let Some((_, twice)) = qubits.iter().enumerate().find(is_twice) {
            let message = format!("'{gate}' is on one qubit twice: '{twice}'");
            return Err(invalid(call.span, &message).with_detail(get_repeated(gate, twice)));
        }
        let angles = get_angles(call.arguments, variables).map_err(|error| in_gate(error, gate))?;
        let Some(definition) = definition else {
            return Ok(expand::get_standard_gate(gate, &angles, qubits));
        };
        let values = definition
            .angles
            .iter()
            .cloned()
            .zip(angles.into_iter().map(Value::Float));
        let inside = variables.get_for_gate(values.collect(), !self.pulses.bodies.is_empty());
        // How deep definitions are when they are done is not only how deep they were when
        // they were defined: a body may name a gate that is defined after it.
        if levels >= MAX_LEVELS {
            return Err(get_too_deep(call.span));
        }
        // An error of a body that is in another file than what uses it says where in the file.
        let file = definition.file.as_deref();
        self.expand_body(gate, definition, call, qubits, &inside, levels + 1)
            .map_err(|error| match file == call.file {
                true => error,
                false => options::get_error_in_file(error, file, call.span),
            })
    }

    /// What the body of a gate definition is, on `qubits`, with the angles it is given.
    fn expand_body(
        &self,
        gate: &str,
        definition: &Definition,
        call: &Call<'_>,
        qubits: &[String],
        inside: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let mut gates = Vec::new();
        for statement in &definition.body {
            let (inner, operands) = match &statement.kind {
                StatementKind::QuantumGate {
                    duration: Some(duration),
                    ..
                } => {
                    // Its gates are done one by one wherever they can be.
                    let message = format!(
                        "a gate that is given a duration in the definition of '{gate}' is \
                         not converted yet where '{gate}' is worked out as one gate: with a \
                         power that is not a whole number, or more controls than a gate has"
                    );
                    return Err(get_error(ErrorKind::Unsupported, duration.span, &message));
                }
                StatementKind::QuantumGate {
                    modifiers,
                    name,
                    arguments,
                    qubits,
                    ..
                } => {
                    let inner = Call {
                        span: statement.span,
                        modifiers,
                        name: Some(name),
                        arguments,
                        file: definition.file.as_deref(),
                    };
                    (inner, qubits)
                }
                StatementKind::QuantumPhase {
                    modifiers,
                    argument,
                    qubits,
                } => {
                    let inner = Call {
                        span: statement.span,
                        modifiers,
                        name: None,
                        arguments: std::slice::from_ref(argument),
                        file: definition.file.as_deref(),
                    };
                    (inner, qubits)
                }
                _ => continue,
            };
            let mut its_qubits = Vec::with_capacity(operands.len());
            for operand in operands {
                let Operand::Identifier(identifier) = operand else {
                    let message = "a qubit of a gate definition is not indexed";
                    return Err(invalid(statement.span, message));
                };
                let position = definition
                    .qubits
                    .iter()
                    .position(|qubit| *qubit == identifier.name);
                let Some(position) = position else {
                    let message =
                        format!("'{}' is not a qubit of the gate '{gate}'", identifier.name);
                    return Err(invalid(identifier.span, &message));
                };
                its_qubits.push(qubits[position].clone());
            }
            gates.extend(self.expand(&inner, &its_qubits, inside, levels)?);
            check_gate_count(gates.len(), call.span)?;
        }
        Ok(gates)
    }

    /// Adds gates that start at the same time, when all of `busy` are free; what is added next
    /// on any of them starts when all the gates have ended. Each names its own point, so that
    /// they start together however the schedule is compiled.
    fn add_together(&mut self, span: Span, busy: &[String], mut gates: Vec<GateOperation>) {
        if gates.len() == 1 {
            self.tracks
                .add(&mut self.schedule, Some(busy), gates.remove(0));
            return;
        }
        let name = format!("line {}, column {}", span.start_line, span.start_column + 1);
        let mut together = Schedule::new(&name, 1);
        for (index, gate) in gates.into_iter().enumerate() {
            let schedulable = together.add(gate);
            if index == 0 {
                schedulable.label = Some(FIRST_LABEL.to_owned());
            } else {
                schedulable.ref_op = Some(FIRST_LABEL.to_owned());
                schedulable.ref_pt = Some(ReferencePoint::Start);
                schedulable.ref_pt_new = Some(ReferencePoint::Start);
            }
        }
        self.tracks
            .add(&mut self.schedule, Some(busy), Operation::from(together));
    }
}

/// "1 qubit" or "2 qubits".
fn get_count(count: usize, one: &str, several: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { several })
}

/// The gate that an expression names, alone or as if it were called: a gate statement that
/// lacks its qubits parses as an expression.
fn get_gate_name(expression: &Expression) -> Option<&str> {
    let name = match &expression.kind {
        ExpressionKind::Identifier { name } => name,
        ExpressionKind::FunctionCall { name, .. } => &name.name,
        _ => return None,
    };
    expand::get_counts(name).is_some().then_some(name.as_str())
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

fn check_modifier_count(modifiers: &[QuantumGateModifier]) -> Result<()> {
    match modifiers.get(MAX_DEPTH) {
        Some(modifier) => {
            let message = format!("a gate with more than {MAX_DEPTH} modifiers");
            Err(get_error(ErrorKind::Unsupported, modifier.span, &message))
        }
        None => Ok(()),
    }
}

fn check_gate_count(count: usize, span: Span) -> Result<()> {
    if count > MAX_GATES {
        let message = format!("the statement is more than {MAX_GATES} gates");
        return Err(get_error(ErrorKind::Unsupported, span, &message));
    }
    Ok(())
}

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

fn get_too_large(span: Option<Span>, max: u64) -> Error {
    let message = format!(
        "the program writes out more than {max} operations: its loops and subroutines are run \
         too many times, or it is too long"
    );
    match span {
        Some(span) => get_error(ErrorKind::Unsupported, span, &message),
        None => Error::new(ErrorKind::Unsupported, message),
    }
    .with_detail(Detail::TooManyOperations { max })
}

/// How many operations a schedule has, each one inside another counted too.
fn get_operation_count(schedule: &Schedule) -> u64 {
    fn get_count(operation: &Operation) -> u64 {
        1 + match operation {
            Operation::Schedule(schedule) => get_operation_count(schedule),
            Operation::Loop(operation) => get_count(&operation.body),
            Operation::Conditional(operation) => get_count(&operation.body),
            _ => 0,
        }
    }
    let operations = schedule.operations.iter();
    operations.map(|one| get_count(&one.operation)).sum()
}

fn get_modifier_name(modifier: GateModifierName) -> &'static str {
    match modifier {
        GateModifierName::Inv => "inv",
        GateModifierName::Pow => "pow",
        GateModifierName::Ctrl => "ctrl",
        GateModifierName::Negctrl => "negctrl",
    }
}

#[cold]
fn get_not_converted(span: Span, kind: &StatementKind) -> Error {
    let message = format!("{} is not converted yet", get_statement_name(kind));
    get_error(ErrorKind::Unsupported, span, &message)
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
