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

//! The functions of bits: `popcount(bits)`, `rotl(bits, places)` and `rotr(bits, places)`.
//!
//! A value is a number that does not know how many bits it is of. What it is rotated within is
//! read off the expression: the size of the variable or the register, or of the cast.

use qrace_control::Result;
use qrace_control::qasm::ast::{Expression, ExpressionKind, Identifier, Span, UnaryOperator};

use crate::evaluator::errors::get_invalid;
use crate::evaluator::evaluate::Evaluator;
use crate::evaluator::evaluate::arrays::get_name_and_indices;
use crate::evaluator::scopes::Binding;
use crate::evaluator::values::{Value, pick_bits};

/// The names of the functions of bits.
const POPCOUNT: &str = "popcount";
const ROTATE_LEFT: &str = "rotl";
const ROTATE_RIGHT: &str = "rotr";

impl Evaluator<'_> {
    /// What a function of bits gives. None for a function of another name.
    pub(super) fn call_bit_function(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<Option<Value>> {
        let value = match (name.name.as_str(), arguments) {
            (POPCOUNT, [bits]) => {
                let (number, _) = self.get_number_and_size(bits)?;
                Value::integer(i128::from(number.count_ones()))
            }
            (ROTATE_LEFT, [bits, places]) => {
                let (number, size) = self.get_number_and_size(bits)?;
                let turned = rotate_left(number, size, self.get_integer(places)?);
                Value::from_bits(turned, size as u32)
            }
            (ROTATE_RIGHT, [bits, places]) => {
                let (number, size) = self.get_number_and_size(bits)?;
                // A turn to the right by some places is one to the left by the others.
                let places = self.get_integer(places)?.rem_euclid(size as i64);
                let turned = rotate_left(number, size, size as i64 - places);
                Value::from_bits(turned, size as u32)
            }
            (POPCOUNT | ROTATE_LEFT | ROTATE_RIGHT, _) => {
                let count = arguments.len();
                let message = format!("there is no function '{}' of {count} arguments", name.name);
                return Err(get_invalid(span, message));
            }
            _ => return Ok(None),
        };
        Ok(Some(value))
    }

    /// Bits as a number of 0 or more, and how many they are. An expression is worked out once,
    /// as it may call a subroutine that changes something.
    fn get_number_and_size(&mut self, bits: &Expression) -> Result<(i128, usize)> {
        let (number, size) = match &bits.kind {
            ExpressionKind::BitstringLiteral { width, .. } => {
                (self.get_whole_number(bits)?, Some(*width as usize))
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => match self.cast(classical_type, argument)? {
                (value_type, Value::Integer(number, _)) => (number, value_type.get_bit_count()),
                _ => (0, None),
            },
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::BitNot,
                expression,
            } => {
                let (number, size) = self.get_number_and_size(expression)?;
                (!number, Some(size))
            }
            _ => self.get_named_number_and_size(bits)?,
        };
        let Some(size) = size else {
            let message = "this needs bits, or a uint of a size, such as uint[8](x)";
            return Err(get_invalid(bits.span, message));
        };
        let places: Vec<usize> = (0..size).collect();
        Ok((pick_bits(number, &places), size))
    }

    /// The same for a register, a variable, a constant or an array, or a member of one. The size
    /// is none if its type has none.
    fn get_named_number_and_size(&mut self, bits: &Expression) -> Result<(i128, Option<usize>)> {
        let Some((name, indices)) = get_name_and_indices(bits) else {
            return Ok((0, None));
        };
        match (self.scopes.get(&name.name), indices.as_slice()) {
            (Some(Binding::Clbits(members)), []) => {
                let size = members.indices.len();
                Ok((self.get_whole_number(bits)?, Some(size)))
            }
            (Some(Binding::Clbits(_)), [index]) => {
                let clbits = self.select_clbit_members(&name, index)?;
                let size = clbits.len();
                match self.read_clbits(name.span, &clbits)? {
                    Value::Integer(number, _) => Ok((number, Some(size))),
                    _ => Ok((0, None)),
                }
            }
            (Some(Binding::Array { value_type, .. }), _) => {
                let size = value_type.get_bit_count();
                Ok((self.get_whole_number(bits)?, size))
            }
            (
                Some(Binding::Variable { .. } | Binding::Constant { .. } | Binding::BitAlias(_)),
                _,
            ) => {
                let selected = self.select_variable_bits(&name, &indices)?;
                let size = selected.count();
                Ok((self.read_variable_bits(&selected)?, Some(size)))
            }
            _ => Ok((0, None)),
        }
    }
}

/// Moves each of the lowest `size` bits of a number up by some places. Those that would leave
/// at the top come in again at the bottom.
fn rotate_left(number: i128, size: usize, places: i64) -> i128 {
    let size = size as i64;
    let places = places.rem_euclid(size);
    let moved: Vec<usize> = (0..size)
        .map(|place| (place - places).rem_euclid(size) as usize)
        .collect();
    pick_bits(number, &moved)
}
