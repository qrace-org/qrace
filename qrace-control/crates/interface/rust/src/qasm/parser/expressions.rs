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

//! Expressions, with the reference's precedence of operators.

use crate::error::Result;

use super::types::is_type_start;
use super::{Parser, get_joined_span};
use crate::qasm::ast::{
    BinaryOperator, DiscreteSet, Expression, ExpressionKind, IndexElement, IndexItem,
    RangeDefinition, TimeUnit, UnaryOperator,
};
use crate::qasm::lexer::{Token, TokenKind};
use crate::qasm::operators::{UNARY_PRECEDENCE, get_precedence, is_right_associative};

/// Lower than any operator's precedence.
const LOWEST: u8 = 0;
/// The units of a duration, as written; `s` last, as the others end in it too.
const DURATION_UNITS: [(&str, TimeUnit); 6] = [
    ("dt", TimeUnit::Dt),
    ("ns", TimeUnit::Ns),
    ("us", TimeUnit::Us),
    ("µs", TimeUnit::Us),
    ("ms", TimeUnit::Ms),
    ("s", TimeUnit::S),
];

/// What goes on from an expression that has been read.
enum Link {
    /// `[…]`.
    Index,
    Binary(BinaryOperator),
}

impl Parser {
    /// An expression, as far as it goes.
    pub(super) fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_expression_above(LOWEST)
    }

    /// One or more expressions with commas between them. A comma may follow the last.
    pub(super) fn parse_expressions(&mut self) -> Result<Vec<Expression>> {
        let mut expressions = vec![self.parse_expression()?];
        while self.accept(TokenKind::Comma) && self.is_expression_start() {
            expressions.push(self.parse_expression()?);
        }
        Ok(expressions)
    }

    /// `(a, b)` if it is there; its expressions.
    pub(super) fn parse_optional_arguments(&mut self) -> Result<Vec<Expression>> {
        if !self.accept(TokenKind::LParen) {
            return Ok(Vec::new());
        }
        let arguments = match self.kind() {
            TokenKind::RParen => Vec::new(),
            _ => self.parse_expressions()?,
        };
        self.expect(TokenKind::RParen, "')'")?;
        Ok(arguments)
    }

    /// `a ++ b ++ c`, the value of an alias.
    pub(super) fn parse_alias_expression(&mut self) -> Result<Expression> {
        let mut left = self.parse_expression()?;
        let mut links = 0;
        while self.accept(TokenKind::DoublePlus) {
            let right = self.parse_expression()?;
            // A `Box` holds an expression inside an expression.
            left = Expression {
                span: get_joined_span(left.span, right.span),
                kind: ExpressionKind::Concatenation {
                    lhs: Box::new(left),
                    rhs: Box::new(right),
                },
            };
            links += 1;
            self.check_depth(links)?;
        }
        Ok(left)
    }

    /// `{a, b}`, a set of values to index by or to loop over.
    pub(super) fn parse_discrete_set(&mut self) -> Result<DiscreteSet> {
        let start = self.index;
        self.expect(TokenKind::LBrace, "'{'")?;
        let values = self.parse_expressions()?;
        self.expect(TokenKind::RBrace, "'}'")?;
        Ok(DiscreteSet {
            span: self.get_span_from(start),
            values,
        })
    }

    /// `{a, {b, c}}`, the value of an array.
    pub(super) fn parse_array_literal(&mut self) -> Result<Expression> {
        self.enter()?;
        let start = self.index;
        self.expect(TokenKind::LBrace, "'{'")?;
        if self.is_pulse && self.kind() == TokenKind::RBrace {
            // The reference parser of OpenPulse takes no empty list.
            return Err(self.get_unexpected("a value of the list"));
        }
        let mut values = Vec::new();
        while self.kind() != TokenKind::RBrace {
            let value = match self.kind() {
                TokenKind::LBrace => self.parse_array_literal()?,
                _ => self.parse_expression()?,
            };
            values.push(value);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RBrace, "'}'")?;
        self.leave();
        Ok(Expression {
            span: self.get_span_from(start),
            kind: ExpressionKind::ArrayLiteral { values },
        })
    }

    /// What is between a `[` and its `]` after a name or an expression.
    pub(super) fn parse_index_operator(&mut self) -> Result<IndexElement> {
        self.expect(TokenKind::LBracket, "'['")?;
        let element = if self.kind() == TokenKind::LBrace {
            IndexElement::DiscreteSet(self.parse_discrete_set()?)
        } else {
            let mut items = vec![self.parse_index_item()?];
            while self.accept(TokenKind::Comma) && self.kind() != TokenKind::RBracket {
                items.push(self.parse_index_item()?);
            }
            IndexElement::Items(items)
        };
        self.expect(TokenKind::RBracket, "']'")?;
        Ok(element)
    }

    /// One index or range between the brackets.
    fn parse_index_item(&mut self) -> Result<IndexItem> {
        let start = self.index;
        if self.kind() == TokenKind::Colon {
            return Ok(IndexItem::RangeDefinition(self.parse_range(start, None)?));
        }
        let expression = self.parse_expression()?;
        if self.kind() == TokenKind::Colon {
            let range = self.parse_range(start, Some(expression))?;
            return Ok(IndexItem::RangeDefinition(range));
        }
        Ok(IndexItem::Expression(expression))
    }

    /// `start:end` or `start:step:end`, from its first colon on. The range began at the token
    /// at `start`, with `first` if anything came before the colon.
    pub(super) fn parse_range(
        &mut self,
        start: usize,
        first: Option<Expression>,
    ) -> Result<RangeDefinition> {
        self.expect(TokenKind::Colon, "':'")?;
        let second = if self.is_expression_start() {
            Some(self.parse_expression()?)
        } else {
            None
        };
        // With a second colon, what was between the two is the step and the end follows.
        let (end, step) = if self.accept(TokenKind::Colon) {
            (Some(self.parse_expression()?), second)
        } else {
            (second, None)
        };
        Ok(RangeDefinition {
            span: self.get_span_from(start),
            start: first,
            end,
            step,
        })
    }

    /// Whether an expression can start with this token.
    pub(super) fn is_expression_start(&self) -> bool {
        let kind = self.kind();
        is_type_start(kind)
            || matches!(
                kind,
                TokenKind::LParen
                    | TokenKind::Tilde
                    | TokenKind::ExclamationPoint
                    | TokenKind::Minus
                    | TokenKind::Durationof
                    | TokenKind::Identifier
                    | TokenKind::HardwareQubit
                    | TokenKind::BinaryIntegerLiteral
                    | TokenKind::OctalIntegerLiteral
                    | TokenKind::DecimalIntegerLiteral
                    | TokenKind::HexIntegerLiteral
                    | TokenKind::FloatLiteral
                    | TokenKind::ImaginaryLiteral
                    | TokenKind::BooleanLiteral
                    | TokenKind::BitstringLiteral
                    | TokenKind::TimingLiteral
            )
    }

    /// An expression whose operators all bind at least as tightly as `minimum`.
    fn parse_expression_above(&mut self, minimum: u8) -> Result<Expression> {
        self.enter()?;
        let start = self.index;
        let mut left = self.parse_operand_expression()?;
        let mut links = 0;
        while let Some(link) = self.find_link(minimum) {
            let kind = match link {
                Link::Index => ExpressionKind::IndexExpression {
                    collection: Box::new(left),
                    index: self.parse_index_operator()?,
                },
                Link::Binary(op) => self.parse_binary(left, op)?,
            };
            left = Expression {
                span: self.get_span_from(start),
                kind,
            };
            links += 1;
            self.check_depth(links)?;
        }
        self.leave();
        Ok(left)
    }

    /// What goes on from an expression at this token: an index, or an operator that binds at
    /// least as tightly as `minimum`. None where the expression ends.
    fn find_link(&self, minimum: u8) -> Option<Link> {
        if self.kind() == TokenKind::LBracket {
            return Some(Link::Index);
        }
        let op = get_binary_operator(&self.tokens[self.index])?;
        (get_precedence(op) >= minimum).then_some(Link::Binary(op))
    }

    /// `lhs op rhs`, from the operator on.
    fn parse_binary(&mut self, lhs: Expression, op: BinaryOperator) -> Result<ExpressionKind> {
        self.take();
        let precedence = get_precedence(op);
        let right_minimum = if is_right_associative(op) {
            precedence
        } else {
            precedence + 1
        };
        let rhs = self.parse_expression_above(right_minimum)?;
        Ok(ExpressionKind::BinaryExpression {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        })
    }

    /// What an operator acts on: a literal, a name, a call, a cast, an expression in
    /// parentheses, or one of these with a sign or a negation before it.
    fn parse_operand_expression(&mut self) -> Result<Expression> {
        let start = self.index;
        let kind = match self.kind() {
            TokenKind::Tilde | TokenKind::ExclamationPoint | TokenKind::Minus => {
                self.parse_unary()?
            }
            TokenKind::LParen => return self.parse_parenthesised(),
            TokenKind::Durationof => self.parse_duration_of()?,
            TokenKind::Identifier if self.kind_at(1) == TokenKind::LParen => self.parse_call()?,
            TokenKind::Identifier | TokenKind::HardwareQubit => ExpressionKind::Identifier {
                name: self.take().text,
            },
            kind if is_type_start(kind) => self.parse_cast()?,
            _ => self.parse_literal()?,
        };
        Ok(Expression {
            span: self.get_span_from(start),
            kind,
        })
    }

    /// `-operand`, `!operand` or `~operand`.
    fn parse_unary(&mut self) -> Result<ExpressionKind> {
        let op = match self.take().kind {
            TokenKind::Tilde => UnaryOperator::BitNot,
            TokenKind::ExclamationPoint => UnaryOperator::Not,
            _ => UnaryOperator::Negate,
        };
        let operand = self.parse_expression_above(UNARY_PRECEDENCE)?;
        Ok(ExpressionKind::UnaryExpression {
            op,
            expression: Box::new(operand),
        })
    }

    /// `(expression)`: the expression, with a span that takes in the parentheses.
    fn parse_parenthesised(&mut self) -> Result<Expression> {
        let start = self.index;
        self.take();
        let mut inner = self.parse_expression()?;
        self.expect(TokenKind::RParen, "')'")?;
        inner.span = self.get_span_from(start);
        Ok(inner)
    }

    /// `durationof({ body })`
    fn parse_duration_of(&mut self) -> Result<ExpressionKind> {
        self.take();
        self.expect(TokenKind::LParen, "'(' after 'durationof'")?;
        let target = self.parse_block()?;
        self.expect(TokenKind::RParen, "')'")?;
        Ok(ExpressionKind::DurationOf { target })
    }

    /// `type(argument)`
    fn parse_cast(&mut self) -> Result<ExpressionKind> {
        let classical_type = self.parse_type()?;
        self.expect(TokenKind::LParen, "'(' and the value to cast")?;
        let argument = self.parse_expression()?;
        self.expect(TokenKind::RParen, "')'")?;
        Ok(ExpressionKind::Cast {
            classical_type: Box::new(classical_type),
            argument: Box::new(argument),
        })
    }

    /// `name(arguments)`. `sizeof` is a node of its own.
    fn parse_call(&mut self) -> Result<ExpressionKind> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let arguments = self.parse_optional_arguments()?;
        if name.name != "sizeof" {
            return Ok(ExpressionKind::FunctionCall { name, arguments });
        }
        self.get_size_of(start, arguments)
    }

    /// The `sizeof` that the arguments make. `start` is where it is.
    fn get_size_of(&self, start: usize, mut arguments: Vec<Expression>) -> Result<ExpressionKind> {
        if !matches!(arguments.len(), 1 | 2) {
            return Err(self.get_error(
                start,
                "'sizeof' takes an array, and after it a dimension if wanted",
            ));
        }
        let index = if arguments.len() == 2 {
            Some(Box::new(arguments.remove(1)))
        } else {
            None
        };
        let target = Box::new(arguments.remove(0));
        Ok(ExpressionKind::SizeOf { target, index })
    }

    /// A number, a duration, `true`, `false` or a string of bits.
    fn parse_literal(&mut self) -> Result<ExpressionKind> {
        let token = &self.tokens[self.index];
        let text = token.text.replace('_', "");
        let kind = match token.kind {
            TokenKind::DecimalIntegerLiteral => self.get_integer(&text, 10)?,
            TokenKind::BinaryIntegerLiteral => self.get_integer(&text[2..], 2)?,
            TokenKind::OctalIntegerLiteral => self.get_integer(&text[2..], 8)?,
            TokenKind::HexIntegerLiteral => self.get_integer(&text[2..], 16)?,
            TokenKind::FloatLiteral => ExpressionKind::FloatLiteral {
                value: self.get_float(&text)?,
            },
            TokenKind::ImaginaryLiteral => ExpressionKind::ImaginaryLiteral {
                value: self.get_float(text.trim_end_matches("im"))?,
            },
            TokenKind::BooleanLiteral => ExpressionKind::BooleanLiteral {
                value: text == "true",
            },
            TokenKind::BitstringLiteral => self.get_bitstring(text.trim_matches('"'))?,
            TokenKind::TimingLiteral => {
                let (number, unit) = get_number_and_unit(&text);
                ExpressionKind::DurationLiteral {
                    value: self.get_float(number)?,
                    unit,
                }
            }
            _ => return Err(self.get_unexpected("an expression")),
        };
        self.take();
        Ok(kind)
    }

    /// The whole number written as `digits` in the base `radix`.
    fn get_integer(&self, digits: &str, radix: u32) -> Result<ExpressionKind> {
        let Ok(value) = u64::from_str_radix(digits, radix) else {
            return Err(self.get_error(self.index, "a whole number that does not fit in 64 bits"));
        };
        Ok(ExpressionKind::IntegerLiteral { value })
    }

    /// The finite number written as `text`.
    fn get_float(&self, text: &str) -> Result<f64> {
        match text.trim().parse::<f64>() {
            Ok(value) if value.is_finite() => Ok(value),
            _ => Err(self.get_error(self.index, "a number too large for a 64-bit float")),
        }
    }

    /// The literal of a string of bits, without its quotes.
    fn get_bitstring(&self, bits: &str) -> Result<ExpressionKind> {
        match (u64::from_str_radix(bits, 2), u32::try_from(bits.len())) {
            (Ok(value), Ok(width)) if width <= u64::BITS => {
                Ok(ExpressionKind::BitstringLiteral { value, width })
            }
            _ => Err(self.get_error(self.index, "a string of more than 64 bits")),
        }
    }
}

/// The operator a token is, between two expressions.
fn get_binary_operator(token: &Token) -> Option<BinaryOperator> {
    let operator = match (token.kind, token.text.as_str()) {
        (TokenKind::DoubleAsterisk, _) => BinaryOperator::Power,
        (TokenKind::Asterisk, _) => BinaryOperator::Multiply,
        (TokenKind::Slash, _) => BinaryOperator::Divide,
        (TokenKind::Percent, _) => BinaryOperator::Modulo,
        (TokenKind::Plus, _) => BinaryOperator::Add,
        (TokenKind::Minus, _) => BinaryOperator::Subtract,
        (TokenKind::BitshiftOperator, "<<") => BinaryOperator::ShiftLeft,
        (TokenKind::BitshiftOperator, _) => BinaryOperator::ShiftRight,
        (TokenKind::ComparisonOperator, ">") => BinaryOperator::Greater,
        (TokenKind::ComparisonOperator, "<") => BinaryOperator::Less,
        (TokenKind::ComparisonOperator, ">=") => BinaryOperator::GreaterEqual,
        (TokenKind::ComparisonOperator, _) => BinaryOperator::LessEqual,
        (TokenKind::EqualityOperator, "==") => BinaryOperator::Equal,
        (TokenKind::EqualityOperator, _) => BinaryOperator::NotEqual,
        (TokenKind::Ampersand, _) => BinaryOperator::BitAnd,
        (TokenKind::Caret, _) => BinaryOperator::BitXor,
        (TokenKind::Pipe, _) => BinaryOperator::BitOr,
        (TokenKind::DoubleAmpersand, _) => BinaryOperator::And,
        (TokenKind::DoublePipe, _) => BinaryOperator::Or,
        _ => return None,
    };
    Some(operator)
}

/// Splits a duration as written, `10 ns`, into its number and its unit.
fn get_number_and_unit(text: &str) -> (&str, TimeUnit) {
    for (suffix, unit) in DURATION_UNITS {
        if let Some(number) = text.strip_suffix(suffix) {
            return (number, unit);
        }
    }
    (text, TimeUnit::S)
}
