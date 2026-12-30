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

//! Arrays given to a subroutine: `def sum(readonly array[int, 3] numbers)`.
//!
//! The body works on a copy, and what it leaves in a `mutable` one is copied back after the
//! call. No program can tell this from working on the array itself: the body sees no array
//! of the program but its arguments, and no two of them may share what one can change.

use std::collections::BTreeSet;

use qrace_control::Result;
use qrace_control::qasm::ast::{
    AccessControl, ArrayReferenceDimensions, ClassicalArgument, ClassicalType, Expression,
    Identifier,
};

use crate::evaluator::arrays::Part;
use crate::evaluator::errors::get_invalid;
use crate::evaluator::evaluate::arrays::{describe_sizes, get_name_and_indices};
use crate::evaluator::evaluate::{Evaluator, refuse};
use crate::evaluator::scopes::{Binding, Bindings};

/// An array, or a part of one, that a call gives a subroutine.
pub(super) struct GivenArray {
    /// The name the body has for it.
    pub(super) argument: String,
    /// The name of the array where the call is, and the part of it that is given.
    name: Identifier,
    part: Part,
    is_mutable: bool,
}

impl Evaluator<'_> {
    /// Where a call takes an argument from that is an array. Its values are copied later, with
    /// [`copy_given`](Self::copy_given): what gives another argument may change them.
    pub(super) fn select_given(
        &mut self,
        argument: &ClassicalArgument,
        base_type: &ClassicalType,
        dimensions: &ArrayReferenceDimensions,
        given: &Expression,
    ) -> Result<GivenArray> {
        let argument_name = &argument.name.name;
        let named = get_name_and_indices(given).filter(|(name, _)| self.is_array_name(&name.name));
        let Some((name, indices)) = named else {
            let message = format!("the argument '{argument_name}' is given an array by its name");
            return Err(get_invalid(given.span, message));
        };
        let Some(wanted_type) = self.get_value_type(base_type)? else {
            return refuse(base_type.span, "an array of this type");
        };
        let part = self.select_part(&name, &indices)?;
        self.check_given_sizes(argument, dimensions, given, &part.sizes)?;
        let (value_type, _) = self.get_array(&name)?;
        if value_type != wanted_type {
            let message = format!("the argument '{argument_name}' takes an array of another type");
            return Err(get_invalid(given.span, message));
        }
        let is_mutable = matches!(argument.access, Some(AccessControl::Mutable));
        if is_mutable {
            self.check_can_change(&name)?;
        }
        Ok(GivenArray {
            argument: argument_name.clone(),
            name,
            part,
            is_mutable,
        })
    }

    /// What an array that a call gives stands for in the body.
    pub(super) fn copy_given(&self, given: &GivenArray) -> Result<Binding> {
        let (value_type, array) = self.get_array(&given.name)?;
        Ok(Binding::Array {
            value_type,
            array: array.get_part(&given.part),
            is_read_only: !given.is_mutable,
        })
    }

    /// Gives the arrays of a call what the body left in its `mutable` arguments.
    pub(super) fn copy_back(&mut self, arrays: &[GivenArray], left: &Bindings) {
        for given in arrays {
            if given.is_mutable
                && let Some(Binding::Array { array, .. }) = left.get(&given.argument)
            {
                self.set_array_values(&given.name, &given.part.list_places(), &array.values);
                self.array_changes += 1;
            }
        }
    }

    /// Refuses an array that is not of the sizes, or the number of dimensions, an argument says.
    fn check_given_sizes(
        &mut self,
        argument: &ClassicalArgument,
        dimensions: &ArrayReferenceDimensions,
        given: &Expression,
        sizes: &[usize],
    ) -> Result<()> {
        let (is_fit, wanted, found) = match dimensions {
            ArrayReferenceDimensions::Count(count) => {
                let (wanted, found) = (self.get_integer(count)?, sizes.len());
                let is_fit = wanted == found as i64;
                (is_fit, format!("{wanted} dimensions"), found.to_string())
            }
            ArrayReferenceDimensions::Sizes(wanted) => {
                let wanted = self.get_array_sizes(wanted)?;
                let is_fit = wanted == sizes;
                let wanted = format!("{} values", describe_sizes(&wanted));
                (is_fit, wanted, describe_sizes(sizes))
            }
        };
        if is_fit {
            return Ok(());
        }
        let message = format!(
            "the argument '{}' takes an array of {wanted}, and is given one of {found}",
            argument.name.name
        );
        Err(get_invalid(given.span, message))
    }
}

/// Refuses a call that gives one value of an array twice, if the body may change it: it would
/// depend on the order in which the arguments are copied back.
pub(super) fn check_share_nothing(arrays: &[GivenArray]) -> Result<()> {
    for (place, given) in arrays.iter().enumerate() {
        for earlier in &arrays[..place] {
            let is_same_array = given.name.name == earlier.name.name;
            let is_changed = given.is_mutable || earlier.is_mutable;
            if is_same_array && is_changed && has_common(&given.part, &earlier.part) {
                let message = format!(
                    "a value of the array '{}' is given twice, and the subroutine may change it",
                    given.name.name
                );
                return Err(get_invalid(given.name.span, message));
            }
        }
    }
    Ok(())
}

/// Whether two parts of an array have a value in common.
fn has_common(part: &Part, other: &Part) -> bool {
    let places: BTreeSet<usize> = other.list_places().into_iter().collect();
    part.list_places()
        .iter()
        .any(|place| places.contains(place))
}
