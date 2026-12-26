// This code is part of alqontrol.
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

//! Qubits, bits, variables, constants and gates: what gives a name its meaning.

use std::rc::Rc;

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, AssignmentOperator, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression,
    IOKeyword, Identifier, Measurement, Operand, Span, Statement,
};

use crate::errors::{NOWHERE, get_invalid, get_unsupported};
use crate::evaluation::{Register, get_size};
use crate::evaluator::{Definition, Evaluator, MAX_REGISTER_MEMBERS, STANDARD_LIBRARY, refuse};
use crate::scopes::{Binding, Members};
use crate::standard_gates::get_standard_gate;
use crate::values::{self, Value, ValueType};

/// The gate every program has without a file: it is no gate of `stdgates.inc`, and is never
/// defined.
const BUILT_IN_GATE: &str = "U";

impl Evaluator<'_> {
    /// Makes a qubit of each hardware qubit, so that `$3` is qubit 3.
    pub(super) fn declare_hardware_qubits(&mut self, count: usize) -> Result<()> {
        check_fits(NOWHERE, count)?;
        for number in 0..count {
            let name = format!("${number}");
            let members = add_register(&mut self.qregs, NOWHERE, &name, None)?;
            self.scopes.declare(&name, Binding::Qubits(members));
        }
        Ok(())
    }

    /// `qubit[size] name;`
    pub(super) fn declare_qubits(
        &mut self,
        name: &Identifier,
        size: Option<&Expression>,
    ) -> Result<()> {
        if !self.scopes.is_outermost() {
            let message = "qubits are declared outside every block and gate";
            return Err(get_invalid(name.span, message));
        }
        let size = self.get_register_size(size)?;
        let members = add_register(&mut self.qregs, name.span, &name.name, size)?;
        self.declare(name, Binding::Qubits(members))
    }

    /// `int name = value;`, or a variable of another type.
    ///
    /// Bits declared outside every block are what the program measures out, and are kept
    /// apart. Bits a block declares are a variable like any other.
    pub(super) fn declare_variable(
        &mut self,
        classical_type: &ClassicalType,
        name: &Identifier,
        initial: Option<&ast::Value>,
    ) -> Result<()> {
        self.check_is_outside_gates(name.span, "a variable is declared")?;
        if classical_type.kind == ClassicalTypeKind::DurationType {
            return self.declare_duration(name, initial, false);
        }
        if let ClassicalTypeKind::ArrayType {
            base_type,
            dimensions,
        } = &classical_type.kind
        {
            return self.declare_array(name, base_type, dimensions, initial);
        }
        if let ClassicalTypeKind::BitType { size } = &classical_type.kind
            && self.scopes.is_outermost()
        {
            self.declare_clbits(name, size.as_deref())?;
            return self.give_new_clbits(name, initial);
        }
        let value_type = self.get_declared_type(classical_type)?;
        let value = match initial {
            Some(initial) => Some(self.get_initial_value(initial, value_type)?),
            None => get_starting_value(value_type),
        };
        self.declare(name, Binding::Variable { value_type, value })
    }

    /// The bits a declaration makes, if it is one of bits outside every block.
    pub(super) fn declare_if_clbits(
        &mut self,
        classical_type: &ClassicalType,
        name: &Identifier,
    ) -> Result<()> {
        match &classical_type.kind {
            ClassicalTypeKind::BitType { size } => self.declare_clbits(name, size.as_deref()),
            _ => Ok(()),
        }
    }

    /// `output int name;` is a variable, or bits, that a run gives back. `input int name;` is
    /// a constant that is given a value before the program is run, with `bind_inputs`.
    pub(super) fn declare_input_or_output(
        &mut self,
        keyword: IOKeyword,
        classical_type: &ClassicalType,
        name: &Identifier,
    ) -> Result<()> {
        match keyword {
            IOKeyword::Output => self.declare_variable(classical_type, name, None),
            IOKeyword::Input => {
                let message = format!(
                    "the input '{}' has no value: it is given one before the program is run",
                    name.name
                );
                Err(get_invalid(name.span, message))
            }
        }
    }

    /// `const int name = value;`
    pub(super) fn declare_constant(
        &mut self,
        classical_type: &ClassicalType,
        name: &Identifier,
        initial: &ast::Value,
    ) -> Result<()> {
        self.check_is_outside_gates(name.span, "a constant is declared")?;
        if classical_type.kind == ClassicalTypeKind::DurationType {
            return self.declare_duration(name, Some(initial), true);
        }
        if let ClassicalTypeKind::ArrayType {
            base_type,
            dimensions,
        } = &classical_type.kind
        {
            return self.declare_array(name, base_type, dimensions, Some(initial));
        }
        let value_type = self.get_declared_type(classical_type)?;
        let value = self.get_initial_value(initial, value_type)?;
        self.declare(name, Binding::Constant(value))
    }

    /// `name = value;`, or `name += value;` and the like.
    pub(super) fn assign(
        &mut self,
        target: &Operand,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        if self.is_clbits_target(target) {
            return self.assign_clbits(target, op, value);
        }
        if self.is_duration_target(target) {
            return self.assign_duration(target, op, value);
        }
        let name = match target {
            Operand::Identifier(name) => name,
            Operand::IndexedIdentifier(indexed) if self.is_array_name(&indexed.name.name) => {
                return self.assign_array_member(indexed, op, value);
            }
            Operand::IndexedIdentifier(_) => {
                return refuse(value.span, "an assignment to a member of a variable");
            }
        };
        let given = self.get_value(value)?;
        let (value_type, old) = self.get_variable(name)?;
        let new = combine(name, old, op, given, value_type)?;
        let fitted =
            values::fit(new, value_type).map_err(|fault| get_invalid(value.span, fault))?;
        self.set_variable(name, fitted);
        Ok(())
    }

    /// `gate name(params) qubits { body }`
    pub(super) fn define_gate(
        &mut self,
        name: &Identifier,
        params: &[Identifier],
        qubits: &[Identifier],
        body: &[Statement],
    ) -> Result<()> {
        if !self.scopes.is_outermost() {
            return Err(get_invalid(
                name.span,
                "gates are defined outside every block",
            ));
        }
        self.check_gate_name_is_free(name)?;
        let definition = Definition {
            params: get_names_of(params),
            qubits: get_names_of(qubits),
            body: body.to_vec(),
        };
        self.definitions
            .insert(name.name.clone(), Rc::new(definition));
        Ok(())
    }

    /// Gives a name its meaning where the program is, unless it has one there.
    pub(super) fn declare(&mut self, name: &Identifier, binding: Binding) -> Result<()> {
        if self.scopes.is_outermost() {
            self.check_is_no_gate_or_subroutine(name)?;
        }
        if self.scopes.declare(&name.name, binding) {
            return Ok(());
        }
        let message = format!("'{}' is declared already", name.name);
        Err(get_invalid(name.span, message))
    }

    /// Refuses a name that a gate or a subroutine of the program has. A name inside a block
    /// may hide one, as it may hide a variable.
    pub(super) fn check_is_no_gate_or_subroutine(&self, name: &Identifier) -> Result<()> {
        let message = if self.definitions.contains_key(&name.name) {
            format!("'{}' is a gate already", name.name)
        } else if self.subroutines.contains_key(&name.name) {
            format!("'{}' is a subroutine already", name.name)
        } else {
            return Ok(());
        };
        Err(get_invalid(name.span, message))
    }

    pub(super) fn check_is_outside_gates(&self, span: Span, what: &str) -> Result<()> {
        if self.gate_depth == 0 {
            return Ok(());
        }
        let message = format!("{what} in the body of a gate, which only applies gates");
        Err(get_invalid(span, message))
    }

    /// Bits start at 0.
    fn declare_clbits(&mut self, name: &Identifier, size: Option<&Expression>) -> Result<()> {
        let size = self.get_register_size(size)?;
        let members = add_register(&mut self.cregs, name.span, &name.name, size)?;
        self.clbits
            .resize(get_size(&self.cregs), self.first_clbit_value);
        self.declare(name, Binding::Clbits(members))
    }

    /// `bit[2] c = measure q;` and `bit[2] c = "01";` give the bits they have just declared
    /// what is measured, or a value.
    fn give_new_clbits(&mut self, name: &Identifier, initial: Option<&ast::Value>) -> Result<()> {
        let target = Operand::Identifier(name.clone());
        match initial {
            None => Ok(()),
            Some(ast::Value::Measurement(measurement)) => {
                self.measure(name.span, measurement, Some(&target))
            }
            Some(ast::Value::Expression(value)) => {
                self.assign_clbits(&target, AssignmentOperator::Assign, value)
            }
        }
    }

    fn is_clbits_target(&self, target: &Operand) -> bool {
        let name = match target {
            Operand::Identifier(name) => name,
            Operand::IndexedIdentifier(indexed) => &indexed.name,
        };
        matches!(self.scopes.get(&name.name), Some(Binding::Clbits(_)))
    }

    /// `c = 2;`, `c[0] = 1;` or `c ^= 1;`: bits given a value that is worked out.
    fn assign_clbits(
        &mut self,
        target: &Operand,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let clbits = self.select_clbits(target)?;
        let given = self.get_value(value)?;
        let new = match get_binary_operator(op) {
            None => given,
            Some(binary) => {
                let old = self.read_clbits(value.span, &clbits)?;
                // Bits that were read as one number are no more than a number has.
                let count = clbits.len() as u32;
                values::apply_to_stored(binary, old, given, ValueType::Bits { count })
                    .map_err(|fault| get_invalid(value.span, fault))?
            }
        };
        self.write_clbits(value.span, &clbits, new)
    }

    fn get_register_size(&mut self, size: Option<&Expression>) -> Result<Option<usize>> {
        let Some(size) = size else {
            return Ok(None);
        };
        let number = self.get_integer(size)?;
        match usize::try_from(number) {
            Ok(count) if count > 0 => Ok(Some(count)),
            _ => Err(get_invalid(
                size.span,
                format!("a size is 1 or more, and this is {number}"),
            )),
        }
    }

    fn get_initial_value(&mut self, initial: &ast::Value, value_type: ValueType) -> Result<Value> {
        match initial {
            ast::Value::Expression(expression) => {
                let value = self.get_value(expression)?;
                values::fit(value, value_type).map_err(|fault| get_invalid(expression.span, fault))
            }
            ast::Value::Measurement(measurement) => {
                let span = get_measurement_span(measurement);
                let ValueType::Bits { count } = value_type else {
                    return refuse(span, "a measurement given to what is no bit");
                };
                self.measure_to_value(span, measurement, Some(count))
            }
        }
    }

    fn get_variable(&self, name: &Identifier) -> Result<(ValueType, Option<Value>)> {
        let message = match self.scopes.get(&name.name) {
            Some(Binding::Variable { value_type, value }) => return Ok((*value_type, *value)),
            Some(Binding::Clbits(_)) => format!("'{}' is a bit, and no variable", name.name),
            Some(Binding::Constant(_)) => {
                format!("'{}' is a constant, and keeps its value", name.name)
            }
            Some(Binding::Qubits(_)) => format!("'{}' is a qubit, and has no value", name.name),
            Some(Binding::Duration { .. }) => {
                format!("'{}' is a duration, and no variable", name.name)
            }
            Some(Binding::Array { .. }) => {
                format!(
                    "'{}' is an array, and is given a value by its members",
                    name.name
                )
            }
            None => format!("there is no variable named '{}'", name.name),
        };
        Err(get_invalid(name.span, message))
    }

    pub(super) fn set_variable(&mut self, name: &Identifier, new: Value) {
        if let Some(Binding::Variable { value, .. }) = self.scopes.get_mut(&name.name) {
            *value = Some(new);
        }
    }

    fn get_declared_type(&mut self, classical_type: &ClassicalType) -> Result<ValueType> {
        match self.get_value_type(classical_type)? {
            Some(value_type) => Ok(value_type),
            None => refuse(classical_type.span, "a variable of this type"),
        }
    }

    fn check_gate_name_is_free(&self, name: &Identifier) -> Result<()> {
        let gate = name.name.as_str();
        let is_of_library = self.has_standard_library && get_standard_gate(gate).is_some();
        let message = if gate == BUILT_IN_GATE {
            format!("'{gate}' is built in and cannot be defined")
        } else if self.definitions.contains_key(gate) {
            format!("the gate '{gate}' is defined already")
        } else if self.subroutines.contains_key(gate) {
            format!("'{gate}' is a subroutine already")
        } else if self.scopes.get(gate).is_some() {
            format!("'{gate}' is declared already")
        } else if is_of_library {
            format!("'{gate}' is a gate of \"{STANDARD_LIBRARY}\", which the program includes")
        } else {
            return Ok(());
        };
        Err(get_invalid(name.span, message))
    }
}

/// What a variable is before the program gives it a value: bits are 0, and any other has none.
fn get_starting_value(value_type: ValueType) -> Option<Value> {
    match value_type {
        ValueType::Bits { .. } => Some(Value::Integer(0)),
        _ => None,
    }
}

/// Adds a register after those there are, and gives the numbers of its members. A register
/// with no size is one qubit or bit that is not indexed.
fn add_register(
    registers: &mut Vec<Register>,
    span: Span,
    name: &str,
    size: Option<usize>,
) -> Result<Members> {
    let first = get_size(registers);
    let count = size.unwrap_or(1);
    check_fits(span, first.saturating_add(count))?;
    let is_indexed = size.is_some();
    registers.push(Register {
        name: name.to_owned(),
        size: count,
        is_indexed,
    });
    Ok(Members {
        indices: (first..first + count).collect(),
        is_indexed,
    })
}

fn check_fits(span: Span, member_count: usize) -> Result<()> {
    if member_count <= MAX_REGISTER_MEMBERS {
        return Ok(());
    }
    let message = format!("a program has {MAX_REGISTER_MEMBERS} qubits at most, and as many bits");
    Err(get_unsupported(span, message))
}

/// The value a variable has after an assignment: what it is given, or, for `+=` and the like,
/// what its old value and that make.
pub(super) fn combine(
    name: &Identifier,
    old: Option<Value>,
    op: AssignmentOperator,
    given: Value,
    value_type: ValueType,
) -> Result<Value> {
    let Some(binary) = get_binary_operator(op) else {
        return Ok(given);
    };
    let Some(old) = old else {
        let message = format!("'{}' is changed before it is given a value", name.name);
        return Err(get_invalid(name.span, message));
    };
    values::apply_to_stored(binary, old, given, value_type)
        .map_err(|fault| get_invalid(name.span, fault))
}

/// The operator `+=` and the like apply. None for `=`, which applies none.
fn get_binary_operator(op: AssignmentOperator) -> Option<BinaryOperator> {
    match op {
        AssignmentOperator::Assign => None,
        AssignmentOperator::Add => Some(BinaryOperator::Add),
        AssignmentOperator::Subtract => Some(BinaryOperator::Subtract),
        AssignmentOperator::Multiply => Some(BinaryOperator::Multiply),
        AssignmentOperator::Divide => Some(BinaryOperator::Divide),
        AssignmentOperator::BitAnd => Some(BinaryOperator::BitAnd),
        AssignmentOperator::BitOr => Some(BinaryOperator::BitOr),
        AssignmentOperator::BitXor => Some(BinaryOperator::BitXor),
        AssignmentOperator::ShiftLeft => Some(BinaryOperator::ShiftLeft),
        AssignmentOperator::ShiftRight => Some(BinaryOperator::ShiftRight),
        AssignmentOperator::Modulo => Some(BinaryOperator::Modulo),
        AssignmentOperator::Power => Some(BinaryOperator::Power),
    }
}

fn get_measurement_span(measurement: &Measurement) -> Span {
    match measurement {
        Measurement::QuantumMeasurement(measurement) => measurement.span,
        Measurement::QuantumCallExpression(call) => call.span,
    }
}

fn get_names_of(identifiers: &[Identifier]) -> Vec<String> {
    identifiers
        .iter()
        .map(|identifier| identifier.name.clone())
        .collect()
}
