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

//! The names a program can use at one point of it, and what each stands for.

use std::collections::BTreeMap;

use crate::evaluator::arrays::Array;
use crate::evaluator::values::{Value, ValueType};

/// What the name of a hardware qubit starts with: `$0`.
const HARDWARE_QUBIT_MARK: char = '$';

/// What a name stands for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Binding {
    /// A `const`, or an angle of a gate that is being applied.
    Constant {
        value_type: ValueType,
        value: Value,
    },
    /// A variable. `value` is `None` until the program gives it one.
    Variable {
        value_type: ValueType,
        value: Option<Value>,
    },
    Qubits(Members),
    Clbits(Members),
    /// An alias of bits of which blocks declare some or all.
    BitAlias(Vec<NamedBit>),
    /// An array, and the type of each of its values.
    Array {
        value_type: ValueType,
        array: Array,
        /// Whether it is a `readonly` argument of a subroutine.
        is_read_only: bool,
    },
}

/// Names, and what each stands for.
pub(crate) type Bindings = BTreeMap<String, Binding>;

/// The qubits or the bits under one name, each by its number in the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Members {
    pub(crate) indices: Vec<usize>,
    /// Whether they are picked with an index, as `q[0]`. One qubit declared alone is not.
    pub(crate) is_indexed: bool,
}

/// One bit that an alias is of.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum NamedBit {
    /// A bit of the program, by its number in it.
    Clbit(usize),
    /// A bit of a variable, such as the bits that a block declares.
    OfVariable(VariableBit),
}

/// One bit of a variable.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct VariableBit {
    /// The scope that declares the variable, so that a name that hides it is not taken for it.
    pub(crate) scope: usize,
    pub(crate) name: String,
    /// The place of the bit in the variable: 0 is the lowest.
    pub(crate) place: usize,
}

/// The scopes a point of a program is in, the innermost last. The first is the program's own.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Scopes {
    scopes: Vec<Scope>,
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Scope {
    bindings: Bindings,
    /// The body of a gate or a subroutine sees its own names, the constants of the program
    /// and its hardware qubits, and no other.
    is_body: bool,
}

impl Scopes {
    pub(crate) fn new() -> Self {
        Self {
            scopes: vec![Scope::default()],
        }
    }

    pub(crate) fn enter_block(&mut self) {
        self.scopes.push(Scope::default());
    }

    pub(crate) fn enter_body(&mut self) {
        self.scopes.push(Scope {
            bindings: Bindings::new(),
            is_body: true,
        });
    }

    /// Leaves the innermost scope, and gives what its names stood for at its end.
    pub(crate) fn leave(&mut self) -> Bindings {
        // The program's own scope stays, so that there is always one to declare in.
        if self.scopes.len() == 1 {
            return Bindings::new();
        }
        let innermost = self.scopes.pop().unwrap_or_default();
        innermost.bindings
    }

    /// Whether this point is outside every block and gate.
    pub(crate) fn is_outermost(&self) -> bool {
        self.scopes.len() == 1
    }

    /// Gives a name a meaning in the innermost scope. False if the scope has the name already.
    pub(crate) fn declare(&mut self, name: &str, binding: Binding) -> bool {
        let innermost = self.scopes.len() - 1;
        let bindings = &mut self.scopes[innermost].bindings;
        if bindings.contains_key(name) {
            return false;
        }
        bindings.insert(name.to_owned(), binding);
        true
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Binding> {
        let depth = self.find_scope(name)?;
        self.scopes[depth].bindings.get(name)
    }

    /// The same as [`get`](Self::get), to change what is found.
    pub(crate) fn get_mut(&mut self, name: &str) -> Option<&mut Binding> {
        let depth = self.find_scope(name)?;
        self.scopes[depth].bindings.get_mut(name)
    }

    /// What a name stands for in one scope, to change it: the scope [`find_scope`](Self::find_scope)
    /// found it in.
    pub(crate) fn get_mut_at(&mut self, depth: usize, name: &str) -> Option<&mut Binding> {
        self.scopes.get_mut(depth)?.bindings.get_mut(name)
    }

    /// The same as [`get_mut_at`](Self::get_mut_at), to read it.
    pub(crate) fn get_at(&self, depth: usize, name: &str) -> Option<&Binding> {
        self.scopes.get(depth)?.bindings.get(name)
    }

    /// The place among the scopes of the innermost one a name can be seen in.
    pub(crate) fn find_scope(&self, name: &str) -> Option<usize> {
        for depth in (0..self.scopes.len()).rev() {
            let scope = &self.scopes[depth];
            if scope.bindings.contains_key(name) {
                return Some(depth);
            }
            if scope.is_body {
                return self.find_seen_everywhere(name);
            }
        }
        None
    }

    /// The program's own scope, if it has the name as a constant or a hardware qubit.
    fn find_seen_everywhere(&self, name: &str) -> Option<usize> {
        let is_hardware_qubit = name.starts_with(HARDWARE_QUBIT_MARK);
        match self.scopes[0].bindings.get(name) {
            Some(Binding::Constant { .. }) => Some(0),
            Some(Binding::Qubits(_)) if is_hardware_qubit => Some(0),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn get_constant(number: i128) -> Binding {
        Binding::Constant {
            value_type: ValueType::Integer { bits: None },
            value: Value::integer(number),
        }
    }

    const ONE: Binding = get_constant(1);
    const TWO: Binding = get_constant(2);

    fn get_variable() -> Binding {
        Binding::Variable {
            value_type: ValueType::Integer { bits: None },
            value: None,
        }
    }

    #[test]
    fn a_block_sees_the_names_around_it_and_may_hide_them() {
        let mut scopes = Scopes::new();
        scopes.declare("n", ONE);
        scopes.enter_block();

        assert_eq!(scopes.get("n"), Some(&ONE));
        assert!(scopes.declare("n", TWO));
        assert_eq!(scopes.get("n"), Some(&TWO));

        scopes.leave();
        assert_eq!(scopes.get("n"), Some(&ONE));
    }

    #[test]
    fn a_name_is_declared_once_in_a_scope() {
        let mut scopes = Scopes::new();

        assert!(scopes.declare("n", ONE));
        assert!(!scopes.declare("n", TWO));
    }

    #[test]
    fn the_body_of_a_gate_sees_only_the_constants_of_the_program() {
        let mut scopes = Scopes::new();
        scopes.declare("n", ONE);
        scopes.declare("count", get_variable());
        scopes.enter_block();
        scopes.declare("inner", TWO);
        scopes.enter_body();

        assert_eq!(scopes.get("n"), Some(&ONE));
        assert_eq!(scopes.get("count"), None);
        assert_eq!(scopes.get("inner"), None);
    }
}
