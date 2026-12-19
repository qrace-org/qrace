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

//! The qubits and bits of a program: which device element and which label each stands for.

use std::collections::BTreeMap;

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    Expression, Identifier, IndexElement, IndexItem, IndexedIdentifier, Operand, RangeDefinition,
    Span,
};

use super::get_error;
use super::values::Constants;

/// The most qubits, or bits, one declaration makes.
pub(crate) const MAX_SIZE: u32 = 65_536;
const HARDWARE_PREFIX: char = '$';

/// The declared qubits and bits.
///
/// Qubits are numbered in the order they are declared, and qubit `n` is the device element
/// `q<n>`, as the hardware qubit `$n` is.
#[derive(Debug, Default)]
pub(crate) struct Registers {
    qubits: BTreeMap<String, Register>,
    bits: BTreeMap<String, Option<u32>>,
    qubit_count: u32,
    has_hardware_qubits: bool,
}

#[derive(Debug, Clone, Copy)]
struct Register {
    first: u32,
    /// None for a qubit that is not in a register.
    size: Option<u32>,
}

impl Registers {
    pub(crate) fn has(&self, name: &str) -> bool {
        self.qubits.contains_key(name) || self.bits.contains_key(name)
    }

    pub(crate) fn add_qubits(
        &mut self,
        identifier: &Identifier,
        size: Option<&Expression>,
        constants: &Constants,
    ) -> Result<()> {
        if self.has_hardware_qubits {
            return Err(get_mixed_error(identifier.span));
        }
        let size = get_size(size, constants)?;
        let register = Register {
            first: self.qubit_count,
            size,
        };
        self.qubit_count += size.unwrap_or(1);
        self.qubits.insert(identifier.name.clone(), register);
        Ok(())
    }

    pub(crate) fn add_bits(
        &mut self,
        identifier: &Identifier,
        size: Option<&Expression>,
        constants: &Constants,
    ) -> Result<()> {
        let size = get_size(size, constants)?;
        self.bits.insert(identifier.name.clone(), size);
        Ok(())
    }

    /// The device elements an operand stands for.
    pub(crate) fn get_qubits(
        &mut self,
        operand: &Operand,
        constants: &Constants,
    ) -> Result<Vec<String>> {
        let (identifier, indices) = get_parts(operand);
        let name = &identifier.name;
        if let Some(number) = name.strip_prefix(HARDWARE_PREFIX) {
            if !self.qubits.is_empty() {
                return Err(get_mixed_error(identifier.span));
            }
            if indices.is_some() || number.parse::<u32>().is_err() {
                let message =
                    format!("'{name}' is not a hardware qubit; one is written $0, $1, ...");
                return Err(get_error(
                    ErrorKind::InvalidInput,
                    operand.get_span(),
                    &message,
                ));
            }
            self.has_hardware_qubits = true;
            return Ok(vec![format!("q{number}")]);
        }
        let Some(register) = self.qubits.get(name) else {
            let message = if self.bits.contains_key(name) {
                format!("'{name}' is a bit, not a qubit")
            } else {
                format!("'{name}' is not a declared qubit")
            };
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        };
        let numbers = get_members(operand, register.size, constants)?;
        Ok(numbers
            .iter()
            .map(|number| format!("q{}", register.first + number))
            .collect())
    }

    /// The labels the bits of an operand are returned under: `c`, or `c[0]` in a register.
    pub(crate) fn get_bits(&self, operand: &Operand, constants: &Constants) -> Result<Vec<String>> {
        let (identifier, _) = get_parts(operand);
        let name = &identifier.name;
        let Some(size) = self.bits.get(name) else {
            let message = if self.qubits.contains_key(name) {
                format!("'{name}' is a qubit, not a bit")
            } else {
                format!("'{name}' is not a declared bit")
            };
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        };
        if size.is_none() {
            get_members(operand, None, constants)?;
            return Ok(vec![name.clone()]);
        }
        let numbers = get_members(operand, *size, constants)?;
        Ok(numbers
            .iter()
            .map(|number| format!("{name}[{number}]"))
            .collect())
    }
}

fn get_mixed_error(span: Span) -> rfqontrol_error::Error {
    let message = "a program has declared qubits or hardware qubits, not both";
    get_error(ErrorKind::InvalidInput, span, message)
}

fn get_parts(operand: &Operand) -> (&Identifier, Option<&IndexedIdentifier>) {
    match operand {
        Operand::Identifier(identifier) => (identifier, None),
        Operand::IndexedIdentifier(indexed) => (&indexed.name, Some(indexed)),
    }
}

/// How many qubits or bits a declaration makes; none when it has no size.
fn get_size(size: Option<&Expression>, constants: &Constants) -> Result<Option<u32>> {
    let Some(size) = size else {
        return Ok(None);
    };
    let count = constants.get_integer(size)?;
    match u32::try_from(count) {
        Ok(count) if (1..=MAX_SIZE).contains(&count) => Ok(Some(count)),
        _ => {
            let message = format!("a size is between 1 and {MAX_SIZE}, not {count}");
            Err(get_error(ErrorKind::InvalidInput, size.span, &message))
        }
    }
}

/// Which members of a register of `size` an operand names, each once: all of them when it has
/// no index. A qubit or bit that is not in a register is the member 0 and takes no index.
fn get_members(operand: &Operand, size: Option<u32>, constants: &Constants) -> Result<Vec<u32>> {
    let (identifier, indexed) = get_parts(operand);
    let name = &identifier.name;
    let (Some(indexed), Some(size)) = (indexed, size) else {
        if indexed.is_some() {
            let message = format!("'{name}' is not a register and takes no index");
            return Err(get_error(
                ErrorKind::InvalidInput,
                operand.get_span(),
                &message,
            ));
        }
        return Ok((0..size.unwrap_or(1)).collect());
    };
    let invalid = |span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let [index] = indexed.indices.as_slice() else {
        return Err(invalid(indexed.span, "a register takes one index"));
    };
    let get_member = |expression: &Expression| {
        let number = constants.get_integer(expression)?;
        // A negative index counts from the end.
        let member = if number < 0 {
            number + i64::from(size)
        } else {
            number
        };
        u32::try_from(member)
            .ok()
            .filter(|member| *member < size)
            .ok_or_else(|| {
                let message = format!("'{name}' has {size} members; there is no {number}");
                invalid(expression.span, &message)
            })
    };
    let members = match index {
        IndexElement::DiscreteSet(set) => set
            .values
            .iter()
            .map(get_member)
            .collect::<Result<Vec<_>>>()?,
        IndexElement::Items(items) => match items.as_slice() {
            [IndexItem::Expression(expression)] => vec![get_member(expression)?],
            [IndexItem::RangeDefinition(range)] => get_range(range, size, constants, get_member)?,
            _ => return Err(invalid(indexed.span, "a register takes one index")),
        },
    };
    if members.is_empty() {
        let message = format!("the range names no member of '{name}'");
        return Err(invalid(indexed.span, &message));
    }
    let mut seen = members.clone();
    seen.sort_unstable();
    if let Some(pair) = seen.windows(2).find(|pair| pair[0] == pair[1]) {
        let message = format!("'{name}[{}]' is named twice", pair[0]);
        return Err(invalid(indexed.span, &message));
    }
    Ok(members)
}

/// The members `start:end` or `start:step:end` names, both ends included.
fn get_range(
    range: &RangeDefinition,
    size: u32,
    constants: &Constants,
    get_member: impl Fn(&Expression) -> Result<u32>,
) -> Result<Vec<u32>> {
    let step = match &range.step {
        Some(step) => constants.get_integer(step)?,
        None => 1,
    };
    if step == 0 {
        let message = "the step of a range is not zero";
        return Err(get_error(ErrorKind::InvalidInput, range.span, message));
    }
    let (first, last) = if step > 0 {
        (0, size - 1)
    } else {
        (size - 1, 0)
    };
    let start = range.start.as_ref().map_or(Ok(first), &get_member)?;
    let end = range.end.as_ref().map_or(Ok(last), &get_member)?;
    let mut members = Vec::new();
    let mut member = i64::from(start);
    while (step > 0 && member <= i64::from(end)) || (step < 0 && member >= i64::from(end)) {
        members.push(u32::try_from(member).expect("between two members of the register"));
        member = member.saturating_add(step);
    }
    Ok(members)
}
