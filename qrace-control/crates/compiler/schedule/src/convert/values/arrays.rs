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

//! The numbers of a program: what an expression of constants comes to.

//! Arrays: variables of several elements of one type, in up to seven dimensions.

use std::collections::BTreeMap;

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    AccessControl, ArrayReferenceDimensions, AssignmentOperator, ClassicalArgument, ClassicalType,
    ClassicalTypeKind, DiscreteSet, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, IndexedIdentifier, RangeDefinition, Span,
};

use super::super::get_error;
use super::super::options::Input;
use super::{
    TYPES, Type, Value, Variables, get_binary, get_input_value, get_not_known, get_operator,
    get_typed,
};

/// The most dimensions an array has.
const MAX_DIMENSIONS: usize = 7;
/// The most elements an array has.
const MAX_ELEMENTS: usize = 65_536;

/// An array a program has declared. Its elements are in the order of its indexes, the last
/// index changing first.
#[derive(Debug, Clone)]
pub(crate) struct Array {
    kind: Type,
    dimensions: Vec<usize>,
    /// None for an element that has no value yet.
    values: Vec<Option<Value>>,
    /// The nodes of the elements that are worked out from what is measured, by place: one
    /// is what its element is while that has no value in `values`.
    computed: BTreeMap<usize, usize>,
    /// Whether it is an argument of a subroutine that may only be read.
    is_readonly: bool,
    /// Whether a `cal` declared it: calibrations see it, and the program does not.
    is_of_calibration: bool,
}

impl Array {
    fn is_computed(&self, place: usize) -> bool {
        self.values[place].is_none() && self.computed.contains_key(&place)
    }
}

/// The elements of an array that indexes pick.
struct Selection {
    /// Where each is among the values of the array.
    places: Vec<usize>,
    /// How many of the dimensions no single index was given for.
    free: usize,
    /// How many elements each of those dimensions has in the selection.
    shape: Vec<usize>,
    /// The indexes as they are written in an error: `[1, 0]`.
    text: String,
}

fn invalid(span: Span, message: &str) -> rfqontrol_error::Error {
    get_error(ErrorKind::InvalidInput, span, message)
}

fn unsupported(span: Span, message: &str) -> rfqontrol_error::Error {
    get_error(ErrorKind::Unsupported, span, message)
}

/// The name of what is indexed, and the indexes after it, in the order they are written.
pub(super) fn get_indexed(expression: &Expression) -> Option<(Named<'_>, Vec<&IndexElement>)> {
    let mut indexes = Vec::new();
    let mut inner = expression;
    loop {
        match &inner.kind {
            ExpressionKind::IndexExpression { collection, index } => {
                indexes.push(index);
                inner = collection;
            }
            ExpressionKind::Identifier { name } => {
                indexes.reverse();
                return Some(((name.as_str(), inner.span), indexes));
            }
            _ => return None,
        }
    }
}

/// A name and where it is written.
type Named<'a> = (&'a str, Span);

impl Variables {
    /// The innermost array of a name, if no constant or variable of a block inside hides it.
    pub(super) fn get_array(&self, name: &str) -> Option<&Array> {
        let array = self.get_any_array(name)?;
        (array.is_of_calibration == self.sees_only_constants).then_some(array)
    }

    /// Whether the name is of an array that is not seen here: one of the program in a
    /// `cal`, or one of a `cal` in the program.
    pub(super) fn is_array_hidden(&self, name: &str) -> bool {
        self.get_any_array(name).is_some() && self.get_array(name).is_none()
    }

    /// Whether the name is of an array that a `cal` declared and the program does not see.
    pub(super) fn is_array_of_calibration(&self, name: &str) -> bool {
        let array = self.get_any_array(name);
        array.is_some_and(|array| array.is_of_calibration) && !self.sees_only_constants
    }

    /// The arrays that a `cal` declared, as a calibration or what it uses sees them: to be
    /// read and not changed.
    pub(super) fn get_arrays_of_calibration(&self) -> BTreeMap<String, Array> {
        let arrays = self.arrays.first().into_iter().flatten();
        let seen = arrays.filter(|(_, array)| array.is_of_calibration);
        seen.map(|(name, array)| {
            let array = Array {
                is_readonly: true,
                is_of_calibration: false,
                ..array.clone()
            };
            (name.clone(), array)
        })
        .collect()
    }

    fn get_any_array(&self, name: &str) -> Option<&Array> {
        let scopes = self.scopes.iter().zip(&self.arrays).rev();
        for (scope, arrays) in scopes {
            if scope.contains_key(name) {
                return None;
            }
            if let Some(array) = arrays.get(name) {
                return Some(array);
            }
        }
        None
    }

    fn get_array_mut(&mut self, name: &str) -> Option<&mut Array> {
        let sees_only_constants = self.sees_only_constants;
        let scopes = self.scopes.iter().zip(&mut self.arrays).rev();
        for (scope, arrays) in scopes {
            if scope.contains_key(name) {
                return None;
            }
            if let Some(array) = arrays.get_mut(name) {
                return (array.is_of_calibration == sees_only_constants).then_some(array);
            }
        }
        None
    }

    pub(crate) fn has_array(&self, name: &str) -> bool {
        self.get_array(name).is_some()
    }

    /// Declares `array[<type>, <dimensions>] <identifier>;`, with the elements it is given,
    /// if any: a list for each dimension, `{{1, 2}, {3, 4}}`, or an array of the same shape.
    pub(crate) fn add_array(
        &mut self,
        base_type: &ClassicalType,
        dimensions: &[Expression],
        identifier: &Identifier,
        value: Option<&Expression>,
    ) -> Result<()> {
        let name = &identifier.name;
        let mut array = self.get_new_array(base_type, dimensions, identifier)?;
        array.is_of_calibration = self.sees_only_constants;
        if let Some(value) = value {
            array.values = self.get_elements(name, &array, value)?;
        }
        if let Some(arrays) = self.arrays.last_mut() {
            arrays.insert(name.clone(), array);
        }
        Ok(())
    }

    /// Declares `input array[<type>, <dimensions>] <identifier>;` with the elements it was
    /// given: a list of them, with a list in it for each dimension after the first. It is
    /// read and not changed.
    pub(crate) fn add_input_array(
        &mut self,
        base_type: &ClassicalType,
        dimensions: &[Expression],
        identifier: &Identifier,
        input: &Input,
    ) -> Result<()> {
        let name = &identifier.name;
        let mut array = self.get_new_array(base_type, dimensions, identifier)?;
        let mut values = Vec::with_capacity(array.values.len());
        add_input_elements(
            array.kind,
            &array.dimensions,
            identifier,
            input,
            &mut values,
        )?;
        array.values = values;
        array.is_readonly = true;
        if let Some(arrays) = self.arrays.last_mut() {
            arrays.insert(name.clone(), array);
        }
        Ok(())
    }

    /// An array of that type and those dimensions, whose elements have no value yet.
    fn get_new_array(
        &self,
        base_type: &ClassicalType,
        dimensions: &[Expression],
        identifier: &Identifier,
    ) -> Result<Array> {
        let name = &identifier.name;
        Self::check_name(identifier)?;
        let Some(kind) = self.get_type(base_type)? else {
            let message = format!("the elements of the array '{name}' are not {TYPES}");
            return Err(unsupported(base_type.span, &message));
        };
        if dimensions.is_empty() || dimensions.len() > MAX_DIMENSIONS {
            let message = format!("an array has 1 to {MAX_DIMENSIONS} dimensions");
            return Err(invalid(identifier.span, &message));
        }
        let mut sizes = Vec::new();
        let mut count = 1_usize;
        for dimension in dimensions {
            let size = usize::try_from(self.get_integer(dimension)?).ok();
            let size = size
                .filter(|size| *size > 0)
                .ok_or_else(|| invalid(dimension.span, "a dimension of an array is 1 or more"))?;
            count = count.saturating_mul(size);
            sizes.push(size);
        }
        if count > MAX_ELEMENTS {
            let message = format!("an array has at most {MAX_ELEMENTS} elements, not {count}");
            return Err(invalid(identifier.span, &message));
        }
        Ok(Array {
            kind,
            dimensions: sizes,
            values: vec![None; count],
            computed: BTreeMap::new(),
            is_readonly: false,
            is_of_calibration: false,
        })
    }

    /// The elements that an array of the shape and type of `array`, named `name`, is given.
    fn get_elements(
        &self,
        name: &str,
        array: &Array,
        value: &Expression,
    ) -> Result<Vec<Option<Value>>> {
        let typed = |element: Value, span: Span| {
            get_typed(array.kind, element, false).map_err(|fault| {
                let message = format!("an element that '{name}' is given {fault}");
                invalid(span, &message)
            })
        };
        if let Some(given) = self.get_part(value, &array.dimensions, name)? {
            return given
                .into_iter()
                .map(|element| {
                    element
                        .map(|element| typed(element, value.span))
                        .transpose()
                })
                .collect();
        }
        let mut values = Vec::with_capacity(array.values.len());
        self.add_elements(name, &array.dimensions, value, &typed, &mut values)?;
        Ok(values)
    }

    /// The elements of the array, or of the part of one, that an expression names, if it
    /// names one: `other`, `other[1:2]`, `other[0]` of an array of two dimensions. They are
    /// for `name`, which takes that `shape`.
    fn get_part(
        &self,
        value: &Expression,
        shape: &[usize],
        name: &str,
    ) -> Result<Option<Vec<Option<Value>>>> {
        let Some((identifier, indexes)) = get_indexed(value) else {
            return Ok(None);
        };
        let Some(other) = self.get_array(identifier.0) else {
            return Ok(None);
        };
        let selection = self.select(identifier, other, &indexes)?;
        if selection.shape != shape {
            let get_text = |shape: &[usize]| match shape {
                [] => "one element".to_owned(),
                shape => {
                    let sizes: Vec<String> = shape.iter().map(usize::to_string).collect();
                    format!("{} elements", sizes.join(" by "))
                }
            };
            let message = format!(
                "'{name}' is given an array of another shape: {}, not {}",
                get_text(&selection.shape),
                get_text(shape)
            );
            return Err(invalid(value.span, &message));
        }
        if selection
            .places
            .iter()
            .any(|place| other.is_computed(*place))
        {
            return Err(get_not_known(identifier.0, value.span));
        }
        let values = selection.places.iter().map(|place| other.values[*place]);
        Ok(Some(values.collect()))
    }

    /// Adds the elements of one list of an array literal, which has a list in it for each
    /// dimension after the first.
    fn add_elements(
        &self,
        name: &str,
        dimensions: &[usize],
        value: &Expression,
        typed: &dyn Fn(Value, Span) -> Result<Value>,
        values: &mut Vec<Option<Value>>,
    ) -> Result<()> {
        let Some((size, rest)) = dimensions.split_first() else {
            let element = self.get_value(value)?;
            values.push(Some(typed(element, value.span)?));
            return Ok(());
        };
        let ExpressionKind::ArrayLiteral { values: elements } = &value.kind else {
            let message = format!(
                "'{name}' is given a list of {size} in braces here, or an array of its shape"
            );
            return Err(invalid(value.span, &message));
        };
        if elements.len() != *size {
            let message = format!("'{name}' has {size} here, and is given {}", elements.len());
            return Err(invalid(value.span, &message));
        }
        elements
            .iter()
            .try_for_each(|element| self.add_elements(name, rest, element, typed, values))
    }

    /// The elements of an array that the indexes after its name pick.
    fn select(
        &self,
        (name, span): Named<'_>,
        array: &Array,
        indexes: &[&IndexElement],
    ) -> Result<Selection> {
        // One index for a dimension: a place, a range, or a set of places in braces.
        enum Picked<'a> {
            Item(&'a IndexItem),
            Set(&'a DiscreteSet),
        }
        let mut items = Vec::new();
        for index in indexes {
            match index {
                IndexElement::Items(listed) => items.extend(listed.iter().map(Picked::Item)),
                IndexElement::DiscreteSet(set) => items.push(Picked::Set(set)),
            }
        }
        let count = array.dimensions.len();
        if items.len() > count {
            let message = format!(
                "'{name}' has {count} dimension{}, and is given {} indexes",
                if count == 1 { "" } else { "s" },
                items.len()
            );
            return Err(invalid(span, &message));
        }
        let mut places = vec![0_usize];
        let mut shape = Vec::new();
        let mut text = Vec::new();
        for (dimension, size) in array.dimensions.iter().enumerate() {
            let chosen = match items.get(dimension) {
                Some(Picked::Item(IndexItem::Expression(index))) => {
                    let place = self.get_place(name, index, *size)?;
                    text.push(place.to_string());
                    vec![place]
                }
                Some(Picked::Item(IndexItem::RangeDefinition(range))) => {
                    let chosen = self.get_range(name, range, *size)?;
                    shape.push(chosen.len());
                    chosen
                }
                Some(Picked::Set(set)) => {
                    let chosen = set.values.iter();
                    let chosen = chosen.map(|index| self.get_place(name, index, *size));
                    let chosen = chosen.collect::<Result<Vec<usize>>>()?;
                    shape.push(chosen.len());
                    chosen
                }
                None => {
                    shape.push(*size);
                    (0..*size).collect()
                }
            };
            places = places
                .iter()
                .flat_map(|place| chosen.iter().map(move |index| place * size + index))
                .collect();
        }
        Ok(Selection {
            places,
            free: shape.len(),
            shape,
            text: format!("{name}[{}]", text.join(", ")),
        })
    }

    /// An index of a dimension of `size`, counted from its end if it is negative.
    fn get_place(&self, name: &str, index: &Expression, size: usize) -> Result<usize> {
        let given = self.get_integer(index)?;
        let from_start = if given < 0 {
            given + size as i64
        } else {
            given
        };
        let place = usize::try_from(from_start)
            .ok()
            .filter(|place| *place < size);
        place.ok_or_else(|| {
            let message = format!(
                "the index {given} is not one of the {size} of '{name}', which are 0 to {} or \
                 -{size} to -1",
                size - 1
            );
            invalid(index.span, &message)
        })
    }

    /// The indexes of a dimension of `size` that `[start:end]` or `[start:step:end]` picks,
    /// its end among them.
    fn get_range(&self, name: &str, range: &RangeDefinition, size: usize) -> Result<Vec<usize>> {
        let step = match &range.step {
            Some(step) => self.get_integer(step)?,
            None => 1,
        };
        if step == 0 {
            return Err(invalid(range.span, "the step of a range is not 0"));
        }
        let get_end = |part: &Option<Expression>, is_start: bool| match part {
            Some(part) => self.get_place(name, part, size).map(|place| place as i64),
            None if is_start == (step > 0) => Ok(0),
            None => Ok(size as i64 - 1),
        };
        let (start, end) = (get_end(&range.start, true)?, get_end(&range.end, false)?);
        let mut places = Vec::new();
        let mut place = start;
        while (step > 0 && place <= end) || (step < 0 && place >= end) {
            places.push(place as usize);
            place += step;
        }
        Ok(places)
    }

    /// The element that `name[indexes]` names, to be given a value that is worked out from
    /// what is measured: its place and its type.
    pub(in super::super) fn get_element_place(
        &self,
        indexed: &IndexedIdentifier,
    ) -> Result<(usize, Type)> {
        let identifier = (indexed.name.name.as_str(), indexed.name.span);
        let Some(array) = self.get_array(identifier.0) else {
            return Err(self.get_unknown(identifier.0, identifier.1));
        };
        if array.is_readonly {
            let message = format!("'{}' is readonly, and is not changed", identifier.0);
            return Err(invalid(identifier.1, &message));
        }
        let indexes: Vec<&IndexElement> = indexed.indices.iter().collect();
        let selection = self.select(identifier, array, &indexes)?;
        match (selection.free, selection.places.first()) {
            (0, Some(place)) => Ok((*place, array.kind)),
            _ => Err(unsupported(
                indexed.span,
                "what is worked out from what is measured is given to one element of an \
                 array at a time",
            )),
        }
    }

    /// Makes an element of an array what the node is.
    pub(in super::super) fn set_computed_element(&mut self, name: &str, place: usize, node: usize) {
        if let Some(array) = self.get_array_mut(name) {
            array.values[place] = None;
            array.computed.insert(place, node);
        }
    }

    /// What the element at a place of an array is now: its value, or its node.
    pub(in super::super) fn get_element_state(
        &self,
        name: &str,
        place: usize,
    ) -> (Option<Value>, Option<usize>) {
        let Some(array) = self.get_array(name) else {
            return (None, None);
        };
        let value = array.values.get(place).copied().flatten();
        (value, array.computed.get(&place).copied())
    }

    /// The dimensions of an array.
    pub(in super::super) fn get_dimensions(&self, name: &str) -> Vec<usize> {
        self.get_array(name)
            .map_or_else(Vec::new, |array| array.dimensions.clone())
    }

    /// The node of `name[indexes]`, if it is an element that is worked out from what is
    /// measured. None for what is not, and for what cannot be read, which is refused where
    /// it is worked out.
    pub(in super::super) fn get_computed_element(&self, expression: &Expression) -> Option<usize> {
        let (identifier, indexes) = get_indexed(expression)?;
        let array = self.get_array(identifier.0)?;
        if array.computed.is_empty() {
            return None;
        }
        let selection = self.select(identifier, array, &indexes).ok()?;
        let place = *selection.places.first()?;
        (selection.free == 0 && array.is_computed(place)).then(|| array.computed[&place])
    }

    /// The value of `name[indexes]`, if the name is of an array.
    pub(super) fn get_element(&self, expression: &Expression) -> Result<Option<Value>> {
        let Some((identifier, indexes)) = get_indexed(expression) else {
            return Ok(None);
        };
        // An array of the program is a variable, which a 'cal' does not see.
        if self.is_array_hidden(identifier.0) {
            return Err(self.get_unknown(identifier.0, identifier.1));
        }
        let Some(array) = self.get_array(identifier.0) else {
            return Ok(None);
        };
        let selection = self.select(identifier, array, &indexes)?;
        if selection.free > 0 {
            let message = format!(
                "a part of '{}' is no value here: an element has an index for each dimension. \
                 A part is given to an array of its shape, or run over by a 'for'",
                identifier.0
            );
            return Err(invalid(expression.span, &message));
        }
        let place = selection.places.first();
        if place.is_some_and(|place| array.is_computed(*place)) {
            return Err(get_not_known(identifier.0, expression.span));
        }
        let value = place.and_then(|place| array.values[*place]);
        value.map(Some).ok_or_else(|| {
            let message = format!("'{}' has no value yet", selection.text);
            invalid(expression.span, &message)
        })
    }

    /// Gives an element of an array a value: `name[indexes] = value;`, or with an operator.
    pub(crate) fn assign_element(
        &mut self,
        span: Span,
        indexed: &IndexedIdentifier,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let identifier = (indexed.name.name.as_str(), indexed.name.span);
        let Some(array) = self.get_array(identifier.0) else {
            return Err(self.get_unknown(identifier.0, identifier.1));
        };
        if array.is_readonly {
            let message = format!("'{}' is readonly, and is not changed", identifier.0);
            return Err(invalid(identifier.1, &message));
        }
        let indexes: Vec<&IndexElement> = indexed.indices.iter().collect();
        let selection = self.select(identifier, array, &indexes)?;
        if selection.free > 0 {
            return self.assign_part(span, indexed, op, value, selection);
        }
        let Some(place) = selection.places.first().copied() else {
            return Ok(());
        };
        let given = self.get_value(value)?;
        let given = match get_operator(op) {
            None => given,
            Some(operator) => {
                if array.is_computed(place) {
                    return Err(get_not_known(identifier.0, indexed.span));
                }
                let Some(current) = array.values[place] else {
                    let message = format!("'{}' has no value yet", selection.text);
                    return Err(invalid(indexed.span, &message));
                };
                get_binary(operator, current, given)
                    .map_err(|(kind, message)| get_error(kind, span, &message))?
            }
        };
        let given = get_typed(array.kind, given, false).map_err(|fault| {
            let message = format!("the value that '{}' is given {fault}", selection.text);
            invalid(indexed.span, &message)
        })?;
        if let Some(array) = self.get_array_mut(identifier.0) {
            array.values[place] = Some(given);
            array.computed.remove(&place);
        }
        Ok(())
    }

    /// Gives a part of an array the elements of an array, or of a part of one, of its shape:
    /// `name[0] = other;`, `name[1:2] = other[{0, 3}];`.
    fn assign_part(
        &mut self,
        span: Span,
        indexed: &IndexedIdentifier,
        op: AssignmentOperator,
        value: &Expression,
        selection: Selection,
    ) -> Result<()> {
        let name = indexed.name.name.as_str();
        if get_operator(op).is_some() {
            let message = "a part of an array is given its elements with '=', or one at a time";
            return Err(invalid(span, message));
        }
        let Some(array) = self.get_array(name) else {
            return Ok(());
        };
        let kind = array.kind;
        let Some(given) = self.get_part(value, &selection.shape, name)? else {
            let message = format!(
                "a part of '{name}' is given an array, or a part of one, of its shape; an \
                 element has an index for each dimension"
            );
            return Err(invalid(value.span, &message));
        };
        let mut typed = Vec::with_capacity(given.len());
        for element in given {
            let element = element
                .map(|element| get_typed(kind, element, false))
                .transpose()
                .map_err(|fault| {
                    let message = format!("an element that '{name}' is given {fault}");
                    invalid(value.span, &message)
                })?;
            typed.push(element);
        }
        if let Some(array) = self.get_array_mut(name) {
            for (place, element) in selection.places.iter().zip(typed) {
                array.computed.remove(place);
                array.values[*place] = element;
            }
        }
        Ok(())
    }

    /// Gives an array all its elements: `name = {1, 2};` or `name = other;`.
    pub(crate) fn assign_array(
        &mut self,
        span: Span,
        identifier: &Identifier,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        let name = &identifier.name;
        let Some(array) = self.get_array(name) else {
            return Err(self.get_unknown(name, identifier.span));
        };
        if array.is_readonly {
            let message = format!("'{name}' is readonly, and is not changed");
            return Err(invalid(identifier.span, &message));
        }
        if get_operator(op).is_some() {
            let message = "an array is given all its elements with '=', or one at a time";
            return Err(invalid(span, message));
        }
        let values = self.get_elements(name, array, value)?;
        if let Some(array) = self.get_array_mut(name) {
            array.values = values;
            array.computed.clear();
        }
        Ok(())
    }

    /// The values that a `for` over an array runs through: those of an array of one
    /// dimension, or of a part of an array that has one.
    pub(crate) fn get_array_values(&self, expression: &Expression) -> Result<Vec<Value>> {
        let indexed = get_indexed(expression);
        let found = indexed.and_then(|(identifier, indexes)| {
            let array = self.get_array(identifier.0)?;
            Some((identifier, indexes, array))
        });
        let Some((identifier, indexes, array)) = found else {
            let message = "a 'for' runs over a range, [0:3], a set, {0, 2}, or an array";
            return Err(invalid(expression.span, message));
        };
        let selection = self.select(identifier, array, &indexes)?;
        if selection.free != 1 {
            let message = "a 'for' runs over an array of one dimension, or a part of an array \
                           that has one, such as 'a[0]' of an array of two";
            return Err(invalid(expression.span, message));
        }
        if selection
            .places
            .iter()
            .any(|place| array.is_computed(*place))
        {
            return Err(get_not_known(identifier.0, expression.span));
        }
        let values = selection.places.iter().map(|place| array.values[*place]);
        values.collect::<Option<Vec<Value>>>().ok_or_else(|| {
            let message = format!("an element of '{}' has no value yet", identifier.0);
            invalid(expression.span, &message)
        })
    }

    /// `sizeof(array)` or `sizeof(array, dimension)`: how many elements a dimension has, the
    /// first if none is named.
    pub(super) fn get_size(
        &self,
        span: Span,
        target: &Expression,
        dimension: Option<&Expression>,
    ) -> Result<Value> {
        let array = match &target.kind {
            ExpressionKind::Identifier { name } => {
                // An array is a variable, which a gate definition and a calibration do not see.
                let is_hidden =
                    self.hidden.iter().any(|hidden| hidden == name) || self.is_array_hidden(name);
                if is_hidden {
                    return Err(self.get_unknown(name, target.span));
                }
                self.get_array(name)
            }
            _ => None,
        };
        let Some(array) = array else {
            return Err(invalid(target.span, "'sizeof' takes the name of an array"));
        };
        let place = match dimension {
            Some(dimension) => self.get_integer(dimension)?,
            None => 0,
        };
        let size = usize::try_from(place)
            .ok()
            .and_then(|place| array.dimensions.get(place));
        let Some(size) = size else {
            let message = format!(
                "the array has the dimensions 0 to {}, not {place}",
                array.dimensions.len() - 1
            );
            return Err(invalid(
                dimension.map_or(span, |dimension| dimension.span),
                &message,
            ));
        };
        Ok(Value::Integer(*size as i64))
    }

    /// The array that a subroutine is given for an argument, if the argument is an array.
    /// With it is the name it has where the call is, if the subroutine may change it.
    pub(crate) fn get_argument_array(
        &self,
        argument: &ClassicalArgument,
        given: &Expression,
    ) -> Result<Option<(Array, Option<String>)>> {
        let (base_type, dimensions) = match &argument.classical_type.kind {
            ClassicalTypeKind::ArrayReferenceType {
                base_type,
                dimensions,
            } => (base_type, dimensions),
            ClassicalTypeKind::ArrayType { .. } => {
                let message = "an array that is an argument is 'readonly' or 'mutable'";
                return Err(invalid(argument.span, message));
            }
            _ => return Ok(None),
        };
        let name = &argument.name.name;
        let found = match &given.kind {
            ExpressionKind::Identifier { name: given } => {
                self.get_array(given).map(|array| (given, array))
            }
            _ => None,
        };
        let Some((given_name, array)) = found else {
            let message = format!("the argument '{name}' takes the name of an array");
            return Err(invalid(given.span, &message));
        };
        let Some(kind) = self.get_type(base_type)? else {
            let message = format!("the elements of the array '{name}' are not {TYPES}");
            return Err(unsupported(base_type.span, &message));
        };
        let is_shaped = match dimensions {
            ArrayReferenceDimensions::Count(count) => {
                usize::try_from(self.get_integer(count)?).ok() == Some(array.dimensions.len())
            }
            ArrayReferenceDimensions::Sizes(sizes) => {
                let sizes = sizes.iter().map(|size| self.get_integer(size));
                let sizes = sizes.collect::<Result<Vec<i64>>>()?;
                let given = array.dimensions.iter().map(|size| *size as i64);
                sizes == given.collect::<Vec<i64>>()
            }
        };
        if kind != array.kind || !is_shaped {
            let message = format!(
                "'{given_name}' is not an array of the type and the shape of the argument \
                 '{name}'"
            );
            return Err(invalid(given.span, &message));
        }
        let is_readonly = argument.access != Some(AccessControl::Mutable);
        if !is_readonly && array.is_readonly {
            let message = format!("'{given_name}' is readonly, and '{name}' may be changed");
            return Err(invalid(given.span, &message));
        }
        let array = Array {
            is_readonly,
            ..array.clone()
        };
        Ok(Some((array, (!is_readonly).then(|| given_name.clone()))))
    }

    /// Declares an array that is worked out already, as an argument of a subroutine is.
    pub(crate) fn add_given_array(&mut self, name: &str, array: Array) {
        if let Some(arrays) = self.arrays.last_mut() {
            arrays.insert(name.to_owned(), array);
        }
    }

    /// Gives the array `name` the elements that the array `argument` of `inside`, the
    /// variables of a subroutine that was given it, has now.
    pub(crate) fn set_from_argument(&mut self, name: &str, inside: &Self, argument: &str) {
        let changed = inside.arrays.iter().find_map(|arrays| arrays.get(argument));
        if let (Some(changed), Some(array)) = (changed.cloned(), self.get_array_mut(name)) {
            array.values = changed.values;
            array.computed = changed.computed;
        }
    }
}

/// Adds the elements of one list that an `input` array is given, which has a list in it for
/// each dimension after the first.
fn add_input_elements(
    kind: Type,
    dimensions: &[usize],
    identifier: &Identifier,
    input: &Input,
    values: &mut Vec<Option<Value>>,
) -> Result<()> {
    let name = &identifier.name;
    let Some((size, rest)) = dimensions.split_first() else {
        let element = get_input_value(kind, identifier, input)?;
        let element = get_typed(kind, element, false).map_err(|fault| {
            let message = format!("an element that the input '{name}' is given {fault}");
            invalid(identifier.span, &message)
        })?;
        values.push(Some(element));
        return Ok(());
    };
    let Input::Array(elements) = input else {
        let message = format!(
            "the input '{name}' is an array, and is given one value where it has a list of \
             {size}: a list has a list in it for each dimension after the first"
        );
        return Err(invalid(identifier.span, &message));
    };
    if elements.len() != *size {
        let message = format!(
            "the input '{name}' has {size} here, and is given {}",
            elements.len()
        );
        return Err(invalid(identifier.span, &message));
    }
    elements
        .iter()
        .try_for_each(|element| add_input_elements(kind, rest, identifier, element, values))
}
