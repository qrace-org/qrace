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

//! Walks the statements of a program, and writes down what they do.

mod array_arguments;
mod arrays;
mod bit_functions;
mod branches;
mod declarations;
mod expressions;
mod flow;
mod quantum;
mod ranges;
mod subroutines;
mod timing;
mod variable_bits;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use qrace_control::Result;
use qrace_control::qasm::ast::{
    ClassicalType, ClassicalTypeKind, IOKeyword, Program, Span, Statement, StatementKind,
    SubroutineArgument,
};

use crate::evaluator::device::Device;
use crate::evaluator::errors::{get_invalid, get_unsupported};
use crate::evaluator::evaluation::{Evaluation, Instruction, Register, Registers};
use crate::evaluator::hardware_qubits::count_hardware_qubits;
use crate::evaluator::roundings::{RoundingMode, Roundings};
use crate::evaluator::scopes::Scopes;
use crate::evaluator::standard_gates::STANDARD_GATES;
use crate::evaluator::values::Value;

/// The most qubits a program may have, and the most bits.
pub const MAX_REGISTER_MEMBERS: usize = 1 << 16;

/// The most numbers that the arrays a program takes as inputs are given by, all together.
const MAX_INPUT_VALUES: usize = 1 << 16;

/// How deep a gate may apply gates that apply gates, and a subroutine call subroutines. One
/// that applies or calls itself stops here.
const MAX_DEPTH: usize = 64;
const STANDARD_LIBRARY: &str = "stdgates.inc";

/// What a program comes to: the gates, measurements, resets and barriers it does, in order.
///
/// Its loops are run, its gate definitions are opened down to the gates of `stdgates.inc`, and
/// its constants and variables are worked out. An `if` or a `switch` on what it measures comes to
/// a [`Branch`](crate::evaluator::Branch). What else depends on a measurement, as a `while` or an
/// angle, is `Unsupported`: such a program is run with a [`Runner`].
pub fn evaluate(program: &Program) -> Result<Evaluation> {
    evaluate_with_limits(program, Limits::default())
}

/// Does as [`evaluate`], and gives how the program rounded its angles too, for [`evaluate_moved`].
pub fn evaluate_and_note_roundings(program: &Program) -> Result<(Evaluation, Roundings)> {
    let mut evaluator = Evaluator::new(None);
    evaluator.is_branching = true;
    evaluator.rounding_mode = RoundingMode::Note(Roundings::default());
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    evaluator.run_program(&program.statements)?;
    let roundings = match std::mem::replace(&mut evaluator.rounding_mode, RoundingMode::Round) {
        RoundingMode::Note(roundings) => roundings,
        _ => Roundings::default(),
    };
    Ok((evaluator.into_evaluation(), roundings))
}

/// Does as [`evaluate`] for a program whose inputs moved a little since `earlier` was noted. An
/// `angle[20]` moves with them from the step it was at, and does not wait for the next step.
pub fn evaluate_moved(program: &Program, earlier: &Roundings) -> Result<Evaluation> {
    let mut evaluator = Evaluator::new(None);
    evaluator.is_branching = true;
    evaluator.rounding_mode = RoundingMode::MoveFrom { earlier, next: 0 };
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    evaluator.run_program(&program.statements)?;
    evaluator.rounding_mode.check_went_the_same_way()?;
    Ok(evaluator.into_evaluation())
}

/// Does as [`evaluate`] for a program of at most `max_instructions`, with as many places at most
/// where it goes one of two ways. It stops at the first one more.
pub fn evaluate_within(program: &Program, max_instructions: usize) -> Result<Evaluation> {
    let limits = Limits {
        instructions: max_instructions,
        forks: max_instructions,
        ..Limits::default()
    };
    evaluate_with_limits(program, limits)
}

/// Does as [`evaluate`] for a program that gives up to `max_steps` instructions, and runs its
/// loops, gates and subroutines as many times each. It stops at the first one more.
pub(crate) fn evaluate_briefly(program: &Program, max_steps: usize) -> Result<Evaluation> {
    let limits = Limits {
        instructions: max_steps,
        loop_passes: max_steps as u64,
        gate_applications: max_steps as u64,
        calls: max_steps as u64,
        forks: max_steps,
    };
    evaluate_with_limits(program, limits)
}

fn evaluate_with_limits(program: &Program, limits: Limits) -> Result<Evaluation> {
    let mut evaluator = Evaluator::new(None);
    evaluator.limits = limits;
    evaluator.is_branching = true;
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    evaluator.run_program(&program.statements)?;
    Ok(evaluator.into_evaluation())
}

/// What a program comes to where another has run before it on the same bits, which are then
/// anything at its start. Alone, a program starts with every bit 0.
pub fn evaluate_after_another(program: &Program) -> Result<Evaluation> {
    let mut evaluator = Evaluator::new(None);
    evaluator.is_branching = true;
    evaluator.first_clbit_value = None;
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    evaluator.run_program(&program.statements)?;
    Ok(evaluator.into_evaluation())
}

/// What a program comes to, if that is the same every time it runs. None for a program that
/// reads a bit it has measured, as `if (c) { x q; }` does.
pub fn evaluate_static(program: &Program) -> Result<Option<Evaluation>> {
    let mut evaluator = Evaluator::new(None);
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    match evaluator.run_program(&program.statements) {
        Ok(_) => Ok(Some(evaluator.into_evaluation())),
        Err(_) if evaluator.is_run_needed => Ok(None),
        Err(error) => Err(error),
    }
}

/// The qubits and the bits a program declares outside every block, without running it. It
/// succeeds on a program that [`evaluate`] does not support yet.
pub fn get_registers(program: &Program) -> Result<Registers> {
    let mut evaluator = Evaluator::new(None);
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    for statement in &program.statements {
        evaluator.run_if_declaration(statement)?;
    }
    Ok(Registers {
        qregs: evaluator.qregs,
        cregs: evaluator.cregs,
    })
}

/// The same as [`get_registers`], but none where a size of one needs an input that has no
/// value yet.
pub fn find_registers(program: &Program) -> Result<Option<Registers>> {
    let mut evaluator = Evaluator::new(None);
    evaluator.declare_hardware_qubits(count_hardware_qubits(program)?)?;
    for statement in &program.statements {
        match evaluator.run_if_declaration(statement) {
            Ok(()) => {}
            Err(_) if evaluator.is_input_needed => return Ok(None),
            Err(error) => return Err(error),
        }
    }
    Ok(Some(Registers {
        qregs: evaluator.qregs,
        cregs: evaluator.cregs,
    }))
}

/// The sizes of the arrays that are inputs, by their names: those that can be worked out
/// before the inputs have values.
///
/// A size that no array may have is refused, and so are inputs that take too many values in all.
pub(crate) fn get_input_array_sizes(program: &Program) -> Result<BTreeMap<String, Vec<usize>>> {
    let mut sizes = BTreeMap::new();
    if !program.statements.iter().any(is_input_array) {
        return Ok(sizes);
    }
    let mut evaluator = Evaluator::new(None);
    let mut value_count = 0;
    for statement in &program.statements {
        if let StatementKind::IODeclaration {
            io_identifier: IOKeyword::Input,
            classical_type,
            identifier,
        } = &statement.kind
            && let ClassicalTypeKind::ArrayType {
                base_type,
                dimensions,
            } = &classical_type.kind
        {
            evaluator.is_input_needed = false;
            match evaluator.get_array_sizes(dimensions) {
                Ok(dimensions) => {
                    value_count += count_values(base_type, &dimensions);
                    check_value_count(identifier.span, value_count)?;
                    sizes.insert(identifier.name.clone(), dimensions);
                }
                Err(_) if evaluator.is_input_needed => {}
                Err(error) => return Err(error),
            }
        }
        // Only the constants are wanted here: what else is wrong is told when it is run.
        let _ = evaluator.run_if_declaration(statement);
    }
    Ok(sizes)
}

/// How many numbers an input array is given by: two for each of its values that is `complex`.
fn count_values(base_type: &ClassicalType, sizes: &[usize]) -> usize {
    let value_count: usize = sizes.iter().product();
    match base_type.kind {
        ClassicalTypeKind::ComplexType { .. } => value_count * 2,
        _ => value_count,
    }
}

/// Refuses input arrays that take more numbers in all than a program may be given.
fn check_value_count(span: Span, value_count: usize) -> Result<()> {
    if value_count <= MAX_INPUT_VALUES {
        return Ok(());
    }
    let message = format!("the arrays that are inputs take {MAX_INPUT_VALUES} numbers at most");
    Err(get_unsupported(span, message))
}

/// Whether a statement declares an input that is an array.
fn is_input_array(statement: &Statement) -> bool {
    matches!(
        &statement.kind,
        StatementKind::IODeclaration {
            io_identifier: IOKeyword::Input,
            classical_type,
            ..
        } if matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. })
    )
}

/// How much a program may do before it is stopped, so that none runs without end or takes
/// all the memory there is.
#[derive(Debug, Clone, Copy)]
struct Limits {
    /// The most instructions a program may come to. A million of them take about 300 MB.
    instructions: usize,
    /// The most times the bodies of loops are run in all. A loop that never ends stops here.
    loop_passes: u64,
    /// The most times defined gates are applied in all. Gates that each apply others twice
    /// stop here.
    gate_applications: u64,
    /// The most times subroutines are called in all.
    calls: u64,
    /// The most times the program goes one of two ways by what is measured.
    forks: usize,
}

/// A program made ready to be run many times, each run on a device.
#[derive(Debug, Clone)]
pub struct Runner {
    program: Program,
    hardware_qubit_count: usize,
}

impl Runner {
    /// A runner of a program. An error if its qubits and bits cannot be worked out.
    pub fn new(program: &Program) -> Result<Self> {
        Ok(Self {
            program: program.clone(),
            hardware_qubit_count: count_hardware_qubits(program)?,
        })
    }

    /// Runs the program once. Its gates, measurements and resets are done on the device as
    /// the program reaches them, and what a measurement gave is in the bit it went into.
    /// Gives what each bit of the program was at its end.
    pub fn run(&self, device: &mut dyn Device) -> Result<Vec<bool>> {
        let mut evaluator = Evaluator::new(Some(device));
        evaluator.declare_hardware_qubits(self.hardware_qubit_count)?;
        evaluator.run_program(&self.program.statements)?;
        Ok(evaluator.get_clbit_values())
    }
}

/// What is known of a program at the statement being run.
///
/// `'device` is a lifetime: it says that the evaluator borrows its device, and so cannot be
/// kept longer than the device is.
struct Evaluator<'device> {
    /// What the program is run on. Without one, what the program does is written down.
    device: Option<&'device mut dyn Device>,
    limits: Limits,
    scopes: Scopes,
    qregs: Vec<Register>,
    cregs: Vec<Register>,
    /// What each bit is. None for a bit that was measured with no device to say what it gave.
    clbits: Vec<Option<bool>>,
    /// What each bit is before the program gives it a value.
    first_clbit_value: Option<bool>,
    /// Whether the program read a bit whose value only a run can tell.
    is_run_needed: bool,
    /// Whether an `if` on what is measured is written down with both its sides.
    is_branching: bool,
    /// What is done with an angle that is rounded to the steps its size gives it.
    rounding_mode: RoundingMode<'device>,
    /// The bit that was read last with only a run to give it a value.
    unknown_clbit: Option<usize>,
    /// How many forks are open, one inside a side of the other.
    fork_depth: usize,
    /// How many forks there were in all.
    forks: usize,
    /// The gates the program defines, by name. `Rc` is a shared pointer: a copy of it is a
    /// second pointer to the same definition, and not a copy of the gate's body.
    definitions: BTreeMap<String, Rc<Definition>>,
    /// The subroutines the program defines, by name.
    subroutines: BTreeMap<String, Rc<Subroutine>>,
    /// The names a `defcal` gives pulses to.
    calibrated: BTreeSet<String>,
    /// The inputs, and the constants worked out of them, that are seen while only the qubits and bits are
    /// read. They have no value then, and a size that needs one is refused in words that say so.
    inputs_without_value: BTreeSet<String>,
    /// The arrays among the inputs that are seen then. A size cannot be read from one.
    input_arrays: BTreeSet<String>,
    /// Whether an input without a value was read.
    is_input_needed: bool,
    instructions: Vec<Instruction>,
    /// How many instructions were written down so far, those within branches among them.
    instruction_count: usize,
    /// How many times a subroutine changed an array it was given.
    array_changes: usize,
    /// What gates under modifiers come to before their modifiers change it: one list for
    /// each such gate being worked out, the innermost last.
    recordings: Vec<Vec<Instruction>>,
    has_standard_library: bool,
    /// How many gate definitions are being applied, one inside the other.
    gate_depth: usize,
    /// How many loops are being run, one inside the other.
    loop_depth: usize,
    /// How many times the bodies of loops were run so far.
    loop_passes: u64,
    /// How many times defined gates were applied so far.
    gate_applications: u64,
    /// How many subroutines are being run, one called by the other.
    call_depth: usize,
    /// How many times subroutines were called so far.
    calls: u64,
    /// What the `return` that was just run gave, until the call takes it.
    returned: Option<Value>,
    /// Whether an `end` in a subroutine has ended the program.
    has_ended: bool,
    /// Whether a condition is being asked for each value of the bits it reads.
    is_asking: bool,
}

/// A subroutine a program defines: `def name(arguments) -> return_type { body }`.
#[derive(Debug, Clone)]
struct Subroutine {
    arguments: Vec<SubroutineArgument>,
    return_type: Option<ClassicalType>,
    body: Vec<Statement>,
}

/// A gate a program defines: `gate name(params) qubits { body }`.
#[derive(Debug, Clone)]
struct Definition {
    params: Vec<String>,
    qubits: Vec<String>,
    body: Vec<Statement>,
}

/// What comes after a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// The statement after it.
    Next,
    /// What follows the loop it is in: `break`.
    Break,
    /// The next pass of the loop it is in: `continue`.
    Continue,
    /// What follows the call of the subroutine it is in: `return`.
    Return,
    /// Nothing: `end`.
    End,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            instructions: 1_000_000,
            loop_passes: 100_000_000,
            gate_applications: 1_000_000,
            calls: 1_000_000,
            forks: 100_000_000,
        }
    }
}

impl<'device> Evaluator<'device> {
    fn new(device: Option<&'device mut dyn Device>) -> Self {
        Self {
            limits: Limits::default(),
            device,
            scopes: Scopes::new(),
            qregs: Vec::new(),
            cregs: Vec::new(),
            clbits: Vec::new(),
            first_clbit_value: Some(false),
            is_run_needed: false,
            is_branching: false,
            rounding_mode: RoundingMode::Round,
            unknown_clbit: None,
            fork_depth: 0,
            forks: 0,
            definitions: BTreeMap::new(),
            subroutines: BTreeMap::new(),
            calibrated: BTreeSet::new(),
            inputs_without_value: BTreeSet::new(),
            input_arrays: BTreeSet::new(),
            is_input_needed: false,
            instructions: Vec::new(),
            instruction_count: 0,
            array_changes: 0,
            recordings: Vec::new(),
            has_standard_library: false,
            gate_depth: 0,
            loop_depth: 0,
            loop_passes: 0,
            gate_applications: 0,
            call_depth: 0,
            calls: 0,
            returned: None,
            has_ended: false,
            is_asking: false,
        }
    }

    fn into_evaluation(self) -> Evaluation {
        Evaluation {
            qregs: self.qregs,
            cregs: self.cregs,
            instructions: self.instructions,
        }
    }

    /// What each bit is now. A bit measured with no device is given as 0.
    fn get_clbit_values(&self) -> Vec<bool> {
        self.clbits
            .iter()
            .map(|value| value.unwrap_or(false))
            .collect()
    }

    /// Runs all of a program, or as much of it as there is before an `end`.
    fn run_program(&mut self, statements: &[Statement]) -> Result<()> {
        match self.run_statements(statements) {
            Err(_) if self.has_ended => Ok(()),
            Err(error) => Err(error),
            Ok(_) => Ok(()),
        }
    }

    /// Runs statements in order, until one sends the program elsewhere.
    fn run_statements(&mut self, statements: &[Statement]) -> Result<Flow> {
        for statement in statements {
            let flow = self.run_statement(statement)?;
            if flow != Flow::Next {
                return Ok(flow);
            }
        }
        Ok(Flow::Next)
    }

    fn run_statement(&mut self, statement: &Statement) -> Result<Flow> {
        let span = statement.span;
        match &statement.kind {
            StatementKind::Include { filename } => self.include(span, filename)?,
            StatementKind::QubitDeclaration { qubit, size } => {
                self.declare_qubits(qubit, size.as_ref())?;
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.declare_variable(classical_type, identifier, init_expression.as_ref())?,
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => self.declare_constant(classical_type, identifier, init_expression)?,
            StatementKind::ClassicalAssignment { lvalue, op, rvalue } => {
                self.assign(lvalue, *op, rvalue)?;
            }
            StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                body,
            } => self.define_gate(name, arguments, qubits, body)?,
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            } => {
                if let Some(duration) = duration {
                    self.check_duration(duration)?;
                }
                self.apply_gate(span, modifiers, name, arguments, qubits)?;
            }
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                qubits,
            } => self.add_global_phase(span, modifiers, argument, qubits)?,
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.measure(span, measure, target.as_ref())?;
            }
            StatementKind::QuantumReset { qubits } => self.reset(span, qubits)?,
            StatementKind::QuantumBarrier { qubits } => self.add_barrier(span, qubits)?,
            StatementKind::ExpressionStatement { expression } => {
                self.run_expression(expression)?;
            }
            StatementKind::CompoundStatement { statements } => return self.run_block(statements),
            StatementKind::Box { duration, body } => {
                if let Some(duration) = duration {
                    self.check_duration(duration)?;
                }
                return self.run_block(body);
            }
            StatementKind::BranchingStatement {
                condition,
                if_block,
                else_block,
            } => return self.run_if(condition, if_block, else_block),
            StatementKind::WhileLoop {
                while_condition,
                block,
            } => return self.run_while(span, while_condition, block),
            StatementKind::ForInLoop {
                classical_type,
                identifier,
                set_declaration,
                block,
            } => return self.run_for(classical_type, identifier, set_declaration, block),
            StatementKind::SwitchStatement {
                target,
                cases,
                default,
            } => return self.run_switch(target, cases, default.as_ref()),
            StatementKind::BreakStatement => return self.leave_loop(span, Flow::Break),
            StatementKind::ContinueStatement => return self.leave_loop(span, Flow::Continue),
            StatementKind::EndStatement => return Ok(Flow::End),
            // The tree keeps these for whoever plays pulses. To a circuit they do nothing.
            StatementKind::Pragma { .. }
            | StatementKind::QuantumNop { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::CalibrationStatement { .. } => {}
            StatementKind::CalibrationDefinition { name, .. } => {
                self.calibrated.insert(name.name.clone());
            }
            StatementKind::ExternDeclaration { .. } => return refuse(span, "an extern"),
            StatementKind::IODeclaration {
                io_identifier,
                classical_type,
                identifier,
            } => self.declare_input_or_output(*io_identifier, classical_type, identifier)?,
            StatementKind::SubroutineDefinition {
                name,
                arguments,
                body,
                return_type,
            } => self.define_subroutine(name, arguments, return_type.as_ref(), body)?,
            StatementKind::ReturnStatement { expression } => {
                return self.run_return(span, expression.as_ref());
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                self.delay(span, duration, qubits)?;
            }
            StatementKind::AliasStatement { target, value } => self.declare_alias(target, value)?,
        }
        Ok(Flow::Next)
    }

    /// Declares what a statement declares, if it is a qubit, a bit or a constant.
    fn run_if_declaration(&mut self, statement: &Statement) -> Result<()> {
        match &statement.kind {
            StatementKind::QubitDeclaration { qubit, size } => {
                self.declare_qubits(qubit, size.as_ref())
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                ..
            } => self.declare_if_clbits(classical_type, identifier),
            StatementKind::IODeclaration {
                io_identifier: IOKeyword::Output,
                classical_type,
                identifier,
            } => self.declare_if_clbits(classical_type, identifier),
            StatementKind::IODeclaration {
                io_identifier: IOKeyword::Input,
                classical_type,
                identifier,
            } => {
                if matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. }) {
                    self.input_arrays.insert(identifier.name.clone());
                } else {
                    self.inputs_without_value.insert(identifier.name.clone());
                }
                Ok(())
            }
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let was_needed = std::mem::replace(&mut self.is_input_needed, false);
                // A constant that is not worked out is missed only by a size that uses it, and
                // that size is then refused by name. One that needs an input is as an input.
                let declared = self.declare_constant(classical_type, identifier, init_expression);
                if declared.is_err() && self.is_input_needed {
                    self.inputs_without_value.insert(identifier.name.clone());
                }
                self.is_input_needed = was_needed;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Whether the program gave a name to a gate, a subroutine or anything else so far.
    fn is_named(&self, name: &str) -> bool {
        self.definitions.contains_key(name)
            || self.subroutines.contains_key(name)
            || self.scopes.get(name).is_some()
    }

    fn include(&mut self, span: Span, filename: &str) -> Result<()> {
        if filename != STANDARD_LIBRARY {
            let message = format!(
                "the file \"{filename}\" is not here to include: a program read from its file \
                 has the files beside it"
            );
            return Err(get_unsupported(span, message));
        }
        for gate in STANDARD_GATES {
            if self.is_named(gate.name) {
                let message = format!(
                    "\"{STANDARD_LIBRARY}\" has a gate '{}', which is something else in the program \
                     already",
                    gate.name
                );
                return Err(get_invalid(span, message));
            }
        }
        self.has_standard_library = true;
        Ok(())
    }

    /// Does an instruction on the device, or writes it down as the next the program does if
    /// there is none. A measurement is not done here: see `measure_qubit`.
    fn perform(&mut self, span: Span, instruction: Instruction) -> Result<()> {
        // A gate under modifiers is being worked out: its modifiers change this first.
        if let Some(recording) = self.recordings.last_mut() {
            return push_within(recording, self.limits.instructions, span, instruction);
        }
        let Some(device) = self.device.as_mut() else {
            return self.write_down(span, instruction);
        };
        match &instruction {
            Instruction::Gate(gate) => device.apply(gate),
            Instruction::GlobalPhase { angle } => device.add_phase(*angle),
            Instruction::Reset { qubit } => device.reset(*qubit),
            Instruction::Delay { qubits, seconds } => device.delay(qubits, *seconds),
            Instruction::Measure { .. }
            | Instruction::Barrier { .. }
            | Instruction::SetClbit { .. }
            | Instruction::Branch(_) => {}
        }
        Ok(())
    }

    fn write_down(&mut self, span: Span, instruction: Instruction) -> Result<()> {
        check_count(self.instruction_count, self.limits.instructions, span)?;
        self.instruction_count += 1;
        self.instructions.push(instruction);
        Ok(())
    }
}

/// Adds an instruction to a list that may have `limit` of them.
fn push_within(
    instructions: &mut Vec<Instruction>,
    limit: usize,
    span: Span,
    instruction: Instruction,
) -> Result<()> {
    check_count(instructions.len(), limit, span)?;
    instructions.push(instruction);
    Ok(())
}

/// Refuses one more instruction where there are as many as there may be.
fn check_count(count: usize, limit: usize, span: Span) -> Result<()> {
    if count < limit {
        return Ok(());
    }
    let message = format!("the program comes to more than {limit} instructions");
    Err(get_unsupported(span, message))
}

/// The error for a statement of the language that this evaluator does not run yet.
fn refuse<T>(span: Span, what: &str) -> Result<T> {
    Err(get_unsupported(
        span,
        format!("{what} is not evaluated yet"),
    ))
}

#[cfg(test)]
mod tests {
    use qrace_control::ErrorKind;

    use super::*;

    /// How many instructions a program comes to within some limits, or why it is stopped.
    fn count_within(limits: Limits, text: &str) -> Result<usize> {
        let program = qrace_control::qasm::parse(text).expect("a program that parses");
        Ok(evaluate_with_limits(&program, limits)?.instructions.len())
    }

    fn get_small_limits() -> Limits {
        Limits {
            instructions: 5,
            loop_passes: 20,
            gate_applications: 10,
            calls: 10,
            forks: 3,
        }
    }

    fn get_stop(text: &str) -> String {
        let stop = count_within(get_small_limits(), text).expect_err("a program that is stopped");
        assert_eq!(stop.kind, ErrorKind::Unsupported, "{text}");
        stop.message
    }

    #[test]
    fn a_program_within_its_limits_is_evaluated() {
        let program = "qubit q; gate g a { x a; } for int i in [0:4] { g q; }";

        assert_eq!(count_within(get_small_limits(), program).unwrap(), 5);
    }

    #[test]
    fn a_program_of_too_many_instructions_is_stopped() {
        let program = "qubit q; for int i in [0:5] { x q; }";

        assert_eq!(
            get_stop(program),
            "the program comes to more than 5 instructions"
        );
    }

    #[test]
    fn a_loop_that_never_ends_is_stopped() {
        let message = "the loops of the program run more than 20 times: one of them may never end";

        assert_eq!(get_stop("while (true) { }"), message);
        // A range of a hundred billion numbers is counted and never listed.
        assert_eq!(get_stop("for int i in [0:99999999999] { }"), message);
    }

    #[test]
    fn gates_that_each_apply_others_twice_are_stopped() {
        let program = "
            qubit q;
            gate g0 a { }
            gate g1 a { g0 a; g0 a; }
            gate g2 a { g1 a; g1 a; }
            gate g3 a { g2 a; g2 a; }
            g3 q;
        ";

        assert_eq!(
            get_stop(program),
            "the program applies the gates it defines more than 10 times"
        );
    }

    #[test]
    fn a_program_that_goes_one_of_two_ways_too_often_is_stopped() {
        let program = "qubit q; bit c; c = measure q; for int i in [0:3] { if (c) { } }";

        assert_eq!(
            get_stop(program),
            "the program goes one of two ways more than 3 times"
        );
    }
}
