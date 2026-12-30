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

//! Types: `int[32]`, `complex[float[64]]`, `array[int, 2, 3]`.

use crate::error::Result;

use super::Parser;
use crate::qasm::ast::{
    AccessControl, ArrayReferenceDimensions, ClassicalType, ClassicalTypeKind, Expression,
    ExpressionKind,
};
use crate::qasm::lexer::TokenKind;

/// Whether a type, of a scalar or an array, starts with a token of this kind.
pub(super) fn is_type_start(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Bit
            | TokenKind::Int
            | TokenKind::Uint
            | TokenKind::Float
            | TokenKind::Angle
            | TokenKind::Bool
            | TokenKind::Duration
            | TokenKind::Stretch
            | TokenKind::Port
            | TokenKind::Frame
            | TokenKind::Waveform
            | TokenKind::Complex
            | TokenKind::Array
    )
}

impl Parser {
    /// The type of a scalar or of an array.
    pub(super) fn parse_type(&mut self) -> Result<ClassicalType> {
        match self.kind() {
            TokenKind::Array => self.parse_array_type(),
            _ => self.parse_scalar_type(),
        }
    }

    /// A type that is no array.
    pub(super) fn parse_scalar_type(&mut self) -> Result<ClassicalType> {
        let start = self.index;
        let kind = match self.take().kind {
            TokenKind::Bit => ClassicalTypeKind::BitType {
                size: self.parse_size(None)?,
            },
            TokenKind::Int => ClassicalTypeKind::IntType {
                size: self.parse_size(Some("int"))?,
            },
            TokenKind::Uint => ClassicalTypeKind::UintType {
                size: self.parse_size(Some("uint"))?,
            },
            TokenKind::Angle => ClassicalTypeKind::AngleType {
                size: self.parse_size(Some("angle"))?,
            },
            TokenKind::Float => ClassicalTypeKind::FloatType {
                size: self.parse_size(None)?,
            },
            TokenKind::Bool => ClassicalTypeKind::BoolType,
            TokenKind::Duration => ClassicalTypeKind::DurationType,
            TokenKind::Stretch => ClassicalTypeKind::StretchType,
            TokenKind::Port => ClassicalTypeKind::PortType,
            TokenKind::Frame => ClassicalTypeKind::FrameType,
            TokenKind::Waveform => ClassicalTypeKind::WaveformType,
            TokenKind::Complex => ClassicalTypeKind::ComplexType {
                base_type: self.parse_complex_base()?,
            },
            _ => {
                // Step back, for the error to name the token that was taken.
                self.index = start;
                return Err(self.get_unexpected("a type"));
            }
        };
        Ok(ClassicalType {
            span: self.get_span_from(start),
            kind,
        })
    }

    /// The size in brackets after a type, if there is one. A type named by `positive_name` is
    /// refused a size of zero or less, as the reference refuses it.
    fn parse_size(&mut self, positive_name: Option<&str>) -> Result<Option<Box<Expression>>> {
        if self.kind() != TokenKind::LBracket {
            return Ok(None);
        }
        let start = self.index;
        let size = self.parse_designator()?;
        if let Some(name) = positive_name {
            self.check_size_is_positive(&size, start, name)?;
        }
        Ok(Some(Box::new(size)))
    }

    /// `[float[64]]` after `complex`: its parts can only be floats.
    fn parse_complex_base(&mut self) -> Result<Option<Box<ClassicalType>>> {
        if !self.accept(TokenKind::LBracket) {
            return Ok(None);
        }
        let start = self.index;
        // `complex[complex[...]]` is refused, but only once its innermost type was read.
        self.enter()?;
        let base = self.parse_scalar_type()?;
        self.leave();
        if !matches!(base.kind, ClassicalTypeKind::FloatType { .. }) {
            return Err(self.get_error(start, "the parts of a complex number are of a float type"));
        }
        self.expect(TokenKind::RBracket, "']'")?;
        Ok(Some(Box::new(base)))
    }

    /// `array[type, size, ...]`
    fn parse_array_type(&mut self) -> Result<ClassicalType> {
        let start = self.index;
        self.take();
        self.expect(TokenKind::LBracket, "'[' after 'array'")?;
        let base = self.parse_element_type()?;
        self.expect(TokenKind::Comma, "',' and the size of the array")?;
        let dimensions = self.parse_dimensions()?;
        self.expect(TokenKind::RBracket, "']'")?;
        Ok(ClassicalType {
            span: self.get_span_from(start),
            kind: ClassicalTypeKind::ArrayType {
                base_type: Box::new(base),
                dimensions,
            },
        })
    }

    /// The type of the values of an array.
    fn parse_element_type(&mut self) -> Result<ClassicalType> {
        let base_start = self.index;
        let base = self.parse_scalar_type()?;
        if matches!(base.kind, ClassicalTypeKind::StretchType) {
            return Err(self.get_error(base_start, "an array cannot hold values of type 'stretch'"));
        }
        if matches!(
            base.kind,
            ClassicalTypeKind::PortType
                | ClassicalTypeKind::FrameType
                | ClassicalTypeKind::WaveformType
        ) {
            return Err(self.get_error(
                base_start,
                "an array cannot hold ports, frames or waveforms",
            ));
        }
        Ok(base)
    }

    /// The sizes of an array, one for each of its dimensions.
    fn parse_dimensions(&mut self) -> Result<Vec<Expression>> {
        let mut dimensions = Vec::new();
        loop {
            let dimension_start = self.index;
            let dimension = self.parse_expression()?;
            if matches!(dimension.kind, ExpressionKind::UnaryExpression { .. }) {
                return Err(self.get_error(dimension_start, "the size of an array is not negative"));
            }
            dimensions.push(dimension);
            if !self.accept(TokenKind::Comma) || self.kind() == TokenKind::RBracket {
                break;
            }
        }
        Ok(dimensions)
    }

    /// `readonly array[type, size, ...]` or `mutable array[type, #dim = count]`, the type of an
    /// array a subroutine is given.
    pub(super) fn parse_array_reference_type(&mut self) -> Result<(ClassicalType, AccessControl)> {
        let start = self.index;
        let access = match self.take().kind {
            TokenKind::Readonly => AccessControl::Readonly,
            _ => AccessControl::Mutable,
        };
        self.expect(TokenKind::Array, "'array'")?;
        self.expect(TokenKind::LBracket, "'[' after 'array'")?;
        let base = self.parse_scalar_type()?;
        self.expect(TokenKind::Comma, "',' and the size of the array")?;
        let dimensions = if self.accept(TokenKind::Dim) {
            self.expect(TokenKind::Equals, "'=' after '#dim'")?;
            ArrayReferenceDimensions::Count(Box::new(self.parse_expression()?))
        } else {
            ArrayReferenceDimensions::Sizes(self.parse_expressions()?)
        };
        self.expect(TokenKind::RBracket, "']'")?;
        let array = ClassicalType {
            span: self.get_span_from(start),
            kind: ClassicalTypeKind::ArrayReferenceType {
                base_type: Box::new(base),
                dimensions,
            },
        };
        Ok((array, access))
    }

    /// An expression in brackets: a size or a duration. Its span takes in the brackets.
    pub(super) fn parse_designator(&mut self) -> Result<Expression> {
        let start = self.index;
        self.expect(TokenKind::LBracket, "'['")?;
        let mut expression = self.parse_expression()?;
        self.expect(TokenKind::RBracket, "']'")?;
        expression.span = self.get_span_from(start);
        Ok(expression)
    }

    /// [`Self::parse_designator`], if a `[` is here.
    pub(super) fn parse_optional_designator(&mut self) -> Result<Option<Expression>> {
        if self.kind() != TokenKind::LBracket {
            return Ok(None);
        }
        Ok(Some(self.parse_designator()?))
    }

    /// Refuses a size that is written as zero or with a sign. `start` is where the size is.
    pub(super) fn check_size_is_positive(
        &self,
        size: &Expression,
        start: usize,
        name: &str,
    ) -> Result<()> {
        let is_positive = !matches!(
            size.kind,
            ExpressionKind::UnaryExpression { .. } | ExpressionKind::IntegerLiteral { value: 0 }
        );
        if !is_positive {
            return Err(self.get_error(start, &format!("the size of '{name}' is 1 or more")));
        }
        Ok(())
    }
}
