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

//! The bits of a variable: `b` and `b[0]`, where `b` is bits that a block declares, or an
//! integer of a size.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    AssignmentOperator, Expression, Identifier, IndexElement, Operand, Span,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::declarations::combine;
use crate::evaluator::quantum::{get_bits_number, split_operand};
use crate::evaluator::ranges::get_place;
use crate::evaluator::{Evaluator, refuse};
use crate::scopes::Binding;
use crate::values::{self, MAX_UNSIGNED_BITS, Value, ValueType, pick_bits};

/// Some bits of a variable, each by its place in it: 0 is the lowest.
pub(super) struct VariableBits {
    name: Identifier,
    places: Vec<usize>,
}

impl VariableBits {
    /// How many bits they are.
    pub(super) fn count(&self) -> usize {
        self.places.len()
    }
}

impl Evaluator<'_> {
    /// `b[0]` or `b[0:1]`: some bits of a variable as a number, the first its lowest bit.
    pub(super) fn get_variable_bits(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
    ) -> Result<Value> {
        let bits = self.select_variable_bits(name, indices)?;
        self.read_variable_bits(&bits).map(Value::Integer)
    }

    /// Some bits of a variable as a number, the first its lowest bit.
    pub(super) fn read_variable_bits(&self, bits: &VariableBits) -> Result<i64> {
        let number = self.get_variable_number(&bits.name)?;
        Ok(pick_bits(number, &bits.places))
    }

    /// `b[0] = value;`, or `b[0] ^= value;` and the like.
    pub(super) fn assign_variable_bits(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        // A constant is refused here.
        self.get_variable(name)?;
        let bits = self.select_variable_bits(name, indices)?;
        let given = self.get_value(value)?;
        let old = self.read_variable_bits(&bits)?;
        let value_type = ValueType::Bits {
            count: bits.count() as u32,
        };
        let new = combine(name, Some(Value::Integer(old)), op, given, value_type)?;
        self.set_variable_bits(value.span, &bits, new)
    }

    /// The bits of a variable that a measurement goes into. None if its target is no variable,
    /// but bits of the program.
    pub(super) fn find_variable_bits(
        &mut self,
        target: Option<&Operand>,
    ) -> Result<Option<VariableBits>> {
        let Some(target) = target else {
            return Ok(None);
        };
        let (name, indices) = split_operand(target);
        let is_whole = indices.is_empty();
        match self.scopes.get(&name.name) {
            Some(Binding::Variable { value_type, .. })
                if !is_whole || matches!(value_type, ValueType::Bits { .. }) =>
            {
                let indices: Vec<&IndexElement> = indices.iter().collect();
                Ok(Some(self.select_variable_bits(name, &indices)?))
            }
            _ => Ok(None),
        }
    }

    /// The variable that a whole measurement goes into, and its type. None if its target is no
    /// variable, or some of the bits of one.
    pub(super) fn find_variable<'program>(
        &self,
        target: Option<&'program Operand>,
    ) -> Option<(&'program Identifier, ValueType)> {
        let Some(Operand::Identifier(name)) = target else {
            return None;
        };
        match self.scopes.get(&name.name) {
            Some(Binding::Variable { value_type, .. }) => Some((name, *value_type)),
            _ => None,
        }
    }

    /// Gives some bits of a variable the bits of a number, and leaves its others as they are.
    pub(super) fn set_variable_bits(
        &mut self,
        span: Span,
        bits: &VariableBits,
        value: Value,
    ) -> Result<()> {
        let given = get_bits_number(span, value, bits.count())?;
        let mut number = self.get_variable_number(&bits.name)?;
        for (place_in_given, place) in bits.places.iter().enumerate() {
            let bit = given >> place_in_given & 1;
            number = number & !(1 << place) | bit << place;
        }
        let (value_type, _) = self.get_variable(&bits.name)?;
        let fitted = values::fit(Value::Integer(number), value_type);
        let new = fitted.map_err(|fault| get_invalid(span, fault))?;
        self.set_variable(&bits.name, new);
        Ok(())
    }

    /// The bits of a variable or a constant that indices pick, or all of them without an index.
    pub(super) fn select_variable_bits(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
    ) -> Result<VariableBits> {
        let (value_type, _) = self.get_typed_value(name)?;
        let Some(size) = value_type.get_bit_count() else {
            let message = format!("'{}' has no bits to pick: it has no size", name.name);
            return Err(get_invalid(name.span, message));
        };
        let positions = match indices {
            [] => (0..size as i64).collect(),
            [index] => self.get_positions(name, index, size)?.0,
            _ => return refuse(name.span, "an index after an index"),
        };
        if positions.len() > MAX_UNSIGNED_BITS as usize {
            let message = format!("more than {MAX_UNSIGNED_BITS} bits are not used as one number");
            return Err(get_unsupported(name.span, message));
        }
        let mut places = Vec::with_capacity(positions.len());
        for position in positions {
            places.push(get_place(name, position, size)?);
        }
        Ok(VariableBits {
            name: name.clone(),
            places,
        })
    }

    /// The type of a variable or a constant, and its value if it has one.
    fn get_typed_value(&self, name: &Identifier) -> Result<(ValueType, Option<Value>)> {
        match self.scopes.get(&name.name) {
            Some(Binding::Constant { value_type, value }) => Ok((*value_type, Some(*value))),
            _ => self.get_variable(name),
        }
    }

    fn get_variable_number(&self, name: &Identifier) -> Result<i64> {
        match self.get_typed_value(name)? {
            (_, Some(Value::Integer(number))) => Ok(number),
            _ => {
                let message = format!("'{}' is read before it is given a value", name.name);
                Err(get_invalid(name.span, message))
            }
        }
    }
}
