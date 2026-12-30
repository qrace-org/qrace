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

//! The operators of expressions: how each is written, and how tightly it binds.

use crate::qasm::ast::{AssignmentOperator, BinaryOperator, UnaryOperator};

/// How tightly a sign or a negation binds: tighter than `*`, and looser than `**` and an index.
pub(crate) const UNARY_PRECEDENCE: u8 = 12;

/// How tightly an operator between two expressions binds, as the reference has it: the
/// higher the number, the tighter.
pub(crate) fn get_precedence(op: BinaryOperator) -> u8 {
    match op {
        BinaryOperator::Power => 13,
        BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Modulo => 11,
        BinaryOperator::Add | BinaryOperator::Subtract => 10,
        BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => 9,
        BinaryOperator::Greater
        | BinaryOperator::Less
        | BinaryOperator::GreaterEqual
        | BinaryOperator::LessEqual => 8,
        BinaryOperator::Equal | BinaryOperator::NotEqual => 7,
        BinaryOperator::BitAnd => 6,
        BinaryOperator::BitXor => 5,
        BinaryOperator::BitOr => 4,
        BinaryOperator::And => 3,
        BinaryOperator::Or => 2,
    }
}

/// Whether `a op b op c` is `a op (b op c)`: `**` groups from the right, the others from the
/// left.
pub(crate) fn is_right_associative(op: BinaryOperator) -> bool {
    op == BinaryOperator::Power
}

/// The operator as a program writes it.
pub(crate) fn get_binary_text(op: BinaryOperator) -> &'static str {
    match op {
        BinaryOperator::Greater => ">",
        BinaryOperator::Less => "<",
        BinaryOperator::GreaterEqual => ">=",
        BinaryOperator::LessEqual => "<=",
        BinaryOperator::Equal => "==",
        BinaryOperator::NotEqual => "!=",
        BinaryOperator::And => "&&",
        BinaryOperator::Or => "||",
        BinaryOperator::BitOr => "|",
        BinaryOperator::BitXor => "^",
        BinaryOperator::BitAnd => "&",
        BinaryOperator::ShiftLeft => "<<",
        BinaryOperator::ShiftRight => ">>",
        BinaryOperator::Add => "+",
        BinaryOperator::Subtract => "-",
        BinaryOperator::Multiply => "*",
        BinaryOperator::Divide => "/",
        BinaryOperator::Modulo => "%",
        BinaryOperator::Power => "**",
    }
}

/// The sign or negation as a program writes it.
pub(crate) fn get_unary_text(op: UnaryOperator) -> &'static str {
    match op {
        UnaryOperator::BitNot => "~",
        UnaryOperator::Not => "!",
        UnaryOperator::Negate => "-",
    }
}

/// The assignment operator as a program writes it.
pub(crate) fn get_assignment_text(op: AssignmentOperator) -> &'static str {
    match op {
        AssignmentOperator::Assign => "=",
        AssignmentOperator::Add => "+=",
        AssignmentOperator::Subtract => "-=",
        AssignmentOperator::Multiply => "*=",
        AssignmentOperator::Divide => "/=",
        AssignmentOperator::BitAnd => "&=",
        AssignmentOperator::BitOr => "|=",
        AssignmentOperator::BitXor => "^=",
        AssignmentOperator::ShiftLeft => "<<=",
        AssignmentOperator::ShiftRight => ">>=",
        AssignmentOperator::Modulo => "%=",
        AssignmentOperator::Power => "**=",
    }
}
