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

//! A circuit: its program, its registers, and what is added to it.

mod angles;
mod combining;
mod gates;
mod size;

use std::path::Path;

use qrace_control::qasm::ast::{Operand, Program, Statement, StatementKind, TimeUnit};
use qrace_control::{Error, ErrorKind, Result};

use crate::circuit::blocks::{has_calibration, has_end};
use crate::circuit::reading::{self, parse_with_sources};
use crate::circuit::sources::Sources;
use crate::circuit::syntax::{self, NOWHERE};
use crate::circuit::writing;
use crate::evaluator::{
    Evaluation, MAX_REGISTER_MEMBERS, Register, bind_inputs, check_inputs, evaluate,
    find_registers, get_input_names, get_size, get_standard_gate,
};

const VERSION: &str = "3.0";
const STANDARD_LIBRARY: &str = "stdgates.inc";
/// The names of the registers a new circuit has, and of the one `measure_all` adds.
const QUBITS_NAME: &str = "q";
const CLBITS_NAME: &str = "c";
const MEASURED_NAME: &str = "meas";

/// A quantum circuit: an OpenQASM 3 program, and the methods that add to it.
///
/// A qubit is the number of its place among the qubits the program declares, counted from 0,
/// and a bit that of its place among the bits. In a program that names hardware qubits, those
/// come first: `$3` is qubit 3.
#[derive(Debug, Clone)]
pub struct QuantumCircuit {
    program: Program,
    qregs: Vec<Register>,
    cregs: Vec<Register>,
    parameters: Vec<String>,
    sources: Sources,
    /// Whether the program has an `end`. Looked for once, and not each time a gate is added.
    has_end: bool,
    /// Whether the size of a register is an input that has no value, so that the registers
    /// are not known.
    has_unbound_size: bool,
}

// `impl PartialEq` says what `==` compares, as `__eq__` does in Python: two circuits are equal
// if their programs are, whatever text each was read from.
impl PartialEq for QuantumCircuit {
    fn eq(&self, other: &Self) -> bool {
        self.program == other.program
    }
}

impl QuantumCircuit {
    /// A circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
    /// `c`, with the gates of `stdgates.inc`. More of either than a program may have is refused.
    pub fn new(num_qubits: usize, num_clbits: usize) -> Result<Self> {
        let mut circuit = Self::get_empty();
        if num_qubits > 0 {
            circuit.add_quantum_register(num_qubits, QUBITS_NAME)?;
        }
        if num_clbits > 0 {
            circuit.add_classical_register(num_clbits, CLBITS_NAME)?;
        }
        Ok(circuit)
    }

    /// The circuit an OpenQASM 3 program is. All of the program is kept.
    ///
    /// An OpenQASM 2 program is read too: it is converted first, as [`convert_qasm2`](crate::convert_qasm2)
    /// does.
    pub fn from_qasm(text: &str) -> Result<Self> {
        let (program, sources) = parse_with_sources(text)?;
        Self::from_read(program, sources)
    }

    /// The circuit of an OpenQASM 3 program in a file. A file the program includes is read
    /// from beside it, and its statements are part of the circuit.
    pub fn from_qasm_file(path: &Path) -> Result<Self> {
        let (program, sources) = reading::read_program(path)?;
        Self::from_read(program, sources)
    }

    /// The circuit a syntax tree is.
    ///
    /// Where the size of a register is an input, `input int n; qubit[n] q;`, the circuit has no
    /// qubits and no bits until [`assign_parameters`](Self::assign_parameters) gives it one, and
    /// nothing is added to it before that.
    pub fn from_program(program: Program) -> Result<Self> {
        check_inputs(&program)?;
        let found = find_registers(&program)?;
        let has_unbound_size = found.is_none();
        let registers = found.unwrap_or_default();
        Ok(Self {
            has_end: has_end(&program.statements),
            has_unbound_size,
            parameters: get_input_names(&program),
            program,
            qregs: registers.qregs,
            cregs: registers.cregs,
            sources: Sources::default(),
        })
    }

    /// The circuit of instructions one after the other, on the qubits and bits of an
    /// evaluation: loops, variables and gate definitions are gone from its program.
    ///
    /// A gate that `stdgates.inc` has is written by its name, and any other as a `U` or a `swap`
    /// with controls. Hardware qubits, `$0`, are used without being declared, so the circuit has
    /// only those that an instruction is on.
    pub fn from_evaluation(evaluation: &Evaluation) -> Result<Self> {
        let mut program = Self::get_empty().program;
        program
            .statements
            .extend(writing::get_declarations(evaluation));
        for instruction in &evaluation.instructions {
            let statements = writing::get_statements(instruction, evaluation)?;
            program.statements.extend(statements);
        }
        Self::from_program(program)
    }

    /// The gates, measurements and other instructions the circuit's program comes to.
    pub fn evaluate(&self) -> Result<Evaluation> {
        evaluate(&self.program).map_err(|error| self.place_error(error))
    }

    /// A mistake found in the circuit's program, placed where it is in what the program was
    /// read from: in the file it included, or at its column before an OpenQASM 2 program was
    /// converted. `evaluate` and the functions that run or draw a circuit do this already.
    pub fn place_error(&self, error: Error) -> Error {
        self.sources.place(error)
    }

    /// The names of the circuit's parameters: the inputs of its program that are yet to be
    /// given a value, as `input float theta;`.
    pub fn parameters(&self) -> &[String] {
        &self.parameters
    }

    /// The circuit with parameters given values, by their names. The parameters it is not
    /// given stay parameters.
    pub fn assign_parameters(&self, values: &[(&str, f64)]) -> Result<Self> {
        let program = bind_inputs(&self.program, values)?;
        // A size may have been one of the values.
        let found = find_registers(&program).map_err(|error| self.place_error(error))?;
        let has_unbound_size = found.is_none();
        let registers = found.unwrap_or_default();
        Ok(Self {
            has_unbound_size,
            parameters: get_input_names(&program),
            program,
            qregs: registers.qregs,
            cregs: registers.cregs,
            sources: self.sources.clone(),
            has_end: self.has_end,
        })
    }

    /// The circuit as the text of an OpenQASM 3 program.
    pub fn to_qasm(&self) -> String {
        self.program.to_string()
    }

    /// The syntax tree of the circuit's program.
    pub fn get_program(&self) -> &Program {
        &self.program
    }

    /// Whether the program has a `cal` or a `defcal`, whose gates are the pulses it gives them.
    pub fn has_calibrations(&self) -> bool {
        has_calibration(&self.program.statements)
    }

    pub fn num_qubits(&self) -> usize {
        get_size(&self.qregs)
    }

    pub fn num_clbits(&self) -> usize {
        get_size(&self.cregs)
    }

    /// The quantum registers, in the order of their qubits.
    pub fn qregs(&self) -> &[Register] {
        &self.qregs
    }

    /// The classical registers, in the order of their bits.
    pub fn cregs(&self) -> &[Register] {
        &self.cregs
    }

    /// Adds `size` qubits under a name. They are numbered after the qubits there are.
    pub fn add_quantum_register(&mut self, size: usize, name: &str) -> Result<()> {
        self.check_sizes_are_known()?;
        self.check_is_new_register(size, name)?;
        check_fits(self.num_qubits(), size, name, "qubits")?;
        self.declare_qubits(get_register(size, name))
    }

    /// Adds `size` bits under a name. They are numbered after the bits there are.
    pub fn add_classical_register(&mut self, size: usize, name: &str) -> Result<()> {
        self.check_sizes_are_known()?;
        self.check_is_new_register(size, name)?;
        check_fits(self.num_clbits(), size, name, "bits")?;
        self.declare_clbits(get_register(size, name))
    }

    /// Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines.
    /// `params` are its angles, in radians. [`append_expressions`](Self::append_expressions) takes
    /// angles with parameters in them.
    pub fn append(&mut self, name: &str, params: &[f64], qubits: &[usize]) -> Result<()> {
        self.check_sizes_are_known()?;
        check_is_name(name)?;
        check_are_angles(name, params)?;
        check_are_distinct(name, qubits)?;
        check_counts(name, params.len(), qubits.len())?;
        let operands = get_operands(&self.qregs, qubits)?;
        self.add(syntax::get_gate(name, params, operands))
    }

    /// Measures a qubit into a bit.
    pub fn measure(&mut self, qubit: usize, clbit: usize) -> Result<()> {
        self.check_sizes_are_known()?;
        let qubit = get_operand(&self.qregs, qubit, "qubit")?;
        let clbit = get_operand(&self.cregs, clbit, "bit")?;
        self.add(syntax::get_measurement(qubit, Some(clbit)))
    }

    /// Measures every qubit into a new register of bits, `meas`, after a barrier.
    pub fn measure_all(&mut self) -> Result<()> {
        self.check_sizes_are_known()?;
        let num_qubits = self.num_qubits();
        if num_qubits == 0 {
            return Err(get_invalid("the circuit has no qubits to measure"));
        }
        let first_clbit = self.num_clbits();
        self.add_classical_register(num_qubits, MEASURED_NAME)?;
        self.barrier(&[])?;
        for qubit in 0..num_qubits {
            self.measure(qubit, first_clbit + qubit)?;
        }
        Ok(())
    }

    /// Puts a qubit back to 0.
    pub fn reset(&mut self, qubit: usize) -> Result<()> {
        self.check_sizes_are_known()?;
        let qubit = get_operand(&self.qregs, qubit, "qubit")?;
        self.add(syntax::get_reset(qubit))
    }

    /// Keeps what is before it on these qubits apart from what is after it, in a drawing and
    /// when gates are merged. With no qubits, it is on all of them.
    pub fn barrier(&mut self, qubits: &[usize]) -> Result<()> {
        self.check_sizes_are_known()?;
        let operands = get_operands(&self.qregs, qubits)?;
        self.add(syntax::get_barrier(operands))
    }

    /// Makes qubits wait: `delay(100.0, &[0], "ns")`. The unit is `ns`, `us`, `ms` or `s`.
    /// With no qubits, all of them wait.
    pub fn delay(&mut self, duration: f64, qubits: &[usize], unit: &str) -> Result<()> {
        self.check_sizes_are_known()?;
        if !(duration.is_finite() && duration >= 0.0) {
            let message = format!("a delay lasts 0 or more, and not {duration}");
            return Err(get_invalid(message));
        }
        let unit = get_time_unit(unit)?;
        let operands = get_operands(&self.qregs, qubits)?;
        self.add(syntax::get_delay(duration, unit, operands))
    }

    fn get_empty() -> Self {
        let program = Program {
            span: NOWHERE,
            statements: vec![syntax::get_include(STANDARD_LIBRARY)],
            version: Some(VERSION.to_owned()),
        };
        Self {
            program,
            qregs: Vec::new(),
            cregs: Vec::new(),
            parameters: Vec::new(),
            sources: Sources::default(),
            has_end: false,
            has_unbound_size: false,
        }
    }

    /// The circuit of a program that was read, which keeps where its text came from.
    fn from_read(program: Program, sources: Sources) -> Result<Self> {
        match Self::from_program(program) {
            Ok(circuit) => Ok(Self { sources, ..circuit }),
            Err(error) => Err(sources.place(error)),
        }
    }

    fn declare_qubits(&mut self, register: Register) -> Result<()> {
        self.add(syntax::get_qubit_declaration(&register))?;
        self.qregs.push(register);
        Ok(())
    }

    fn declare_clbits(&mut self, register: Register) -> Result<()> {
        self.add(syntax::get_bit_declaration(&register))?;
        self.cregs.push(register);
        Ok(())
    }

    /// Adds a statement at the end of the program, which has to be reached.
    fn add(&mut self, statement: Statement) -> Result<()> {
        if self.has_end {
            return Err(get_invalid(
                "the program of the circuit has an 'end', and what is added after it would not \
                 be done",
            ));
        }
        self.program.statements.push(statement);
        Ok(())
    }

    /// Refuses to add to a circuit whose registers are not known yet.
    pub(crate) fn check_sizes_are_known(&self) -> Result<()> {
        if !self.has_unbound_size {
            return Ok(());
        }
        Err(get_invalid(
            "a register of the circuit has a size that is an input: give it a value before \
             adding to the circuit",
        ))
    }

    fn check_is_new_register(&self, size: usize, name: &str) -> Result<()> {
        check_is_name(name)?;
        if size == 0 {
            return Err(get_invalid(format!(
                "the register '{name}' needs 1 member or more"
            )));
        }
        let registers = self.qregs.iter().chain(&self.cregs);
        for register in registers {
            if register.name == name {
                return Err(get_invalid(format!(
                    "the circuit has a register '{name}' already"
                )));
            }
        }
        if get_standard_gate(name).is_some() && includes_standard_library(&self.program) {
            return Err(get_invalid(format!(
                "'{name}' is a gate of \"{STANDARD_LIBRARY}\", and cannot be the name of a register"
            )));
        }
        if syntax::get_declared_names(&self.program).contains(&name) {
            return Err(get_invalid(format!(
                "the program of the circuit uses the name '{name}' already"
            )));
        }
        Ok(())
    }
}

/// The qubit or bit of a number, as the program names it: `q[1]`.
pub(crate) fn get_operand(registers: &[Register], number: usize, kind: &str) -> Result<Operand> {
    let mut first = 0;
    for register in registers {
        let place = number - first;
        if place < register.size {
            return Ok(syntax::get_member(register, place));
        }
        first += register.size;
    }
    let message = format!("there is no {kind} {number}: the circuit has {first}");
    Err(get_invalid(message))
}

/// Qubits as the program names them.
pub(crate) fn get_operands(qregs: &[Register], qubits: &[usize]) -> Result<Vec<Operand>> {
    let mut operands = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        operands.push(get_operand(qregs, *qubit, "qubit")?);
    }
    Ok(operands)
}

/// Refuses a register that gives a circuit more qubits, or more bits, than a program may have.
fn check_fits(count: usize, size: usize, name: &str, members: &str) -> Result<()> {
    // `saturating_add` stops at the largest number in place of wrapping round to a small one.
    if count.saturating_add(size) <= MAX_REGISTER_MEMBERS {
        return Ok(());
    }
    Err(get_invalid(format!(
        "a circuit has {MAX_REGISTER_MEMBERS} {members} at most, and the register '{name}' of \
         {size} gives it more"
    )))
}

fn get_register(size: usize, name: &str) -> Register {
    Register {
        name: name.to_owned(),
        size,
        is_indexed: true,
    }
}

/// The unit of time a name is of: `ns`, `us`, `ms` or `s`.
fn get_time_unit(unit: &str) -> Result<TimeUnit> {
    match unit {
        "ns" => Ok(TimeUnit::Ns),
        "us" => Ok(TimeUnit::Us),
        "ms" => Ok(TimeUnit::Ms),
        "s" => Ok(TimeUnit::S),
        _ => {
            let message = format!("a delay is in ns, us, ms or s, and not in '{unit}'");
            Err(get_invalid(message))
        }
    }
}

/// Whether a program includes the gates of `stdgates.inc`.
fn includes_standard_library(program: &Program) -> bool {
    program.statements.iter().any(|statement| {
        matches!(&statement.kind, StatementKind::Include { filename } if filename == STANDARD_LIBRARY)
    })
}

/// A name a program can declare: letters, digits and `_`, not starting with a digit.
fn check_is_name(name: &str) -> Result<()> {
    if syntax::is_name(name) {
        return Ok(());
    }
    Err(get_invalid(format!(
        "'{name}' is not a name a program can use"
    )))
}

fn check_are_angles(gate: &str, params: &[f64]) -> Result<()> {
    for param in params {
        if !param.is_finite() {
            let message = format!("the gate '{gate}' is given {param}, which is no angle");
            return Err(get_invalid(message));
        }
    }
    Ok(())
}

fn check_are_distinct(gate: &str, qubits: &[usize]) -> Result<()> {
    for (place, qubit) in qubits.iter().enumerate() {
        if qubits[..place].contains(qubit) {
            let message = format!("the gate '{gate}' is on qubit {qubit} twice");
            return Err(get_invalid(message));
        }
    }
    Ok(())
}

/// A standard gate is checked here. A gate the program defines is checked when the program is
/// evaluated, which is when its definition is read.
fn check_counts(name: &str, param_count: usize, qubit_count: usize) -> Result<()> {
    let Some(gate) = get_standard_gate(name) else {
        return Ok(());
    };
    if param_count == gate.num_params && qubit_count == gate.num_qubits {
        return Ok(());
    }
    let message = format!(
        "the gate '{name}' takes {} angles and {} qubits, and is given {param_count} and \
         {qubit_count}",
        gate.num_params, gate.num_qubits
    );
    Err(get_invalid(message))
}

fn get_invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
