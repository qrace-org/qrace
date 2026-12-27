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

//! Arrays of one dimension: `array[int, 4] name = {1, 2, 3, 4};`

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, AssignmentOperator, ClassicalType, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, IndexedIdentifier,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::declarations::combine;
use crate::evaluator::{Evaluator, refuse};
use crate::scopes::Binding;
use crate::values::{self, Value, ValueType};

/// The most values an array may have.
const MAX_ARRAY_SIZE: usize = 1 << 16;

impl Evaluator<'_> {
    /// `array[base_type, size] name = {values};`. Without values, each is 0 or false.
    pub(super) fn declare_array(
        &mut self,
        name: &Identifier,
        base_type: &ClassicalType,
        dimensions: &[Expression],
        initial: Option<&ast::Value>,
    ) -> Result<()> {
        self.check_is_outside_gates(name.span, "an array is declared")?;
        let [size] = dimensions else {
            return refuse(name.span, "an array of more than one dimension");
        };
        let size = self.get_array_size(size)?;
        let Some(value_type) = self.get_value_type(base_type)? else {
            return refuse(base_type.span, "an array of this type");
        };
        let values = match initial {
            None => vec![get_empty_value(value_type); size],
            Some(ast::Value::Expression(listed)) => self.get_listed(listed, value_type, size)?,
            Some(ast::Value::Measurement(_)) => {
                return refuse(name.span, "a measurement given to what is no bit");
            }
        };
        self.declare(name, Binding::Array { value_type, values })
    }

    /// Whether a name is that of an array.
    pub(super) fn is_array_name(&self, name: &str) -> bool {
        matches!(self.scopes.get(name), Some(Binding::Array { .. }))
    }

    /// The values of an array, by its name: what a `for` loop over it runs through.
    pub(super) fn get_array_values(&self, array: &Expression) -> Result<Vec<Value>> {
        if let ExpressionKind::Identifier { name } = &array.kind
            && let Some(Binding::Array { values, .. }) = self.scopes.get(name)
        {
            return Ok(values.clone());
        }
        Err(get_invalid(
            array.span,
            "a loop is over a range, a set or an array",
        ))
    }

    /// `name[index]`
    pub(super) fn get_array_member(
        &mut self,
        name: &Identifier,
        index: &IndexElement,
    ) -> Result<Value> {
        let place = self.get_array_place(name, index)?;
        match self.scopes.get(&name.name) {
            Some(Binding::Array { values, .. }) => Ok(values[place]),
            _ => Err(get_invalid(
                name.span,
                format!("'{}' is no array", name.name),
            )),
        }
    }

    /// `name[index] = value;`, or `name[index] += value;` and the like.
    pub(super) fn assign_array_member(
        &mut self,
        target: &IndexedIdentifier,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let name = &target.name;
        let [index] = target.indices.as_slice() else {
            return refuse(name.span, "an index after an index");
        };
        let place = self.get_array_place(name, index)?;
        let given = self.get_value(value)?;
        // `get_mut` gives the array itself, to change, where `get` gives it to read.
        let Some(Binding::Array { value_type, values }) = self.scopes.get_mut(&name.name) else {
            return Ok(());
        };
        let new = combine(name, Some(values[place]), op, given, *value_type)?;
        values[place] =
            values::fit(new, *value_type).map_err(|fault| get_invalid(value.span, fault))?;
        Ok(())
    }

    /// `sizeof(name)`: how many values an array has.
    pub(super) fn get_size_of(&self, target: &Expression) -> Result<Value> {
        if let ExpressionKind::Identifier { name } = &target.kind
            && let Some(Binding::Array { values, .. }) = self.scopes.get(name)
        {
            return Ok(Value::Integer(values.len() as i64));
        }
        Err(get_invalid(
            target.span,
            "sizeof is of an array, by its name",
        ))
    }

    fn get_array_size(&mut self, size: &Expression) -> Result<usize> {
        let number = self.get_integer(size)?;
        match usize::try_from(number) {
            Ok(count) if (1..=MAX_ARRAY_SIZE).contains(&count) => Ok(count),
            _ => {
                let message =
                    format!("an array has 1 to {MAX_ARRAY_SIZE} values, and not {number}");
                Err(get_unsupported(size.span, message))
            }
        }
    }

    /// The values of `{1, 2, 3}`, as values of the type of the array they start.
    fn get_listed(
        &mut self,
        listed: &Expression,
        value_type: ValueType,
        size: usize,
    ) -> Result<Vec<Value>> {
        let ExpressionKind::ArrayLiteral { values: listed } = &listed.kind else {
            let message = "an array starts with its values in braces: {1, 2, 3}";
            return Err(get_invalid(listed.span, message));
        };
        if listed.len() != size {
            let message = format!("an array of {size} values is given {}", listed.len());
            return Err(get_invalid(listed[0].span, message));
        }
        let mut values = Vec::with_capacity(size);
        for member in listed {
            let value = self.get_value(member)?;
            let fitted =
                values::fit(value, value_type).map_err(|fault| get_invalid(member.span, fault))?;
            values.push(fitted);
        }
        Ok(values)
    }

    /// The place in an array that an index names. One below zero counts from the end.
    fn get_array_place(&mut self, name: &Identifier, index: &IndexElement) -> Result<usize> {
        let IndexElement::Items(items) = index else {
            return refuse(name.span, "several members of an array at once");
        };
        let [IndexItem::Expression(position)] = items.as_slice() else {
            return refuse(name.span, "several members of an array at once");
        };
        let position = self.get_integer(position)?;
        let size = match self.scopes.get(&name.name) {
            Some(Binding::Array { values, .. }) => values.len() as i64,
            _ => 0,
        };
        let from_start = if position < 0 {
            position + size
        } else {
            position
        };
        if !(0..size).contains(&from_start) {
            let message = format!("'{}' has {size} values, and none at {position}", name.name);
            return Err(get_invalid(name.span, message));
        }
        Ok(from_start as usize)
    }
}

/// What a value of an array is before the program gives it one.
fn get_empty_value(value_type: ValueType) -> Value {
    match value_type {
        ValueType::Float => Value::Float(0.0),
        ValueType::Boolean => Value::Boolean(false),
        ValueType::Duration => Value::Duration(0.0),
        ValueType::Integer { .. } | ValueType::UnsignedInteger { .. } | ValueType::Bits { .. } => {
            Value::Integer(0)
        }
    }
}
