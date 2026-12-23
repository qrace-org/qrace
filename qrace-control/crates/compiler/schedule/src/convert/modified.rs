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

//! A `defcal` for a gate that has a modifier, or that is in the body of a `gate`.
//!
//! A gate with a modifier is often another gate by name: `ctrl @ x` is `cx`, `inv @ s` is
//! `sdg`, and `pow(3) @ x` is `x` three times. Where it is, that gate's `defcal` does it. A
//! `gate` whose body comes to a gate with a `defcal` is done gate by gate, so that each is
//! done by its `defcal`.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    Expression, ExpressionKind, GateModifierName, Identifier, Operand, QuantumGateModifier, Span,
    Statement, StatementKind,
};

use super::registers::Registers;
use super::values::Variables;
use super::values::{Number, Value};
use super::{
    Converter, Definition, get_arity_error, get_count, get_error, get_repeated, get_sizes_differ,
    in_gate,
};

/// The most qubits one modifier has a gate with a `defcal` controlled by.
const MAX_CONTROLS: usize = 8;

/// The most times a gate with a `defcal` is done for one `pow`.
const MAX_TIMES: u64 = 10_000;

/// Gates that undo themselves.
const OWN_INVERSES: &[&str] = &[
    "id", "i", "x", "y", "z", "h", "cx", "CX", "cy", "cz", "ch", "swap", "ccx", "cswap", "u0",
    "c3x", "c4x", "rccx",
];

/// Gates that are undone by the same gate with the angle the other way.
const ROTATIONS: &[&str] = &[
    "rx", "ry", "rz", "p", "phase", "u1", "cp", "cphase", "crx", "cry", "crz", "cu1", "rxx", "rzz",
];

/// Gates that undo one another.
const INVERSES: &[(&str, &str)] = &[("s", "sdg"), ("t", "tdg"), ("sx", "sxdg")];

/// What each gate is by name when one more qubit controls it.
const CONTROLLED: &[(&str, &str)] = &[
    ("x", "cx"),
    ("y", "cy"),
    ("z", "cz"),
    ("h", "ch"),
    ("p", "cp"),
    ("phase", "cphase"),
    ("rx", "crx"),
    ("ry", "cry"),
    ("rz", "crz"),
    ("cx", "ccx"),
    ("CX", "ccx"),
    ("swap", "cswap"),
    ("u1", "cu1"),
    ("sx", "csx"),
    ("ccx", "c3x"),
    ("c3x", "c4x"),
];

/// The modifiers of a gate that a `gate` defines, as each gate of its body has them.
#[derive(Default)]
struct Pushed {
    /// `ctrl` and `negctrl`, in the order they are written, each with its count as a number.
    controls: Vec<QuantumGateModifier>,
    /// How many qubits control the gate: the first ones it is written on.
    control_count: usize,
    /// Whether the gate is undone: the gates of its body are, the last one first.
    is_inverse: bool,
    /// How many times the body is done.
    times: u64,
}

/// A definition that is to be done gate by gate.
struct DoneBody {
    definition: Definition,
    angles: BTreeMap<String, Value>,
    /// The qubits of each operand.
    registers: Vec<Vec<String>>,
    /// Its statements, with the modifiers of the gate.
    body: Vec<Statement>,
    /// How many turns the registers take.
    count: usize,
}

impl Pushed {
    /// No modifier: the body is done once.
    fn once() -> Self {
        Self {
            times: 1,
            ..Self::default()
        }
    }
}

/// What a modifier does to a gate, with its argument worked out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    Inverse,
    /// To a whole power.
    Power(i64),
    /// Done if that many more qubits are 1.
    Control(usize),
    /// Done if that many more qubits are 0.
    Control0(usize),
}

/// The gate by name that a gate is with `changes`, the first of them done last, as a
/// statement has its modifiers: its name, its arguments, and how many times it is done. None
/// if it is no gate by name. The gate is one of `stdgates.inc`, or one that only a `defcal`
/// defines.
pub(super) fn get_named(
    name: &str,
    values: &[Value],
    changes: &[Change],
) -> Option<(String, Vec<Value>, u64)> {
    let mut name = name.to_owned();
    let mut values = values.to_vec();
    let mut times: u64 = 1;
    let invert = |name: &mut String, values: &mut Vec<Value>| -> Option<()> {
        if OWN_INVERSES.contains(&name.as_str()) {
            return Some(());
        }
        if ROTATIONS.contains(&name.as_str()) {
            for value in values.iter_mut() {
                *value = match *value {
                    Value::Integer(angle) => Value::Integer(angle.checked_neg()?),
                    Value::Float(angle) => Value::Float(-angle),
                    Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => return None,
                };
            }
            return Some(());
        }
        let other = INVERSES.iter().find_map(|(gate, inverse)| {
            if gate == name {
                Some(inverse)
            } else if inverse == name {
                Some(gate)
            } else {
                None
            }
        })?;
        *name = (*other).to_owned();
        Some(())
    };
    for change in changes.iter().rev() {
        match change {
            Change::Inverse => invert(&mut name, &mut values)?,
            Change::Power(exponent) => {
                if *exponent < 0 {
                    invert(&mut name, &mut values)?;
                }
                times = times.checked_mul(exponent.unsigned_abs())?;
            }
            Change::Control0(_) => return None,
            Change::Control(count) => {
                for _ in 0..*count {
                    let (_, controlled) = CONTROLLED.iter().find(|(gate, _)| *gate == name)?;
                    name = (*controlled).to_owned();
                }
            }
        }
    }
    Some((name, values, times))
}

/// The modifiers of a gate that a `gate` defines, as each gate of its body has them: a
/// gate is controlled if each of its gates is, undone if each of them is, the last first,
/// and to a whole power if it is done that many times. `span` is where the gate is.
fn get_pushed(span: Span, modifiers: &[QuantumGateModifier], changes: &[Change]) -> Pushed {
    let mut pushed = Pushed {
        times: 1,
        ..Pushed::default()
    };
    for (modifier, change) in modifiers.iter().zip(changes) {
        match change {
            Change::Inverse => pushed.is_inverse = !pushed.is_inverse,
            Change::Power(exponent) => {
                pushed.is_inverse ^= *exponent < 0;
                pushed.times = pushed.times.saturating_mul(exponent.unsigned_abs());
            }
            Change::Control(count) | Change::Control0(count) => {
                // The count is a number here: the body does not see what it was written with.
                let literal = Expression {
                    span,
                    kind: ExpressionKind::IntegerLiteral {
                        value: *count as u64,
                    },
                };
                pushed.controls.push(QuantumGateModifier {
                    span: modifier.span,
                    modifier: modifier.modifier,
                    argument: Some(literal),
                });
                pushed.control_count += count;
            }
        }
    }
    pushed
}

/// The name the body of a gate has a qubit that controls the gate under: one that no
/// program can write.
fn get_control_name(index: usize) -> String {
    format!("control {index}")
}

impl Converter<'_> {
    /// Adds a gate by a `defcal`, and says whether it did: it did not if neither the gate,
    /// nor the gate it is by name with its modifiers, nor a gate of its body has one for
    /// these qubits.
    // Kept apart, as what every nested statement goes through: it keeps a small frame.
    #[inline(never)]
    pub(super) fn add_by_calibration(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<bool> {
        let gate = name.name.as_str();
        let is_library = modifiers.is_empty() && self.is_library_gate(gate);
        if !is_library && !self.pulses.has_calibrations() && !self.is_done_gate_by_gate(gate) {
            return Ok(false);
        }
        if modifiers.is_empty() {
            return self.add_plain_gate(span, gate, arguments, None, operands);
        }
        self.add_modified_gate(span, modifiers, name, arguments, operands)
    }

    /// Adds a gate that has modifiers as [`Converter::add_by_calibration`] does. It is apart,
    /// so that a gate without them, which calibrations use one another by, keeps a small
    /// frame on the stack.
    #[inline(never)]
    fn add_modified_gate(
        &mut self,
        span: Span,
        modifiers: &[QuantumGateModifier],
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<bool> {
        let gate = name.name.as_str();
        let Some(changes) = self.get_changes(modifiers)? else {
            return Ok(false);
        };
        let get_too_many = |named: &str| {
            let message = format!(
                "'{named}' is done by a 'defcal', and at most {MAX_TIMES} times for one 'pow'"
            );
            get_error(ErrorKind::Unsupported, span, &message)
        };
        if self.definitions.contains_key(gate) {
            // Each gate of the body has the modifiers, so that its `defcal` is looked for.
            if !self.is_done_gate_by_gate(gate) {
                return Ok(false);
            }
            let pushed = get_pushed(span, modifiers, &changes);
            if pushed.times > MAX_TIMES {
                return Err(get_too_many(gate));
            }
            let values = self
                .get_values(arguments)
                .map_err(|error| in_gate(error, gate))?;
            self.add_defined_gate(span, gate, &values, operands, &pushed)?;
            return Ok(true);
        }
        // Only what may be done by a `defcal` has its arguments worked out here: what is
        // wrong with the others is said where the gate is added without one.
        let Some((named, _, _)) = get_named(gate, &[], &changes) else {
            return Ok(false);
        };
        if !self.pulses.has_calibration(&named) {
            return Ok(false);
        }
        let values = self
            .get_values(arguments)
            .map_err(|error| in_gate(error, gate))?;
        let Some((named, values, times)) = get_named(gate, &values, &changes) else {
            return Ok(false);
        };
        if times > MAX_TIMES {
            return Err(get_too_many(&named));
        }
        for turn in 0..times {
            let is_added = self.add_plain_gate(span, &named, arguments, Some(&values), operands)?;
            if !is_added && turn == 0 {
                return Ok(false);
            }
        }
        if times == 0 {
            // Nothing is done, on qubits that are qubits all the same.
            for operand in operands {
                self.registers.get_qubits(operand, &self.variables)?;
            }
        }
        Ok(true)
    }

    /// Adds a gate without modifiers by its `defcal`, or gate by gate if a gate of its body
    /// has one, and says whether it did. `values` are its arguments where they are not the
    /// ones written.
    fn add_plain_gate(
        &mut self,
        span: Span,
        gate: &str,
        arguments: &[Expression],
        values: Option<&[Value]>,
        operands: &[Operand],
    ) -> Result<bool> {
        self.work.spend(1, span)?;
        let is_calibrated = self.pulses.has_calibration(gate);
        let is_library = self.is_library_gate(gate);
        if !is_calibrated && !is_library && !self.is_done_gate_by_gate(gate) {
            return Ok(false);
        }
        let values = self.get_gate_values(gate, arguments, values)?;
        if is_calibrated {
            let is_added = self.add_calibrated_gate(span, gate, &values, operands)?;
            if is_added || !(is_library || self.is_done_gate_by_gate(gate)) {
                return Ok(is_added);
            }
        }
        self.add_defined_gate(span, gate, &values, operands, &Pushed::once())?;
        Ok(true)
    }

    /// The values of the arguments of a gate: `values` if it has them already.
    #[inline(never)]
    fn get_gate_values(
        &self,
        gate: &str,
        arguments: &[Expression],
        values: Option<&[Value]>,
    ) -> Result<Vec<Value>> {
        match values {
            Some(values) => Ok(values.to_vec()),
            None => self
                .get_values(arguments)
                .map_err(|error| in_gate(error, gate)),
        }
    }

    fn get_values(&self, arguments: &[Expression]) -> Result<Vec<Value>> {
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            values.push(self.variables.get_value(argument)?);
        }
        Ok(values)
    }

    /// The modifiers of a gate with their arguments worked out, the first one first; none
    /// if one of them makes a gate that is no gate by name.
    fn get_changes(&self, modifiers: &[QuantumGateModifier]) -> Result<Option<Vec<Change>>> {
        let mut changes = Vec::with_capacity(modifiers.len());
        for modifier in modifiers {
            let change = match (modifier.modifier, &modifier.argument) {
                (GateModifierName::Inv, _) => Change::Inverse,
                (GateModifierName::Pow, Some(argument)) => {
                    match self.variables.get_number(argument)? {
                        Number::Integer(exponent) => Change::Power(exponent),
                        Number::Float(exponent)
                            if exponent.fract() == 0.0 && exponent.abs() < 1e15 =>
                        {
                            Change::Power(exponent as i64)
                        }
                        Number::Float(_) => return Ok(None),
                    }
                }
                (GateModifierName::Ctrl | GateModifierName::Negctrl, argument) => {
                    let count = match argument {
                        None => 1,
                        Some(argument) => self.variables.get_integer(argument)?,
                    };
                    match usize::try_from(count) {
                        Ok(count) if (1..=MAX_CONTROLS).contains(&count) => {
                            match modifier.modifier {
                                GateModifierName::Ctrl => Change::Control(count),
                                _ => Change::Control0(count),
                            }
                        }
                        _ => return Ok(None),
                    }
                }
                (GateModifierName::Pow, None) => return Ok(None),
            };
            changes.push(change);
        }
        Ok(Some(changes))
    }

    /// Whether a gate is defined by a `gate` whose body is done statement by statement, and
    /// not worked out as gates first: it comes to a gate with a `defcal`, to a gate that is
    /// given a duration, or to a call of a subroutine.
    fn is_done_gate_by_gate(&self, gate: &str) -> bool {
        let mut seen = BTreeSet::new();
        self.is_done_by_library(gate) || self.is_stepping(gate, &mut seen)
    }

    fn is_stepping<'a>(&'a self, gate: &'a str, seen: &mut BTreeSet<&'a str>) -> bool {
        let Some(definition) = self.definitions.get(gate) else {
            return false;
        };
        if !seen.insert(gate) {
            return false;
        }
        let has_call = |modifiers: &[QuantumGateModifier], arguments: &[Expression]| {
            let of_modifiers = modifiers
                .iter()
                .filter_map(|modifier| modifier.argument.as_ref());
            let mut all = of_modifiers.chain(arguments);
            all.any(|argument| self.has_call(argument))
        };
        definition
            .body
            .iter()
            .any(|statement| match &statement.kind {
                StatementKind::QuantumGate {
                    modifiers,
                    name,
                    arguments,
                    duration,
                    ..
                } => {
                    duration.is_some()
                        || has_call(modifiers, arguments)
                        || self.pulses.has_calibration(&name.name)
                        || self.is_stepping(&name.name, seen)
                }
                StatementKind::QuantumPhase {
                    modifiers,
                    argument,
                    ..
                } => has_call(modifiers, std::slice::from_ref(argument)),
                _ => false,
            })
    }

    /// Whether an expression calls a subroutine.
    fn has_call(&self, expression: &Expression) -> bool {
        match &expression.kind {
            ExpressionKind::FunctionCall { name, arguments } => {
                self.subroutines.contains_key(&name.name)
                    || arguments.iter().any(|argument| self.has_call(argument))
            }
            ExpressionKind::UnaryExpression { expression, .. }
            | ExpressionKind::Cast {
                argument: expression,
                ..
            }
            | ExpressionKind::IndexExpression {
                collection: expression,
                ..
            } => self.has_call(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => {
                self.has_call(lhs) || self.has_call(rhs)
            }
            _ => false,
        }
    }

    /// Adds a gate that a `gate` defines, gate by gate of its body, so that each is done by
    /// its `defcal` where it has one. On registers, on the qubits of each in turn.
    fn add_defined_gate(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
        pushed: &Pushed,
    ) -> Result<()> {
        // A body that uses a definition comes back here, so what there is to do before the
        // body and around it is in methods of its own, and the frame of this one small.
        let Some(done) = self.get_done_body(span, gate, values, operands, pushed)? else {
            return Ok(());
        };
        for turn in 0..done.count {
            self.add_turn(span, gate, &done, turn, pushed)?;
        }
        Ok(())
    }

    /// Does the body of a definition once, on the qubits of that turn of its registers.
    fn add_turn(
        &mut self,
        span: Span,
        gate: &str,
        done: &DoneBody,
        turn: usize,
        pushed: &Pushed,
    ) -> Result<()> {
        let outside = self.open_turn(span, gate, done, turn, pushed)?;
        let result = self.add_from_file(Some(span), done.definition.file.as_ref(), |converter| {
            for _ in 0..pushed.times {
                // A body that writes nothing takes its time all the same.
                converter.work.spend(1, span)?;
                converter.add_body(&done.body)?;
            }
            Ok(())
        });
        self.registers.close_block();
        self.variables = *outside;
        result
    }

    /// Makes the converter see what the body of a definition sees, and gives back what it
    /// saw.
    #[inline(never)]
    fn open_turn(
        &mut self,
        span: Span,
        gate: &str,
        done: &DoneBody,
        turn: usize,
        pushed: &Pushed,
    ) -> Result<Box<Variables>> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let qubits: Vec<&String> = done
            .registers
            .iter()
            .map(|qubits| &qubits[turn % qubits.len()])
            .collect();
        let is_twice = |(index, qubit): &(usize, &&String)| qubits[..*index].contains(qubit);
        if let Some((_, twice)) = qubits.iter().enumerate().find(is_twice) {
            let message = format!("'{gate}' is on one qubit twice: '{twice}'");
            return Err(invalid(span, &message).with_detail(get_repeated(gate, twice)));
        }
        let inside = self
            .variables
            .get_for_gate(done.angles.clone(), !self.pulses.bodies.is_empty());
        let outside = std::mem::replace(&mut self.variables, inside);
        self.registers.open_block();
        let names = (0..pushed.control_count).map(get_control_name);
        let names = names.chain(done.definition.qubits.iter().cloned());
        for (name, qubit) in names.zip(&qubits) {
            self.registers
                .add_argument(&name, Registers::get_qubit_argument(qubit));
        }
        Ok(Box::new(outside))
    }

    /// What doing a definition gate by gate takes; none if there is no such definition.
    #[inline(never)]
    fn get_done_body(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
        pushed: &Pushed,
    ) -> Result<Option<Box<DoneBody>>> {
        let definition = self.definitions.get(gate);
        let Some(definition) = definition.or_else(|| self.ruled.library.get(gate)).cloned() else {
            return Ok(None);
        };
        if values.len() != definition.angles.len() {
            let message = format!(
                "'{gate}' takes {}, not {}",
                get_count(definition.angles.len(), "angle", "angles"),
                values.len()
            );
            let takes = (
                definition.angles.len(),
                pushed.control_count + definition.qubits.len(),
            );
            let given = (values.len(), operands.len());
            return Err(get_arity_error(span, gate, takes, given, &message));
        }
        let angles = get_angles(span, gate, &definition, values)?;
        let mut registers = Vec::with_capacity(operands.len());
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let qubit_count = pushed.control_count + definition.qubits.len();
        if registers.len() != qubit_count {
            let message = format!(
                "'{gate}' is on {}{}, not on {}",
                get_count(qubit_count, "qubit", "qubits"),
                match pushed.control_count {
                    0 => "",
                    _ => " with the ones that control it",
                },
                registers.len()
            );
            let takes = (definition.angles.len(), qubit_count);
            let given = (values.len(), registers.len());
            return Err(get_arity_error(span, gate, takes, given, &message));
        }
        let count = get_application_count(span, gate, &registers)?;
        let body = get_modified_body(span, gate, &definition, pushed)?;
        Ok(Some(Box::new(DoneBody {
            definition,
            angles,
            registers,
            body,
            count,
        })))
    }
}

/// The angles a gate is given, by the names its definition has for them.
fn get_angles(
    span: Span,
    gate: &str,
    definition: &Definition,
    values: &[Value],
) -> Result<BTreeMap<String, Value>> {
    let mut angles = BTreeMap::new();
    for (name, value) in definition.angles.iter().zip(values) {
        let angle = match value {
            Value::Integer(angle) => *angle as f64,
            Value::Float(angle) => *angle,
            Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => {
                let message = format!("the argument '{name}' of '{gate}' is an angle");
                let detail = Detail::NotANumber {
                    gate: gate.to_owned(),
                };
                let error = get_error(ErrorKind::InvalidInput, span, &message);
                return Err(error.with_detail(detail));
            }
        };
        angles.insert(name.clone(), Value::Float(angle));
    }
    Ok(angles)
}

/// How many times a gate on registers is done: each register has as many qubits, or one.
fn get_application_count(span: Span, gate: &str, registers: &[Vec<String>]) -> Result<usize> {
    let count = registers.iter().map(Vec::len).max().unwrap_or(1);
    let is_uneven = registers
        .iter()
        .any(|qubits| qubits.len() != count && qubits.len() != 1);
    if !is_uneven {
        return Ok(count);
    }
    let sizes: Vec<String> = registers
        .iter()
        .map(|qubits| qubits.len().to_string())
        .collect();
    let message = format!(
        "'{gate}' is on registers of {} qubits; they have as many, or one qubit",
        sizes.join(" and ")
    );
    let detail = get_sizes_differ(gate, registers.iter().map(|qubits| qubits.len()));
    Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail))
}

/// The statements of a definition's body as they are done under the modifiers of the gate.
///
/// The body names its own qubits, and no other. Each of its gates has the modifiers of the
/// gate, and the qubits that control the gate before its own.
fn get_modified_body(
    span: Span,
    gate: &str,
    definition: &Definition,
    pushed: &Pushed,
) -> Result<Vec<Statement>> {
    let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let controls = (0..pushed.control_count).map(|index| {
        Operand::Identifier(Identifier {
            span,
            name: get_control_name(index),
        })
    });
    let controls: Vec<Operand> = controls.collect();
    let mut body = Vec::with_capacity(definition.body.len());
    for statement in &definition.body {
        let mut statement = statement.clone();
        let (StatementKind::QuantumGate {
            modifiers, qubits, ..
        }
        | StatementKind::QuantumPhase {
            modifiers, qubits, ..
        }) = &mut statement.kind
        else {
            continue;
        };
        for operand in qubits.iter() {
            let Operand::Identifier(identifier) = operand else {
                let message = "a qubit of a gate definition is not indexed";
                return Err(invalid(statement.span, message));
            };
            if !definition.qubits.contains(&identifier.name) {
                let message = format!("'{}' is not a qubit of the gate '{gate}'", identifier.name);
                return Err(invalid(identifier.span, &message));
            }
        }
        let mut all = pushed.controls.clone();
        if pushed.is_inverse {
            all.push(QuantumGateModifier {
                span: statement.span,
                modifier: GateModifierName::Inv,
                argument: None,
            });
        }
        all.append(modifiers);
        *modifiers = all;
        qubits.splice(0..0, controls.iter().cloned());
        body.push(statement);
    }
    if pushed.is_inverse {
        body.reverse();
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gate, its arguments and its modifiers, and the gate it is: its name, its first
    /// angle and how many times it is done.
    type Case = (
        &'static str,
        &'static [Value],
        &'static [Change],
        Option<(&'static str, f64, u64)>,
    );

    #[test]
    fn a_gate_with_modifiers_is_another_gate_by_name() {
        const ANGLE: &[Value] = &[Value::Float(0.5)];
        let cases: &[Case] = &[
            ("x", &[], &[Change::Inverse], Some(("x", 0.0, 1))),
            ("s", &[], &[Change::Inverse], Some(("sdg", 0.0, 1))),
            ("tdg", &[], &[Change::Inverse], Some(("t", 0.0, 1))),
            ("sx", &[], &[Change::Inverse], Some(("sxdg", 0.0, 1))),
            ("rz", ANGLE, &[Change::Inverse], Some(("rz", -0.5, 1))),
            ("x", &[], &[Change::Control(1)], Some(("cx", 0.0, 1))),
            ("x", &[], &[Change::Control(2)], Some(("ccx", 0.0, 1))),
            ("x", &[], &[Change::Control(3)], Some(("c3x", 0.0, 1))),
            ("x", &[], &[Change::Control(4)], Some(("c4x", 0.0, 1))),
            ("x", &[], &[Change::Control(5)], None),
            ("sx", &[], &[Change::Control(1)], Some(("csx", 0.0, 1))),
            (
                "rz",
                ANGLE,
                &[Change::Control(1), Change::Inverse],
                Some(("crz", -0.5, 1)),
            ),
            ("x", &[], &[Change::Power(3)], Some(("x", 0.0, 3))),
            ("s", &[], &[Change::Power(-2)], Some(("sdg", 0.0, 2))),
            (
                "x",
                &[],
                &[Change::Power(2), Change::Power(3)],
                Some(("x", 0.0, 6)),
            ),
            ("x", &[], &[Change::Power(0)], Some(("x", 0.0, 0))),
            ("sx", &[], &[Change::Power(-1)], Some(("sxdg", 0.0, 1))),
            ("u3", &[], &[Change::Control(1)], None),
            ("x", &[], &[Change::Control0(1)], None),
        ];
        for (gate, values, changes, expected) in cases {
            let named = get_named(gate, values, changes);
            let named = named.map(|(name, values, times)| {
                let angle = match values.first() {
                    Some(Value::Float(angle)) => *angle,
                    _ => 0.0,
                };
                (name, angle, times)
            });
            let expected = expected.map(|(name, angle, times)| (name.to_owned(), angle, times));
            assert_eq!(named, expected, "{gate} {changes:?}");
        }
    }
}
