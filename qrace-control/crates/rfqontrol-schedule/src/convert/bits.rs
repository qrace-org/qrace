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
use super::{Converter, get_count, get_error};

/// The most bits that are read as one whole number, or given one.
const MAX_BITS: usize = 63;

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
        let flags = labels.iter().map(|label| self.bit_values.get(label));
        let flags = flags.collect::<Option<Vec<_>>>()?;
        if !is_register {
            return flags.first().map(|flag| Value::Bit(**flag));
        }
        if flags.len() > MAX_BITS {
            return None;
        }
        let bits = flags.iter().rev();
        let number = bits.fold(0, |number, flag| (number << 1) | i64::from(**flag));
        Some(Value::Integer(number))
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
        }
    }

    /// `bits = value;`, or with an operator: gives bits a value that is known here.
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
        let size = labels.len();

        // A string of bits is given bit by bit: it may be longer than a whole number is.
        if let ExpressionKind::BitstringLiteral { value: bits, width } = &value.kind
            && op == AssignmentOperator::Assign
        {
            if *width as usize != size {
                let message = format!(
                    "{} given a string of {}",
                    get_count(size, "bit is", "bits are"),
                    get_count(*width as usize, "bit", "bits")
                );
                return Err(invalid(value.span, &message));
            }
            let flags = (0..size).map(|place| (bits >> place) & 1 == 1);
            self.set_bits(&labels, flags);
            return Ok(());
        }

        let given = if self.get_call(value).is_some() {
            self.get_given(value)?
        } else {
            self.check_is_known(value, "a value from")?;
            self.variables.get_value(value)?
        };
        let given = match values::get_operator(op) {
            None => given,
            Some(operator) => {
                let Some(current) = self.get_bits_value(&labels, is_register) else {
                    let is_measured = |label| self.measured.contains_key(label);
                    if labels.iter().any(is_measured) {
                        let message = format!(
                            "a value from '{name}' is not converted yet: what is measured is \
                             not known before the program is run"
                        );
                        return Err(get_error(ErrorKind::Unsupported, span, &message));
                    }
                    return Err(invalid(span, &format!("'{name}' has no value yet")));
                };
                values::get_binary(operator, current, given)
                    .map_err(|(kind, message)| get_error(kind, span, &message))?
            }
        };
        if !is_register {
            let flag = values::get_bit(given).map_err(|fault| {
                let message = format!("the value that '{name}' is given {fault}");
                invalid(value.span, &message)
            })?;
            self.set_bits(&labels, [flag]);
            return Ok(());
        }
        let Value::Integer(number) = given else {
            let message = format!(
                "the value that the {size} bits of '{name}' are given is {}, not a whole \
                 number or a string of bits",
                values::get_kind_name(given)
            );
            return Err(invalid(value.span, &message));
        };
        if size > MAX_BITS {
            let message = format!(
                "a whole number given to more than {MAX_BITS} bits is not converted yet: \
                 '{name}' is given a string of bits"
            );
            return Err(get_error(ErrorKind::Unsupported, value.span, &message));
        }
        if number < 0 || number >> size != 0 {
            let message = format!(
                "the value that '{name}' is given is {number}, which does not fit in {}",
                get_count(size, "bit", "bits")
            );
            return Err(invalid(value.span, &message));
        }
        let flags = (0..size).map(|place| (number >> place) & 1 == 1);
        self.set_bits(&labels, flags);
        Ok(())
    }

    fn set_bits(&mut self, labels: &[String], flags: impl IntoIterator<Item = bool>) {
        self.has_bit_values = true;
        for (label, flag) in labels.iter().zip(flags) {
            self.measured.remove(label);
            self.bit_values.insert(label.clone(), flag);
        }
    }
}
