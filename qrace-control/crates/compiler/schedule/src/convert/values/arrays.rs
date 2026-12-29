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

//! Arrays: variables of several elements of one type, in up to seven dimensions.

use std::collections::BTreeMap;

use qrace_control_error::{ErrorKind, Result};
use qrace_control_qasm::ast::{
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

/// A name and where it is written.
// `'a`: the name is borrowed from the program rather than copied.
type Named<'a> = (&'a str, Span);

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
    /// Whether the element at a place is worked out from what is measured.
    fn is_computed(&self, place: usize) -> bool {
        self.values[place].is_none() && self.computed.contains_key(&place)
    }
}

/// What is written for one dimension: a place, a range, or a set of places in braces.
// `'a`: it is borrowed from the program rather than copied.
#[derive(Clone, Copy)]
enum Picked<'a> {
    Item(&'a IndexItem),
    Set(&'a DiscreteSet),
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
        let mut seen = BTreeMap::new();
        let Some(arrays) = self.arrays.first() else {
            return seen;
        };
        for (name, array) in arrays {
            if array.is_of_calibration {
                let array = Array {
                    is_readonly: true,
                    is_of_calibration: false,
                    ..array.clone()
                };
                seen.insert(name.clone(), array);
            }
        }
        seen
    }

    /// The innermost array of a name, whether or not it is seen here.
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

    /// The array of a name that is seen here, to be changed.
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

    /// Whether the name is of an array that is seen here.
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
            let size = match usize::try_from(self.get_integer(dimension)?) {
                Ok(size) if size > 0 => size,
                _ => {
                    let message = "a dimension of an array is 1 or more";
                    return Err(invalid(dimension.span, message));
                }
            };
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
        if let Some(mut given) = self.get_part(value, &array.dimensions, name)? {
            type_elements(name, array.kind, value.span, &mut given)?;
            return Ok(given);
        }
        let mut values = Vec::with_capacity(array.values.len());
        self.add_elements(name, array.kind, &array.dimensions, value, &mut values)?;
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
        kind: Type,
        dimensions: &[usize],
        value: &Expression,
        values: &mut Vec<Option<Value>>,
    ) -> Result<()> {
        let Some((size, rest)) = dimensions.split_first() else {
            let element = self.get_value(value)?;
            values.push(Some(get_typed_element(name, kind, element, value.span)?));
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
        for element in elements {
            self.add_elements(name, kind, rest, element, values)?;
        }
        Ok(())
    }

    /// The elements of an array that the indexes after its name pick.
    fn select(
        &self,
        (name, span): Named<'_>,
        array: &Array,
        indexes: &[&IndexElement],
    ) -> Result<Selection> {
        let picked = get_picked(indexes);
        let count = array.dimensions.len();
        if picked.len() > count {
            let message = format!(
                "'{name}' has {count} dimension{}, and is given {} indexes",
                if count == 1 { "" } else { "s" },
                picked.len()
            );
            return Err(invalid(span, &message));
        }
        let mut places = vec![0_usize];
        let mut shape = Vec::new();
        let mut text = Vec::new();
        for (dimension, size) in array.dimensions.iter().enumerate() {
            let of_dimension = picked.get(dimension).copied();
            let chosen = self.get_chosen_places(name, of_dimension, *size)?;
            // A single index leaves its dimension out of the shape.
            match of_dimension {
                Some(Picked::Item(IndexItem::Expression(_))) => {
                    text.extend(chosen.iter().map(usize::to_string));
                }
                _ => shape.push(chosen.len()),
            }
            places = extend_places(&places, *size, &chosen);
        }
        Ok(Selection {
            places,
            free: shape.len(),
            shape,
            text: format!("{name}[{}]", text.join(", ")),
        })
    }

    /// The indexes of a dimension of `size` that what is written for it picks: all of them
    /// where nothing is written.
    fn get_chosen_places(
        &self,
        name: &str,
        picked: Option<Picked<'_>>,
        size: usize,
    ) -> Result<Vec<usize>> {
        match picked {
            Some(Picked::Item(IndexItem::Expression(index))) => {
                Ok(vec![self.get_place(name, index, size)?])
            }
            Some(Picked::Item(IndexItem::RangeDefinition(range))) => {
                self.get_range(name, range, size)
            }
            Some(Picked::Set(set)) => {
                let places = set.values.iter();
                places
                    .map(|index| self.get_place(name, index, size))
                    .collect()
            }
            None => Ok((0..size).collect()),
        }
    }

    /// An index of a dimension of `size`, counted from its end if it is negative.
    fn get_place(&self, name: &str, index: &Expression, size: usize) -> Result<usize> {
        let given = self.get_integer(index)?;
        let from_start = if given < 0 {
            given + size as i64
        } else {
            given
        };
        if let Ok(place) = usize::try_from(from_start)
            && place < size
        {
            return Ok(place);
        }
        let message = format!(
            "the index {given} is not one of the {size} of '{name}', which are 0 to {} or \
             -{size} to -1",
            size - 1
        );
        Err(invalid(index.span, &message))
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
        let start = self.get_range_end(name, range.start.as_ref(), size, step > 0)?;
        let end = self.get_range_end(name, range.end.as_ref(), size, step < 0)?;
        let mut places = Vec::new();
        let mut place = start;
        while (step > 0 && place <= end) || (step < 0 && place >= end) {
            places.push(place as usize);
            place += step;
        }
        Ok(places)
    }

    /// Where a range starts or ends: at what is written, or else at the first index of the
    /// dimension or at its last.
    fn get_range_end(
        &self,
        name: &str,
        written: Option<&Expression>,
        size: usize,
        is_first: bool,
    ) -> Result<i64> {
        match written {
            Some(index) => self.get_place(name, index, size).map(|place| place as i64),
            None if is_first => Ok(0),
            None => Ok(size as i64 - 1),
        }
    }

    /// The element that `name[indexes]` names, to be given a value that is worked out from
    /// what is measured: its place and its type.
    pub(in super::super) fn get_element_place(
        &self,
        indexed: &IndexedIdentifier,
    ) -> Result<(usize, Type)> {
        let identifier = (indexed.name.name.as_str(), indexed.name.span);
        let array = self.get_changeable_array(identifier)?;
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

    /// The array of a name that is seen here and may be changed.
    fn get_changeable_array(&self, (name, span): Named<'_>) -> Result<&Array> {
        let Some(array) = self.get_array(name) else {
            return Err(self.get_unknown(name, span));
        };
        if array.is_readonly {
            let message = format!("'{name}' is readonly, and is not changed");
            return Err(invalid(span, &message));
        }
        Ok(array)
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
        match self.get_array(name) {
            Some(array) => array.dimensions.clone(),
            None => Vec::new(),
        }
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
        let value = get_selected_element(identifier.0, array, &selection, expression.span)?;
        Ok(Some(value))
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
        let array = self.get_changeable_array(identifier)?;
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
                let current = get_selected_element(identifier.0, array, &selection, indexed.span)?;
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
        let Some(mut given) = self.get_part(value, &selection.shape, name)? else {
            let message = format!(
                "a part of '{name}' is given an array, or a part of one, of its shape; an \
                 element has an index for each dimension"
            );
            return Err(invalid(value.span, &message));
        };
        type_elements(name, kind, value.span, &mut given)?;
        if let Some(array) = self.get_array_mut(name) {
            for (place, element) in selection.places.iter().zip(given) {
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
        let array = self.get_changeable_array((name.as_str(), identifier.span))?;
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
        let not_an_array = "a 'for' runs over a range, [0:3], a set, {0, 2}, or an array";
        let Some((identifier, indexes)) = get_indexed(expression) else {
            return Err(invalid(expression.span, not_an_array));
        };
        let Some(array) = self.get_array(identifier.0) else {
            return Err(invalid(expression.span, not_an_array));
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
        let array = self.get_sized_array(target)?;
        let place = match dimension {
            Some(dimension) => self.get_integer(dimension)?,
            None => 0,
        };
        if let Ok(index) = usize::try_from(place)
            && let Some(size) = array.dimensions.get(index)
        {
            return Ok(Value::Integer(*size as i64));
        }
        let message = format!(
            "the array has the dimensions 0 to {}, not {place}",
            array.dimensions.len() - 1
        );
        let span = match dimension {
            Some(dimension) => dimension.span,
            None => span,
        };
        Err(invalid(span, &message))
    }

    /// The array that `sizeof` is of.
    fn get_sized_array(&self, target: &Expression) -> Result<&Array> {
        if let ExpressionKind::Identifier { name } = &target.kind {
            // An array is a variable, which a gate definition and a calibration do not see.
            let is_hidden =
                self.hidden.iter().any(|hidden| hidden == name) || self.is_array_hidden(name);
            if is_hidden {
                return Err(self.get_unknown(name, target.span));
            }
            if let Some(array) = self.get_array(name) {
                return Ok(array);
            }
        }
        Err(invalid(target.span, "'sizeof' takes the name of an array"))
    }

    /// The array that a subroutine is given for an argument, if the argument is an array.
    /// With it is the name it has where the call is, if the subroutine may change it.
    pub(crate) fn get_argument_array(
        &self,
        argument: &ClassicalArgument,
        given: &Expression,
    ) -> Result<Option<(Array, Option<String>)>> {
        let Some((base_type, dimensions)) = get_reference_type(argument)? else {
            return Ok(None);
        };
        let name = &argument.name.name;
        let (given_name, array) = self.get_named_array(name, given)?;
        let Some(kind) = self.get_type(base_type)? else {
            let message = format!("the elements of the array '{name}' are not {TYPES}");
            return Err(unsupported(base_type.span, &message));
        };
        let is_shaped = self.is_shaped_as(array, dimensions)?;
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

    /// The array that is given to the argument `argument` of a subroutine, with the name it
    /// has where the call is.
    // `'a` is borrowed from these variables, and `'g` from the program.
    fn get_named_array<'a, 'g>(
        &'a self,
        argument: &str,
        given: &'g Expression,
    ) -> Result<(&'g String, &'a Array)> {
        if let ExpressionKind::Identifier { name } = &given.kind
            && let Some(array) = self.get_array(name)
        {
            return Ok((name, array));
        }
        let message = format!("the argument '{argument}' takes the name of an array");
        Err(invalid(given.span, &message))
    }

    /// Whether an array has the dimensions that an argument says it takes.
    fn is_shaped_as(&self, array: &Array, dimensions: &ArrayReferenceDimensions) -> Result<bool> {
        match dimensions {
            ArrayReferenceDimensions::Count(count) => {
                let count = usize::try_from(self.get_integer(count)?).ok();
                Ok(count == Some(array.dimensions.len()))
            }
            ArrayReferenceDimensions::Sizes(sizes) => {
                let sizes = sizes.iter().map(|size| self.get_integer(size));
                let sizes = sizes.collect::<Result<Vec<i64>>>()?;
                let given = array.dimensions.iter().map(|size| *size as i64);
                Ok(sizes == given.collect::<Vec<i64>>())
            }
        }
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
    for element in elements {
        add_input_elements(kind, rest, identifier, element, values)?;
    }
    Ok(())
}

/// The base type and the dimensions of an argument that is an array of the caller's; none
/// for one that is no array.
fn get_reference_type(
    argument: &ClassicalArgument,
) -> Result<Option<(&ClassicalType, &ArrayReferenceDimensions)>> {
    match &argument.classical_type.kind {
        ClassicalTypeKind::ArrayReferenceType {
            base_type,
            dimensions,
        } => Ok(Some((base_type, dimensions))),
        ClassicalTypeKind::ArrayType { .. } => {
            let message = "an array that is an argument is 'readonly' or 'mutable'";
            Err(invalid(argument.span, message))
        }
        _ => Ok(None),
    }
}

/// An element that the array `name`, of elements of `kind`, is given at `span`.
fn get_typed_element(name: &str, kind: Type, element: Value, span: Span) -> Result<Value> {
    get_typed(kind, element, false).map_err(|fault| {
        let message = format!("an element that '{name}' is given {fault}");
        invalid(span, &message)
    })
}

/// Makes each element that has a value one of the type of the array `name`.
fn type_elements(name: &str, kind: Type, span: Span, elements: &mut [Option<Value>]) -> Result<()> {
    for element in elements.iter_mut().flatten() {
        *element = get_typed_element(name, kind, *element, span)?;
    }
    Ok(())
}

/// What is written for each dimension, in the order of the dimensions.
fn get_picked<'a>(indexes: &[&'a IndexElement]) -> Vec<Picked<'a>> {
    let mut picked = Vec::new();
    for index in indexes {
        match index {
            IndexElement::Items(listed) => picked.extend(listed.iter().map(Picked::Item)),
            IndexElement::DiscreteSet(set) => picked.push(Picked::Set(set)),
        }
    }
    picked
}

/// The places after one more dimension of `size`: each of the places before it with each
/// of the indexes chosen in it.
fn extend_places(places: &[usize], size: usize, chosen: &[usize]) -> Vec<usize> {
    let mut extended = Vec::with_capacity(places.len() * chosen.len());
    for place in places {
        for index in chosen {
            extended.push(place * size + index);
        }
    }
    extended
}

/// The value of the one element that is selected of the array `name`, for what is at `span`.
fn get_selected_element(
    name: &str,
    array: &Array,
    selection: &Selection,
    span: Span,
) -> Result<Value> {
    if selection.free > 0 {
        let message = format!(
            "a part of '{name}' is no value here: an element has an index for each dimension. \
             A part is given to an array of its shape, or run over by a 'for'"
        );
        return Err(invalid(span, &message));
    }
    if let Some(&place) = selection.places.first() {
        if array.is_computed(place) {
            return Err(get_not_known(name, span));
        }
        if let Some(value) = array.values[place] {
            return Ok(value);
        }
    }
    let message = format!("'{}' has no value yet", selection.text);
    Err(invalid(span, &message))
}

/// The error of what a program has wrong.
fn invalid(span: Span, message: &str) -> qrace_control_error::Error {
    get_error(ErrorKind::InvalidInput, span, message)
}

/// The error of what is not converted.
fn unsupported(span: Span, message: &str) -> qrace_control_error::Error {
    get_error(ErrorKind::Unsupported, span, message)
}
