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

//! Expressions, with parentheses only where the precedence of operators needs them.

use super::Printer;
use crate::qasm::ast::{
    BinaryOperator, DiscreteSet, Expression, ExpressionKind, IndexElement, IndexItem,
    RangeDefinition, TimeUnit, UnaryOperator,
};
use crate::qasm::operators::{
    UNARY_PRECEDENCE, get_binary_text, get_precedence, get_unary_text, is_right_associative,
};

/// How tightly a name, a literal, a call or an index holds together: tighter than any operator.
const PRIMARY: u8 = u8::MAX;
/// A duration that is a whole number below this is written without a decimal point.
const LARGEST_WHOLE_DURATION: f64 = 1e15;

impl Printer {
    /// An expression, with the parentheses it needs inside it.
    pub(super) fn write_expression(&mut self, expression: &Expression) {
        match &expression.kind {
            ExpressionKind::Identifier { name } => self.write(name),
            ExpressionKind::UnaryExpression { op, expression } => {
                self.write_unary(*op, expression);
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => self.write_binary(*op, lhs, rhs),
            ExpressionKind::IntegerLiteral { value } => self.write(&value.to_string()),
            ExpressionKind::FloatLiteral { value } => self.write(&format!("{value:?}")),
            ExpressionKind::ImaginaryLiteral { value } => self.write(&format!("{value:?}im")),
            ExpressionKind::BooleanLiteral { value } => self.write(&value.to_string()),
            ExpressionKind::BitstringLiteral { value, width } => {
                let width = *width as usize;
                self.write(&format!("\"{value:0width$b}\""));
            }
            ExpressionKind::DurationLiteral { value, unit } => {
                self.write(&get_duration_text(*value, *unit));
            }
            ExpressionKind::ArrayLiteral { values } => {
                self.write("{");
                self.write_expressions(values);
                self.write("}");
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                self.write(&name.name);
                self.write("(");
                self.write_expressions(arguments);
                self.write(")");
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => {
                self.write_type(classical_type);
                self.write("(");
                self.write_expression(argument);
                self.write(")");
            }
            ExpressionKind::IndexExpression { collection, index } => {
                self.write_operand_expression(collection, PRIMARY);
                self.write_index_element(index);
            }
            ExpressionKind::Concatenation { lhs, rhs } => {
                self.write_expression(lhs);
                self.write(" ++ ");
                self.write_expression(rhs);
            }
            ExpressionKind::DurationOf { target } => {
                self.write("durationof(");
                self.write_block(target);
                self.write(")");
            }
            ExpressionKind::SizeOf { target, index } => {
                self.write("sizeof(");
                self.write_expression(target);
                if let Some(index) = index {
                    self.write(", ");
                    self.write_expression(index);
                }
                self.write(")");
            }
        }
    }

    /// Expressions with `, ` between them.
    pub(super) fn write_expressions(&mut self, expressions: &[Expression]) {
        for (index, expression) in expressions.iter().enumerate() {
            if index > 0 {
                self.write(", ");
            }
            self.write_expression(expression);
        }
    }

    /// What is between one pair of index brackets, and the brackets.
    pub(super) fn write_index_element(&mut self, element: &IndexElement) {
        self.write("[");
        match element {
            IndexElement::DiscreteSet(set) => self.write_discrete_set(set),
            IndexElement::Items(items) => {
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        self.write(", ");
                    }
                    match item {
                        IndexItem::Expression(expression) => self.write_expression(expression),
                        IndexItem::RangeDefinition(range) => self.write_range(range),
                    }
                }
            }
        }
        self.write("]");
    }

    /// `{a, b}`
    pub(super) fn write_discrete_set(&mut self, set: &DiscreteSet) {
        self.write("{");
        self.write_expressions(&set.values);
        self.write("}");
    }

    /// `start:end` or `start:step:end`, without the parts it lacks.
    pub(super) fn write_range(&mut self, range: &RangeDefinition) {
        if let Some(start) = &range.start {
            self.write_expression(start);
        }
        self.write(":");
        if let Some(step) = &range.step {
            self.write_expression(step);
            self.write(":");
        }
        if let Some(end) = &range.end {
            self.write_expression(end);
        }
    }

    /// A sign or a negation, and what it acts on.
    fn write_unary(&mut self, op: UnaryOperator, operand: &Expression) {
        self.write(get_unary_text(op));
        self.write_operand_expression(operand, UNARY_PRECEDENCE);
    }

    /// Two operands with an operator between them.
    fn write_binary(&mut self, op: BinaryOperator, lhs: &Expression, rhs: &Expression) {
        let (lhs_minimum, rhs_minimum) = get_operand_minimums(op, rhs);
        self.write_operand_expression(lhs, lhs_minimum);
        self.write(" ");
        self.write(get_binary_text(op));
        self.write(" ");
        self.write_operand_expression(rhs, rhs_minimum);
    }

    /// An expression that another acts on, in parentheses if it binds looser than `minimum`.
    fn write_operand_expression(&mut self, expression: &Expression, minimum: u8) {
        let needs_parentheses = get_binding(expression) < minimum;
        if needs_parentheses {
            self.write("(");
        }
        self.write_expression(expression);
        if needs_parentheses {
            self.write(")");
        }
    }
}

/// How tightly the left and the right operand of `op` must bind to be written without
/// parentheses.
fn get_operand_minimums(op: BinaryOperator, rhs: &Expression) -> (u8, u8) {
    let precedence = get_precedence(op);
    // `(a - b) - c` is read without its parentheses and `a - (b - c)` is not; for `**` it is
    // the other way round.
    let (lhs_minimum, rhs_minimum) = if is_right_associative(op) {
        (precedence + 1, precedence)
    } else {
        (precedence, precedence + 1)
    };
    // A sign after an operator is read as part of what follows it: `a ** -b`.
    if matches!(rhs.kind, ExpressionKind::UnaryExpression { .. }) {
        return (lhs_minimum, 0);
    }
    (lhs_minimum, rhs_minimum)
}

/// How tightly an expression holds together where another acts on it.
fn get_binding(expression: &Expression) -> u8 {
    match &expression.kind {
        ExpressionKind::BinaryExpression { op, .. } => get_precedence(*op),
        ExpressionKind::UnaryExpression { .. } => UNARY_PRECEDENCE,
        _ => PRIMARY,
    }
}

/// A duration as a program writes it: `10ns`.
fn get_duration_text(value: f64, unit: TimeUnit) -> String {
    let unit = match unit {
        TimeUnit::Dt => "dt",
        TimeUnit::Ns => "ns",
        TimeUnit::Us => "us",
        TimeUnit::Ms => "ms",
        TimeUnit::S => "s",
    };
    let is_whole = value.fract() == 0.0 && value.abs() < LARGEST_WHOLE_DURATION;
    if is_whole {
        format!("{value:.0}{unit}")
    } else {
        // `{:?}` writes a float with all the digits it takes to read it back.
        format!("{value:?}{unit}")
    }
}
