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

//! Arrays: `array[int, 2, 2] name = {{1, 2}, {3, 4}};`

use num_complex::Complex64;
use qrace_control::qasm::ast::{
    self, AssignmentOperator, ClassicalType, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem,
};
use qrace_control::{Error, Result};

use crate::evaluator::arrays::{Array, Part};
use crate::evaluator::errors::{get_invalid, get_unsupported};
use crate::evaluator::evaluate::declarations::combine;
use crate::evaluator::evaluate::ranges::get_place;
use crate::evaluator::evaluate::{Evaluator, refuse};
use crate::evaluator::scopes::Binding;
use crate::evaluator::values::{self, Value, ValueType};

/// The most values an array may have.
const MAX_ARRAY_SIZE: usize = 1 << 16;

impl Evaluator<'_> {
    /// `array[base_type, sizes] name = {values};`. Without values, each is 0 or false.
    pub(super) fn declare_array(
        &mut self,
        name: &Identifier,
        base_type: &ClassicalType,
        dimensions: &[Expression],
        initial: Option<&ast::Value>,
    ) -> Result<()> {
        self.check_is_outside_gates(name.span, "an array is declared")?;
        let sizes = self.get_array_sizes(dimensions)?;
        let Some(value_type) = self.get_value_type(base_type)? else {
            return refuse(base_type.span, "an array of this type");
        };
        let values = match initial {
            None => vec![get_empty_value(value_type); sizes.iter().product()],
            Some(ast::Value::Expression(listed)) => {
                self.get_values_of_sizes(listed, value_type, &sizes)?
            }
            Some(ast::Value::Measurement(_)) => {
                return refuse(name.span, "a measurement given to what is no bit");
            }
        };
        let binding = Binding::Array {
            value_type,
            array: Array { sizes, values },
            is_read_only: false,
        };
        self.declare(name, binding)
    }

    /// Whether a name is that of an array.
    pub(super) fn is_array_name(&self, name: &str) -> bool {
        matches!(self.scopes.get(name), Some(Binding::Array { .. }))
    }

    /// The values that a `for` loop over an array, or over a part of one, runs through.
    pub(super) fn get_loop_array(&mut self, array: &Expression) -> Result<Vec<Value>> {
        let Some(array_values) = self.find_array(array)? else {
            let message = "a loop is over a range, a set or an array";
            return Err(get_invalid(array.span, message));
        };
        if array_values.sizes.len() != 1 {
            let message = "a loop is over an array of one dimension";
            return Err(get_invalid(array.span, message));
        }
        Ok(array_values.values)
    }

    /// `name[index]`: the one value that indices name.
    pub(super) fn get_array_member(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
    ) -> Result<Value> {
        let part = self.select_part(name, indices)?;
        if !part.sizes.is_empty() {
            let message = format!("this is a part of the array '{}', and no value", name.name);
            return Err(get_invalid(name.span, message));
        }
        let (_, array) = self.get_array(name)?;
        Ok(array.values[part.list_places()[0]])
    }

    /// `name[index] = value;`, or `name[index] += value;` and the like. An array, or a part of
    /// one, is given an array of its sizes.
    pub(super) fn assign_to_array(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        self.check_can_change(name)?;
        let part = self.select_part(name, indices)?;
        let places = part.list_places();
        let new = if part.sizes.is_empty() {
            vec![self.get_new_member(name, places[0], op, value)?]
        } else if op == AssignmentOperator::Assign {
            let (value_type, _) = self.get_array(name)?;
            self.get_values_of_sizes(value, value_type, &part.sizes)?
        } else {
            let message = "an array is changed one value at a time";
            return Err(get_invalid(value.span, message));
        };
        self.set_array_values(name, &places, &new);
        Ok(())
    }

    /// `sizeof(name, dimension)`: how many values an array has along one of its dimensions, the
    /// first if none is named.
    pub(super) fn get_size_of(
        &mut self,
        target: &Expression,
        dimension: Option<&Expression>,
    ) -> Result<Value> {
        let Some(array) = self.find_array(target)? else {
            return Err(get_invalid(target.span, "sizeof is of an array"));
        };
        let number = match dimension {
            Some(dimension) => self.get_integer(dimension)?,
            None => 0,
        };
        let size = usize::try_from(number)
            .ok()
            .and_then(|n| array.sizes.get(n));
        match size {
            Some(size) => Ok(Value::integer(*size as i128)),
            None => {
                let count = array.sizes.len();
                let message = format!("this has {count} dimensions, and none at {number}");
                Err(get_invalid(target.span, message))
            }
        }
    }

    /// The part of an array that indices pick. Each index in brackets of its own, or after a
    /// comma, is of the next dimension: `a[0][1]` is `a[0, 1]`.
    pub(super) fn select_part(
        &mut self,
        name: &Identifier,
        indices: &[&IndexElement],
    ) -> Result<Part> {
        let (_, array) = self.get_array(name)?;
        let mut part = Part::new(&array.sizes);
        for index in indices {
            let IndexElement::Items(items) = index else {
                return refuse(name.span, "a set of the members of an array");
            };
            // The dimension of the next item: one that is picked from is gone, and one that is
            // kept is passed over.
            let mut dimension = 0;
            for item in items {
                let Some(size) = part.sizes.get(dimension).copied() else {
                    let message = format!("'{}' has fewer dimensions than indices", name.name);
                    return Err(get_invalid(name.span, message));
                };
                match item {
                    IndexItem::Expression(position) => {
                        let position = self.get_integer(position)?;
                        part.pick(dimension, get_place(name, position, size)?);
                    }
                    IndexItem::RangeDefinition(range) => {
                        let range = self.get_index_range(name, range, size)?;
                        if range.count == 0 {
                            let message = format!("a range names no member of '{}'", name.name);
                            return Err(get_invalid(name.span, message));
                        }
                        let (first, count) = (range.get(0) as usize, range.count as usize);
                        part.keep(dimension, first, range.step, count);
                        dimension += 1;
                    }
                }
            }
        }
        Ok(part)
    }

    /// The type of the values of an array, and the array.
    pub(super) fn get_array(&self, name: &Identifier) -> Result<(ValueType, &Array)> {
        match self.scopes.get(&name.name) {
            Some(Binding::Array {
                value_type, array, ..
            }) => Ok((*value_type, array)),
            _ => Err(get_invalid(
                name.span,
                format!("'{}' is no array", name.name),
            )),
        }
    }

    /// Refuses to change an array that a subroutine has as `readonly`.
    pub(super) fn check_can_change(&self, name: &Identifier) -> Result<()> {
        match self.scopes.get(&name.name) {
            Some(Binding::Array {
                is_read_only: true, ..
            }) => {
                let message = format!("'{}' is readonly, and keeps its values", name.name);
                Err(get_invalid(name.span, message))
            }
            _ => Ok(()),
        }
    }

    /// Gives values of an array new ones, each at its place.
    pub(super) fn set_array_values(&mut self, name: &Identifier, places: &[usize], new: &[Value]) {
        // `get_mut` gives the array itself, to change, where `get` gives it to read.
        if let Some(Binding::Array { array, .. }) = self.scopes.get_mut(&name.name) {
            for (place, value) in places.iter().zip(new) {
                array.values[*place] = *value;
            }
        }
    }

    /// A copy of the array, or of the part of one, that an expression names. None if it names
    /// none.
    fn find_array(&mut self, expression: &Expression) -> Result<Option<Array>> {
        let Some((name, indices)) = get_name_and_indices(expression) else {
            return Ok(None);
        };
        if !self.is_array_name(&name.name) {
            return Ok(None);
        }
        let part = self.select_part(&name, &indices)?;
        let (_, array) = self.get_array(&name)?;
        Ok(Some(array.get_part(&part)))
    }

    /// The value at a place of an array after an assignment to it.
    fn get_new_member(
        &mut self,
        name: &Identifier,
        place: usize,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<Value> {
        let given = self.get_value(value)?;
        let (value_type, array) = self.get_array(name)?;
        let new = combine(name, Some(array.values[place]), op, given, value_type)?;
        self.fit(value.span, new, value_type)
    }

    /// The sizes of an array as they are declared. All of its values are no more than an array
    /// may have.
    pub(super) fn get_array_sizes(&mut self, dimensions: &[Expression]) -> Result<Vec<usize>> {
        let mut sizes = Vec::with_capacity(dimensions.len());
        let mut value_count: usize = 1;
        for dimension in dimensions {
            let number = self.get_integer(dimension)?;
            let size = usize::try_from(number).unwrap_or(0);
            value_count = value_count.saturating_mul(size);
            if !(1..=MAX_ARRAY_SIZE).contains(&value_count) {
                let message =
                    format!("an array has 1 to {MAX_ARRAY_SIZE} values, and one of this size not");
                return Err(get_unsupported(dimension.span, message));
            }
            sizes.push(size);
        }
        Ok(sizes)
    }

    /// The values an expression gives an array of some sizes and a type of value: `{1, 2, 3}`,
    /// `{{1, 2}, {3, 4}}`, or another array.
    fn get_values_of_sizes(
        &mut self,
        expression: &Expression,
        value_type: ValueType,
        sizes: &[usize],
    ) -> Result<Vec<Value>> {
        if let ExpressionKind::ArrayLiteral { values: listed } = &expression.kind {
            return self.get_listed(expression, listed, value_type, sizes);
        }
        let Some(array) = self.find_array(expression)? else {
            let message = "an array is given values in braces, as {1, 2, 3}, or another array";
            return Err(get_invalid(expression.span, message));
        };
        if array.sizes != sizes {
            return Err(get_size_error(expression, sizes, &array.sizes));
        }
        let mut values = Vec::with_capacity(array.values.len());
        for value in array.values {
            values.push(self.fit(expression.span, value, value_type)?);
        }
        Ok(values)
    }

    /// The values of `{1, 2, 3}`, or of a list of arrays, one for each place of the first
    /// dimension.
    fn get_listed(
        &mut self,
        list: &Expression,
        listed: &[Expression],
        value_type: ValueType,
        sizes: &[usize],
    ) -> Result<Vec<Value>> {
        let (size, sizes_of_member) = (sizes[0], &sizes[1..]);
        if listed.len() != size {
            return Err(get_size_error(list, &[size], &[listed.len()]));
        }
        let mut values = Vec::new();
        for member in listed {
            if sizes_of_member.is_empty() {
                let value = self.get_value(member)?;
                values.push(self.fit(member.span, value, value_type)?);
            } else {
                values.extend(self.get_values_of_sizes(member, value_type, sizes_of_member)?);
            }
        }
        Ok(values)
    }
}

/// The name an expression starts with, and every index after it: `a[0][1:2]`. None for an
/// expression of another kind.
pub(super) fn get_name_and_indices(
    expression: &Expression,
) -> Option<(Identifier, Vec<&IndexElement>)> {
    match &expression.kind {
        ExpressionKind::Identifier { name } => {
            let name = Identifier {
                span: expression.span,
                name: name.clone(),
            };
            Some((name, Vec::new()))
        }
        ExpressionKind::IndexExpression { collection, index } => {
            let (name, mut indices) = get_name_and_indices(collection)?;
            indices.push(index);
            Some((name, indices))
        }
        _ => None,
    }
}

fn get_size_error(given: &Expression, wanted: &[usize], sizes: &[usize]) -> Error {
    let message = format!(
        "an array of {} values is given {}",
        describe_sizes(wanted),
        describe_sizes(sizes)
    );
    get_invalid(given.span, message)
}

/// The sizes of an array as `2 x 3`.
pub(super) fn describe_sizes(sizes: &[usize]) -> String {
    let sizes: Vec<String> = sizes.iter().map(usize::to_string).collect();
    sizes.join(" x ")
}

/// What a value of an array is before the program gives it one.
fn get_empty_value(value_type: ValueType) -> Value {
    match value_type {
        ValueType::Float | ValueType::Angle { .. } => Value::Float(0.0),
        ValueType::Complex => Value::Complex(Complex64::ZERO),
        ValueType::Boolean => Value::Boolean(false),
        ValueType::Duration => Value::Duration(0.0),
        ValueType::Integer { .. } | ValueType::UnsignedInteger { .. } | ValueType::Bits { .. } => {
            // 0 fits each of these, with the size of each.
            values::fit(Value::integer(0), value_type).unwrap_or(Value::integer(0))
        }
    }
}
