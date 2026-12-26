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

//! Bits that are given a value, which is known when the program is converted: a bit that a
//! qubit is measured into is not, until the program is run.

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    AssignmentOperator, BinaryOperator, Expression, ExpressionKind, Identifier, IndexedIdentifier,
    Operand, Span,
};

use super::values::{self, Value};
use super::{Converter, Measured, get_count, get_error};

/// The most bits that are read as one whole number, or given one.
const MAX_BITS: usize = 63;

/// What a bit is when it is given to another: a value that is known, what was measured into
/// it, or nothing yet.
#[derive(Clone)]
pub(super) enum BitState {
    Known(bool),
    Measured(Measured),
    /// What a node of what is worked out from what is measured comes to.
    Computed(usize),
    Unset,
}

impl Converter<'_> {
    /// The bits that an expression names and nothing more: `c`, or `c[0]` and the like.
    pub(super) fn get_bits_operand(&self, expression: &Expression) -> Option<Operand> {
        let get_identifier = |name: &str, span: Span| Identifier {
            span,
            name: name.to_owned(),
        };
        match &expression.kind {
            ExpressionKind::Identifier { name } if self.registers.has_bits(name) => {
                Some(Operand::Identifier(get_identifier(name, expression.span)))
            }
            ExpressionKind::IndexExpression { collection, index } => match &collection.kind {
                ExpressionKind::Identifier { name } if self.registers.has_bits(name) => {
                    Some(Operand::IndexedIdentifier(IndexedIdentifier {
                        span: expression.span,
                        name: get_identifier(name, collection.span),
                        indices: vec![index.clone()],
                    }))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// What the bits of those labels are, if each was given a value: a bit, or the whole
    /// number that a register of them is, whose first bit is the lowest.
    fn get_bits_value(&self, labels: &[String], is_register: bool) -> Option<Value> {
        let mut flags = Vec::with_capacity(labels.len());
        for label in labels {
            flags.push(*self.bit_values.get(label)?);
        }
        get_flags_value(&flags, is_register)
    }

    /// What the bits an operand names are, if each was given a value.
    pub(super) fn get_known_bits(&self, operand: &Operand) -> Result<Option<Value>> {
        let labels = self.registers.get_bits(operand, &self.variables)?;
        let is_register = self.registers.is_register(operand);
        Ok(self.get_bits_value(&labels, is_register))
    }

    /// The bits that an expression names, if it names bits whose values are to be kept.
    pub(super) fn get_named_bits(&self, expression: &Expression) -> Option<Operand> {
        if !self.has_bit_values {
            return None;
        }
        self.get_bits_operand(expression)
    }

    /// Keeps what bits are for when the expression that names them, at `span`, is worked out.
    pub(super) fn keep_bits(&mut self, span: Span, operand: &Operand) -> Result<()> {
        match self.get_known_bits(operand)? {
            Some(value) => self.variables.set_result(span, value),
            None => self.variables.clear_result(span),
        }
        Ok(())
    }

    /// Forgets what the bits of those labels were given and what was measured into them.
    pub(super) fn clear_bits(&mut self, labels: &[String]) {
        for label in labels {
            self.bit_values.remove(label);
            self.measured.remove(label);
            self.computation.bits.remove(label);
        }
    }

    /// `bits = value;`, or with an operator: gives bits a value that is known here, or the
    /// bits that the value names, measured or not.
    pub(super) fn add_bits_value(
        &mut self,
        span: Span,
        target: &Operand,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let name = get_target_name(target);
        self.check_is_unconditional(span, &format!("a value given to '{name}'"))?;
        let labels = self.registers.get_bits(target, &self.variables)?;
        // A value that is a call alone was left for here; any other was prepared.
        let is_prepared = self.get_call(value).is_none();
        let Some(operator) = values::get_operator(op) else {
            let size = self.registers.is_register(target).then_some(labels.len());
            let what = get_given_name(name);
            let states = self.get_bit_states(&what, size, value, is_prepared)?;
            self.set_bit_states(&labels, states);
            return Ok(());
        };
        if is_prepared && self.is_combined_with_measured(&labels, value) {
            let states = self.get_computed_states(span, target, operator, value)?;
            self.set_bit_states(&labels, states);
            return Ok(());
        }
        self.combine_known_bits(span, target, operator, value, &labels)
    }

    /// Whether an operator on bits and a value is to be worked out from what is measured:
    /// one of the two has something measured in it, and each of the bits has something.
    fn is_combined_with_measured(&self, labels: &[String], value: &Expression) -> bool {
        let is_computed = |label: &String| {
            self.measured.contains_key(label) || self.computation.bits.contains_key(label)
        };
        let has_measured = self.get_measured(value).is_some() || labels.iter().any(is_computed);
        has_measured
            && labels
                .iter()
                .all(|label| self.bit_values.contains_key(label) || is_computed(label))
    }

    /// Gives bits what an operator on their known value and another comes to.
    fn combine_known_bits(
        &mut self,
        span: Span,
        target: &Operand,
        operator: BinaryOperator,
        value: &Expression,
        labels: &[String],
    ) -> Result<()> {
        let name = get_target_name(target);
        let is_register = self.registers.is_register(target);
        let given = if self.get_call(value).is_none() {
            self.check_is_known(value, "a value from")?;
            self.variables.get_value(value)?
        } else {
            self.get_given(value)?
        };
        let Some(current) = self.get_bits_value(labels, is_register) else {
            let message = format!("'{name}' has no value yet");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        };
        let given = values::get_binary(operator, current, given)
            .map_err(|(kind, message)| get_error(kind, span, &message))?;
        let size = is_register.then_some(labels.len());
        let flags = get_flags(&get_given_name(name), size, given, value.span)?;
        self.set_bits(labels, flags);
        Ok(())
    }

    /// What an expression gives to one bit, or to a register of `size` bits: for each, a
    /// value that is known, or what the bit it names is. `is_prepared` says that the
    /// subroutines the expression calls were done.
    pub(super) fn get_bit_states(
        &mut self,
        what: &str,
        size: Option<usize>,
        given: &Expression,
        is_prepared: bool,
    ) -> Result<Vec<BitState>> {
        let count = size.unwrap_or(1);
        // A string of bits is given bit by bit: it may be longer than a whole number is.
        if let ExpressionKind::BitstringLiteral { value: bits, width } = &given.kind {
            return get_string_states(what, count, given.span, *bits, *width);
        }
        if !is_prepared {
            self.prepare(given)?;
        }
        if let Some(operand) = self.get_bits_operand(given) {
            return self.get_named_bit_states(what, count, given.span, &operand);
        }
        if self.get_call(given).is_none() && self.get_measured(given).is_some() {
            let node = self.defer(given)?;
            return self.split_into_bits(given.span, node, size);
        }
        self.check_is_known(given, "a value from")?;
        let value = self.variables.get_value(given)?;
        let flags = get_flags(what, size, value, given.span)?;
        Ok(flags.into_iter().map(BitState::Known).collect())
    }

    /// What each of `count` bits that an operand names holds, for what is written at `span`.
    fn get_named_bit_states(
        &self,
        what: &str,
        count: usize,
        span: Span,
        operand: &Operand,
    ) -> Result<Vec<BitState>> {
        let labels = self.registers.get_bits(operand, &self.variables)?;
        if labels.len() != count {
            let message = format!(
                "{what} is {}, not {}",
                get_count(labels.len(), "bit", "bits"),
                get_count(count, "bit", "bits")
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        let states = labels.iter().map(|label| self.get_bit_state(label));
        Ok(states.collect())
    }

    /// What a bit holds now.
    pub(super) fn get_bit_state(&self, label: &str) -> BitState {
        if let Some(flag) = self.bit_values.get(label) {
            return BitState::Known(*flag);
        }
        if let Some(node) = self.computation.bits.get(label) {
            return BitState::Computed(*node);
        }
        match self.measured.get(label) {
            Some(measured) => BitState::Measured(measured.clone()),
            None => BitState::Unset,
        }
    }

    /// Gives each of the bits of those labels what the state at its place says.
    pub(super) fn set_bit_states(&mut self, labels: &[String], states: Vec<BitState>) {
        for (label, state) in labels.iter().zip(states) {
            self.bit_values.remove(label);
            self.measured.remove(label);
            self.computation.bits.remove(label);
            match state {
                BitState::Known(flag) => {
                    self.has_bit_values = true;
                    self.bit_values.insert(label.clone(), flag);
                }
                BitState::Measured(measured) => {
                    self.measured.insert(label.clone(), measured);
                }
                BitState::Computed(node) => {
                    self.computation.bits.insert(label.clone(), node);
                }
                BitState::Unset => {}
            }
        }
    }

    /// Gives each of the bits of those labels the value at its place.
    fn set_bits(&mut self, labels: &[String], flags: Vec<bool>) {
        self.has_bit_values = true;
        for (label, flag) in labels.iter().zip(flags) {
            self.measured.remove(label);
            self.computation.bits.remove(label);
            self.bit_values.insert(label.clone(), flag);
        }
    }
}

/// What bits that are known are: a bit, or the whole number that a register of them is,
/// whose first bit is the lowest. None for a register that is longer than a whole number.
pub(super) fn get_flags_value(flags: &[bool], is_register: bool) -> Option<Value> {
    if !is_register {
        return flags.first().map(|flag| Value::Bit(*flag));
    }
    if flags.len() > MAX_BITS {
        return None;
    }
    let mut number = 0;
    for flag in flags.iter().rev() {
        number = (number << 1) | i64::from(*flag);
    }
    Some(Value::Integer(number))
}

/// The name of the bits that are given a value.
fn get_target_name(target: &Operand) -> &str {
    match target {
        Operand::Identifier(identifier) => &identifier.name,
        Operand::IndexedIdentifier(indexed) => &indexed.name.name,
    }
}

/// What the value that bits are given is called in an error.
fn get_given_name(name: &str) -> String {
    format!("the value that '{name}' is given")
}

/// What a string of `width` bits gives to `count` bits.
fn get_string_states(
    what: &str,
    count: usize,
    span: Span,
    bits: u64,
    width: u32,
) -> Result<Vec<BitState>> {
    if width as usize != count {
        let message = format!(
            "{what} is a string of {}, not {}",
            get_count(width as usize, "bit", "bits"),
            get_count(count, "bit", "bits")
        );
        return Err(get_error(ErrorKind::InvalidInput, span, &message));
    }
    let flags = (0..count).map(|place| (bits >> place) & 1 == 1);
    Ok(flags.map(BitState::Known).collect())
}

/// A value as bits: one bit where there is no `size`, and else a register of that many,
/// whose first bit is the lowest of a whole number.
fn get_flags(what: &str, size: Option<usize>, value: Value, span: Span) -> Result<Vec<bool>> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let Some(size) = size else {
        let flag = values::get_bit(value).map_err(|fault| invalid(&format!("{what} {fault}")))?;
        return Ok(vec![flag]);
    };
    let Value::Integer(number) = value else {
        let message = format!(
            "{what} is {}, not a whole number or a string of bits, which {} given",
            values::get_kind_name(value),
            get_count(size, "bit is", "bits are")
        );
        return Err(invalid(&message));
    };
    if size > MAX_BITS {
        let message = format!(
            "a whole number given to more than {MAX_BITS} bits is not converted yet: give a \
             string of bits"
        );
        return Err(get_error(ErrorKind::Unsupported, span, &message));
    }
    if number < 0 || number >> size != 0 {
        let message = format!(
            "{what} is {number}, which does not fit in {}",
            get_count(size, "bit", "bits")
        );
        return Err(invalid(&message));
    }
    Ok((0..size).map(|place| (number >> place) & 1 == 1).collect())
}
