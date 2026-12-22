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
    AssignmentOperator, Expression, ExpressionKind, Identifier, IndexedIdentifier, Operand, Span,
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
        let flags = labels
            .iter()
            .map(|label| self.bit_values.get(label).copied());
        get_flags_value(&flags.collect::<Option<Vec<_>>>()?, is_register)
    }

    /// What the bits an operand names are, if each was given a value.
    pub(super) fn get_known_bits(&self, operand: &Operand) -> Result<Option<Value>> {
        let labels = self.registers.get_bits(operand, &self.variables)?;
        let is_register = self.registers.is_register(operand);
        Ok(self.get_bits_value(&labels, is_register))
    }

    /// Keeps what the bits an expression names are for when the expression is worked out,
    /// if it names bits; returns whether it does.
    pub(super) fn prepare_bits(&mut self, expression: &Expression) -> Result<bool> {
        if !self.has_bit_values {
            return Ok(false);
        }
        let Some(operand) = self.get_bits_operand(expression) else {
            return Ok(false);
        };
        self.prepare_operand(&operand)?;
        match self.get_known_bits(&operand)? {
            Some(value) => self.variables.set_result(expression.span, value),
            None => self.variables.clear_result(expression.span),
        }
        Ok(true)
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
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let name = match target {
            Operand::Identifier(identifier) => &identifier.name,
            Operand::IndexedIdentifier(indexed) => &indexed.name.name,
        };
        self.check_is_unconditional(span, &format!("a value given to '{name}'"))?;
        let labels = self.registers.get_bits(target, &self.variables)?;
        let is_register = self.registers.is_register(target);
        let size = is_register.then_some(labels.len());
        let what = format!("the value that '{name}' is given");
        // A value that is a call alone was left for here; any other was prepared.
        let is_prepared = self.get_call(value).is_none();
        let Some(operator) = values::get_operator(op) else {
            let states = self.get_bit_states(&what, size, value, is_prepared)?;
            self.set_bit_states(&labels, states);
            return Ok(());
        };
        let is_known = |label| self.bit_values.contains_key(label);
        let is_computed =
            |label| self.measured.contains_key(label) || self.computation.bits.contains_key(label);
        let is_worked_out =
            is_prepared && (self.get_measured(value).is_some() || labels.iter().any(is_computed));
        if is_worked_out
            && labels
                .iter()
                .all(|label| is_known(label) || is_computed(label))
        {
            let states = self.get_computed_states(span, target, operator, value)?;
            self.set_bit_states(&labels, states);
            return Ok(());
        }
        let given = if is_prepared {
            self.check_is_known(value, "a value from")?;
            self.variables.get_value(value)?
        } else {
            self.get_given(value)?
        };
        let Some(current) = self.get_bits_value(&labels, is_register) else {
            return Err(invalid(span, &format!("'{name}' has no value yet")));
        };
        let given = values::get_binary(operator, current, given)
            .map_err(|(kind, message)| get_error(kind, span, &message))?;
        let flags = get_flags(&what, size.ok_or(labels.len()), given, value.span)?;
        self.set_bits(&labels, flags);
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
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, given.span, message);
        let count = size.unwrap_or(1);
        // A string of bits is given bit by bit: it may be longer than a whole number is.
        if let ExpressionKind::BitstringLiteral { value: bits, width } = &given.kind {
            if *width as usize != count {
                let message = format!(
                    "{what} is a string of {}, not {}",
                    get_count(*width as usize, "bit", "bits"),
                    get_count(count, "bit", "bits")
                );
                return Err(invalid(&message));
            }
            let flags = (0..count).map(|place| (bits >> place) & 1 == 1);
            return Ok(flags.map(BitState::Known).collect());
        }
        if !is_prepared {
            self.prepare(given)?;
        }
        if let Some(operand) = self.get_bits_operand(given) {
            let labels = self.registers.get_bits(&operand, &self.variables)?;
            if labels.len() != count {
                let message = format!(
                    "{what} is {}, not {}",
                    get_count(labels.len(), "bit", "bits"),
                    get_count(count, "bit", "bits")
                );
                return Err(invalid(&message));
            }
            let states = labels.iter().map(|label| self.get_bit_state(label));
            return Ok(states.collect());
        }
        if self.get_call(given).is_none() && self.get_measured(given).is_some() {
            let node = self.defer(given)?;
            return self.split_into_bits(given.span, node, size);
        }
        self.check_is_known(given, "a value from")?;
        let value = self.variables.get_value(given)?;
        let flags = get_flags(what, size.ok_or(count), value, given.span)?;
        Ok(flags.into_iter().map(BitState::Known).collect())
    }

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

    fn set_bits(&mut self, labels: &[String], flags: impl IntoIterator<Item = bool>) {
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
    let bits = flags.iter().rev();
    let number = bits.fold(0, |number, flag| (number << 1) | i64::from(*flag));
    Some(Value::Integer(number))
}

/// A value as bits: one bit if `size` is an error, which holds how many labels there are,
/// and else a register of that many, whose first bit is the lowest of a whole number.
fn get_flags(
    what: &str,
    size: std::result::Result<usize, usize>,
    value: Value,
    span: Span,
) -> Result<Vec<bool>> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let Ok(size) = size else {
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
