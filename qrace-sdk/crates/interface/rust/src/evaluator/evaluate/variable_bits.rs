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

//! The bits of a variable: `b` and `b[0]`, where `b` is bits that a block declares, an integer of
//! a size, or an alias of bits of which blocks declare some.

use std::collections::BTreeSet;

use qrace_control::Result;
use qrace_control::qasm::ast::{
    AssignmentOperator, Expression, ExpressionKind, Identifier, IndexElement, Operand, Span,
};

use crate::evaluator::errors::{get_invalid, get_unsupported};
use crate::evaluator::evaluate::declarations::combine;
use crate::evaluator::evaluate::quantum::{get_bits_number, get_operand, split_operand};
use crate::evaluator::evaluate::ranges::get_place;
use crate::evaluator::evaluate::{Evaluator, refuse};
use crate::evaluator::scopes::{Binding, NamedBit, VariableBit};
use crate::evaluator::values::{self, MAX_BITS, Value, ValueType, pick_bits};

/// Some bits of a variable, or of what an alias joins.
pub(super) struct VariableBits {
    name: Identifier,
    bits: Vec<NamedBit>,
}

impl VariableBits {
    /// How many bits they are.
    pub(super) fn count(&self) -> usize {
        self.bits.len()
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
        let number = self.read_variable_bits(&bits)?;
        Ok(Value::from_bits(number, bits.count() as u32))
    }

    /// Some bits of a variable as a number, the first its lowest bit.
    pub(super) fn read_variable_bits(&mut self, bits: &VariableBits) -> Result<i128> {
        let mut number = 0;
        for (place, bit) in bits.bits.iter().enumerate() {
            let is_one = match bit {
                NamedBit::Clbit(clbit) => self.read_clbit(bits.name.span, *clbit)?,
                NamedBit::OfVariable(bit) => {
                    let held = self.get_variable_number(&bits.name, bit)?;
                    pick_bits(held, &[bit.place]) == 1
                }
            };
            number |= i128::from(is_one) << place;
        }
        Ok(number)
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
        if !self.is_bit_alias(name) {
            self.get_variable(name)?;
        }
        let bits = self.select_variable_bits(name, indices)?;
        let given = self.get_value(value)?;
        // Only `+=` and the like read the bits: what is measured is known only in a run.
        let old = match op {
            AssignmentOperator::Assign => None,
            _ => Some(Value::integer(self.read_variable_bits(&bits)?)),
        };
        let value_type = ValueType::Bits {
            count: bits.count() as u32,
        };
        let new = combine(name, old, op, given, value_type)?;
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
            Some(Binding::BitAlias(_)) => {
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
        for (place, bit) in bits.bits.iter().enumerate() {
            let is_one = given >> place & 1 == 1;
            match bit {
                NamedBit::Clbit(clbit) => self.write_clbit(span, *clbit, is_one)?,
                NamedBit::OfVariable(bit) => self.set_bit(span, &bits.name, bit, is_one)?,
            }
        }
        Ok(())
    }

    /// `let name = value;` of bits that blocks declare, or of several joined by `++` of which
    /// blocks declare some.
    pub(super) fn declare_bit_alias(
        &mut self,
        name: &Identifier,
        value: &Expression,
    ) -> Result<()> {
        let bits = self.select_aliased_bits(value)?;
        let distinct: BTreeSet<&NamedBit> = bits.iter().collect();
        if distinct.len() < bits.len() {
            let message = format!("the alias '{}' has the same bit twice", name.name);
            return Err(get_invalid(value.span, message));
        }
        self.declare(name, Binding::BitAlias(bits))
    }

    /// Whether an alias is of bits that blocks declare, by any name in it.
    pub(super) fn is_of_block_bits(&self, value: &Expression) -> bool {
        match &value.kind {
            ExpressionKind::Concatenation { lhs, rhs } => {
                self.is_of_block_bits(lhs) || self.is_of_block_bits(rhs)
            }
            ExpressionKind::IndexExpression { collection, .. } => self.is_of_block_bits(collection),
            ExpressionKind::Identifier { name } => matches!(
                self.scopes.get(name),
                Some(
                    Binding::BitAlias(_)
                        | Binding::Variable {
                            value_type: ValueType::Bits { .. },
                            ..
                        }
                )
            ),
            _ => false,
        }
    }

    /// Whether a name is another name for bits of which blocks declare some.
    pub(super) fn is_bit_alias(&self, name: &Identifier) -> bool {
        matches!(self.scopes.get(&name.name), Some(Binding::BitAlias(_)))
    }

    /// The bits of a variable or a constant that indices pick, or all of them without an index.
    pub(super) fn select_variable_bits(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
    ) -> Result<VariableBits> {
        let all = self.get_all_bits(name)?;
        let size = all.len();
        let positions = match indices {
            [] => (0..size as i64).collect(),
            [index] => self.get_positions(name, index, size)?.0,
            _ => return refuse(name.span, "an index after an index"),
        };
        if positions.len() > MAX_BITS as usize {
            let message = format!("more than {MAX_BITS} bits are not used as one number");
            return Err(get_unsupported(name.span, message));
        }
        let mut bits = Vec::with_capacity(positions.len());
        for position in positions {
            bits.push(all[get_place(name, position, size)?].clone());
        }
        Ok(VariableBits {
            name: name.clone(),
            bits,
        })
    }

    /// Every bit a name has: those of a variable or a constant, or those an alias is of.
    fn get_all_bits(&self, name: &Identifier) -> Result<Vec<NamedBit>> {
        if let Some(Binding::BitAlias(bits)) = self.scopes.get(&name.name) {
            return Ok(bits.clone());
        }
        let (value_type, _) = self.get_typed_value(name)?;
        let Some(size) = value_type.get_bit_count() else {
            let message = format!("'{}' has no bits to pick: it has no size", name.name);
            return Err(get_invalid(name.span, message));
        };
        // The name was just found, so it has a scope.
        let scope = self.scopes.find_scope(&name.name).unwrap_or_default();
        let bits = (0..size).map(|place| {
            NamedBit::OfVariable(VariableBit {
                scope,
                name: name.name.clone(),
                place,
            })
        });
        Ok(bits.collect())
    }

    /// The bits that an alias names, of blocks and of the program.
    fn select_aliased_bits(&mut self, value: &Expression) -> Result<Vec<NamedBit>> {
        if let ExpressionKind::Concatenation { lhs, rhs } = &value.kind {
            let mut bits = self.select_aliased_bits(lhs)?;
            bits.extend(self.select_aliased_bits(rhs)?);
            return Ok(bits);
        }
        let Some(operand) = get_operand(value) else {
            let message = "an alias is of qubits or bits by their names: let pair = q[0:1];";
            return Err(get_invalid(value.span, message));
        };
        if !self.is_of_block_bits(value) {
            let clbits = self.select_clbits(&operand)?;
            return Ok(clbits.into_iter().map(NamedBit::Clbit).collect());
        }
        let (name, indices) = split_operand(&operand);
        let indices: Vec<&IndexElement> = indices.iter().collect();
        Ok(self.select_variable_bits(name, &indices)?.bits)
    }

    /// The type of a variable or a constant, and its value if it has one.
    fn get_typed_value(&self, name: &Identifier) -> Result<(ValueType, Option<Value>)> {
        match self.scopes.get(&name.name) {
            Some(Binding::Constant { value_type, value }) => Ok((*value_type, Some(*value))),
            _ => self.get_variable(name),
        }
    }

    /// The number of the variable or the constant a bit is of. `used` is the name the program
    /// reads it by.
    fn get_variable_number(&self, used: &Identifier, bit: &VariableBit) -> Result<i128> {
        match self.scopes.get_at(bit.scope, &bit.name) {
            Some(
                Binding::Constant {
                    value: Value::Integer(number, _),
                    ..
                }
                | Binding::Variable {
                    value: Some(Value::Integer(number, _)),
                    ..
                },
            ) => Ok(*number),
            _ => {
                let message = format!("'{}' is read before it is given a value", used.name);
                Err(get_invalid(used.span, message))
            }
        }
    }

    /// Gives one bit of a variable a value, and leaves its others as they are.
    fn set_bit(
        &mut self,
        span: Span,
        used: &Identifier,
        bit: &VariableBit,
        is_one: bool,
    ) -> Result<()> {
        let old = self.get_variable_number(used, bit)?;
        let changed = old & !(1 << bit.place) | i128::from(is_one) << bit.place;
        let slot = self.scopes.get_mut_at(bit.scope, &bit.name);
        if let Some(Binding::Variable { value_type, value }) = slot {
            let fitted = values::fit(Value::integer(changed), *value_type);
            *value = Some(fitted.map_err(|fault| get_invalid(span, fault))?);
        }
        Ok(())
    }
}
