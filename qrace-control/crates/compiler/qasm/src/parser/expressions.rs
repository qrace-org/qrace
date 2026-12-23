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

//! Expressions, with the reference's precedence of operators.

use rfqontrol_error::Result;

use super::types::is_type_start;
use super::{Parser, get_joined_span};
use crate::ast::{
    BinaryOperator, DiscreteSet, Expression, ExpressionKind, IndexElement, IndexItem,
    RangeDefinition, TimeUnit, UnaryOperator,
};
use crate::lexer::{Token, TokenKind};

/// Lower than any operator's precedence.
const LOWEST: u8 = 0;
/// A sign or a negation binds tighter than `*`, and looser than `**` and an index.
const UNARY: u8 = 12;

impl Parser {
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
            values.push(match self.kind() {
                TokenKind::LBrace => self.parse_array_literal()?,
                _ => self.parse_expression()?,
            });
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
        let second = match self.is_expression_start() {
            true => Some(self.parse_expression()?),
            false => None,
        };
        let (end, step) = match self.accept(TokenKind::Colon) {
            true => (Some(self.parse_expression()?), second),
            false => (second, None),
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
        loop {
            let kind = if self.kind() == TokenKind::LBracket {
                ExpressionKind::IndexExpression {
                    collection: Box::new(left),
                    index: self.parse_index_operator()?,
                }
            } else {
                let Some((op, precedence)) = get_binary_operator(&self.tokens[self.index]) else {
                    break;
                };
                if precedence < minimum {
                    break;
                }
                self.take();
                // `**` groups from the right, the others from the left.
                let above = match op {
                    BinaryOperator::Power => precedence,
                    _ => precedence + 1,
                };
                ExpressionKind::BinaryExpression {
                    op,
                    lhs: Box::new(left),
                    rhs: Box::new(self.parse_expression_above(above)?),
                }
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

    /// What an operator acts on: a literal, a name, a call, a cast, an expression in
    /// parentheses, or one of these with a sign or a negation before it.
    fn parse_operand_expression(&mut self) -> Result<Expression> {
        let start = self.index;
        let kind = match self.kind() {
            TokenKind::Tilde | TokenKind::ExclamationPoint | TokenKind::Minus => {
                let op = match self.take().kind {
                    TokenKind::Tilde => UnaryOperator::BitNot,
                    TokenKind::ExclamationPoint => UnaryOperator::Not,
                    _ => UnaryOperator::Negate,
                };
                ExpressionKind::UnaryExpression {
                    op,
                    expression: Box::new(self.parse_expression_above(UNARY)?),
                }
            }
            TokenKind::LParen => {
                self.take();
                let mut inner = self.parse_expression()?;
                self.expect(TokenKind::RParen, "')'")?;
                inner.span = self.get_span_from(start);
                return Ok(inner);
            }
            TokenKind::Durationof => {
                self.take();
                self.expect(TokenKind::LParen, "'(' after 'durationof'")?;
                let target = self.parse_block()?;
                self.expect(TokenKind::RParen, "')'")?;
                ExpressionKind::DurationOf { target }
            }
            TokenKind::Identifier if self.kind_at(1) == TokenKind::LParen => self.parse_call()?,
            TokenKind::Identifier | TokenKind::HardwareQubit => ExpressionKind::Identifier {
                name: self.take().text,
            },
            kind if is_type_start(kind) => {
                let classical_type = self.parse_type()?;
                self.expect(TokenKind::LParen, "'(' and the value to cast")?;
                let argument = self.parse_expression()?;
                self.expect(TokenKind::RParen, "')'")?;
                ExpressionKind::Cast {
                    classical_type: Box::new(classical_type),
                    argument: Box::new(argument),
                }
            }
            _ => self.parse_literal()?,
        };
        Ok(Expression {
            span: self.get_span_from(start),
            kind,
        })
    }

    /// `name(arguments)`. `sizeof` is a node of its own.
    fn parse_call(&mut self) -> Result<ExpressionKind> {
        let start = self.index;
        let name = self.parse_identifier("a name")?;
        let mut arguments = self.parse_optional_arguments()?;
        if name.name != "sizeof" {
            return Ok(ExpressionKind::FunctionCall { name, arguments });
        }
        if !matches!(arguments.len(), 1 | 2) {
            return Err(self.get_error(
                start,
                "'sizeof' takes an array, and after it a dimension if wanted",
            ));
        }
        let index = (arguments.len() == 2).then(|| Box::new(arguments.remove(1)));
        Ok(ExpressionKind::SizeOf {
            target: Box::new(arguments.remove(0)),
            index,
        })
    }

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

    fn get_float(&self, text: &str) -> Result<f64> {
        match text.trim().parse::<f64>() {
            Ok(value) if value.is_finite() => Ok(value),
            _ => Err(self.get_error(self.index, "a number too large for a 64-bit float")),
        }
    }

    fn get_bitstring(&self, bits: &str) -> Result<ExpressionKind> {
        match (u64::from_str_radix(bits, 2), u32::try_from(bits.len())) {
            (Ok(value), Ok(width)) if width <= u64::BITS => {
                Ok(ExpressionKind::BitstringLiteral { value, width })
            }
            _ => Err(self.get_error(self.index, "a string of more than 64 bits")),
        }
    }
}

/// The operator a token is, between two expressions, and how tightly it binds.
fn get_binary_operator(token: &Token) -> Option<(BinaryOperator, u8)> {
    let operator = match (token.kind, token.text.as_str()) {
        (TokenKind::DoubleAsterisk, _) => (BinaryOperator::Power, 13),
        (TokenKind::Asterisk, _) => (BinaryOperator::Multiply, 11),
        (TokenKind::Slash, _) => (BinaryOperator::Divide, 11),
        (TokenKind::Percent, _) => (BinaryOperator::Modulo, 11),
        (TokenKind::Plus, _) => (BinaryOperator::Add, 10),
        (TokenKind::Minus, _) => (BinaryOperator::Subtract, 10),
        (TokenKind::BitshiftOperator, "<<") => (BinaryOperator::ShiftLeft, 9),
        (TokenKind::BitshiftOperator, _) => (BinaryOperator::ShiftRight, 9),
        (TokenKind::ComparisonOperator, ">") => (BinaryOperator::Greater, 8),
        (TokenKind::ComparisonOperator, "<") => (BinaryOperator::Less, 8),
        (TokenKind::ComparisonOperator, ">=") => (BinaryOperator::GreaterEqual, 8),
        (TokenKind::ComparisonOperator, _) => (BinaryOperator::LessEqual, 8),
        (TokenKind::EqualityOperator, "==") => (BinaryOperator::Equal, 7),
        (TokenKind::EqualityOperator, _) => (BinaryOperator::NotEqual, 7),
        (TokenKind::Ampersand, _) => (BinaryOperator::BitAnd, 6),
        (TokenKind::Caret, _) => (BinaryOperator::BitXor, 5),
        (TokenKind::Pipe, _) => (BinaryOperator::BitOr, 4),
        (TokenKind::DoubleAmpersand, _) => (BinaryOperator::And, 3),
        (TokenKind::DoublePipe, _) => (BinaryOperator::Or, 2),
        _ => return None,
    };
    Some(operator)
}

/// Splits a duration as written, `10 ns`, into its number and its unit.
fn get_number_and_unit(text: &str) -> (&str, TimeUnit) {
    let units = [
        ("dt", TimeUnit::Dt),
        ("ns", TimeUnit::Ns),
        ("us", TimeUnit::Us),
        ("µs", TimeUnit::Us),
        ("ms", TimeUnit::Ms),
        ("s", TimeUnit::S),
    ];
    units
        .iter()
        .find_map(|(suffix, unit)| Some((text.strip_suffix(suffix)?, *unit)))
        .unwrap_or((text, TimeUnit::S))
}
