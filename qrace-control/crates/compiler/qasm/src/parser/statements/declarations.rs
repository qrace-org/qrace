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

//! Declarations: of variables, constants, inputs and outputs, registers, qubits, subroutines,\nexterns and gates.

use rfqontrol_error::Result;

use crate::ast::{
    ClassicalArgument, ClassicalType, ClassicalTypeKind, Expression, ExternArgument, IOKeyword,
    Identifier, QuantumArgument, StatementKind, SubroutineArgument,
};
use crate::lexer::TokenKind;
use crate::parser::{Base, Parser, get_span};

impl Parser {
    /// `type name;` or `type name = value;`
    pub(super) fn parse_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let classical_type = self.parse_type()?;
        let identifier = self.parse_identifier("a name for the variable")?;
        let init_expression = match self.accept(TokenKind::Equals) {
            true => Some(self.parse_value()?),
            false => None,
        };
        self.end_statement("a declaration")?;
        if self.is_in(Base::Gate) {
            return Err(self.get_error(start, "a variable is declared in a gate"));
        }
        let is_array = matches!(classical_type.kind, ClassicalTypeKind::ArrayType { .. });
        if is_array && !self.is_global() {
            return Err(self.get_error(
                start,
                "an array is declared in a block; arrays are declared at the top of a program",
            ));
        }
        Ok(StatementKind::ClassicalDeclaration {
            classical_type,
            identifier,
            init_expression,
        })
    }

    /// `const type name = value;`
    pub(super) fn parse_constant(&mut self) -> Result<StatementKind> {
        self.take();
        let classical_type = self.parse_scalar_type()?;
        let identifier = self.parse_identifier("a name for the constant")?;
        self.expect(TokenKind::Equals, "'=' and the value of the constant")?;
        let init_expression = self.parse_value()?;
        self.end_statement("a constant")?;
        Ok(StatementKind::ConstantDeclaration {
            classical_type,
            identifier,
            init_expression,
        })
    }

    /// `input type name;` or `output type name;`
    pub(super) fn parse_io_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let keyword = self.take();
        let classical_type = self.parse_type()?;
        let identifier = self.parse_identifier("a name for the variable")?;
        self.end_statement("a declaration")?;
        self.check_is_global(start, &format!("an '{}' declaration", keyword.text))?;
        Ok(StatementKind::IODeclaration {
            io_identifier: match keyword.kind {
                TokenKind::Input => IOKeyword::Input,
                _ => IOKeyword::Output,
            },
            classical_type,
            identifier,
        })
    }

    /// `qreg name[size];` or `creg name[size];`, as OpenQASM 2 has them.
    pub(super) fn parse_register(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let keyword = self.take();
        let identifier = self.parse_identifier("a name for the register")?;
        let size_start = self.index;
        let size = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        if let Some(size) = &size {
            self.check_size_is_positive(size, size_start, &keyword.text)?;
        }
        self.end_statement("a declaration")?;
        if keyword.kind == TokenKind::Qreg {
            self.check_is_global(start, "a declaration of qubits")?;
            return Ok(StatementKind::QubitDeclaration {
                qubit: identifier,
                size,
            });
        }
        Ok(StatementKind::ClassicalDeclaration {
            classical_type: get_bits_of_register(&keyword, size),
            identifier,
            init_expression: None,
        })
    }

    /// `qubit[size] name;`
    pub(super) fn parse_qubit_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let size = match self.kind() {
            TokenKind::LBracket => Some(self.parse_designator()?),
            _ => None,
        };
        let qubit = self.parse_identifier("a name for the qubits")?;
        self.end_statement("a declaration")?;
        self.check_is_global(start, "a declaration of qubits")?;
        Ok(StatementKind::QubitDeclaration { qubit, size })
    }

    /// `def name(arguments) -> type { body }`
    pub(super) fn parse_subroutine(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the subroutine")?;
        self.expect(TokenKind::LParen, "'('")?;
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen, "')'")?;
        let return_type = self.parse_return_signature()?;
        self.check_is_global(start, "the definition of a subroutine")?;
        let body = self.parse_definition_body(Base::Subroutine)?;
        Ok(StatementKind::SubroutineDefinition {
            name,
            arguments,
            body,
            return_type,
        })
    }

    /// An argument in the definition of a subroutine: classical, or qubits.
    pub(super) fn parse_argument(&mut self) -> Result<SubroutineArgument> {
        let start = self.index;
        let (classical_type, access) = match self.kind() {
            TokenKind::Qubit => {
                self.take();
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                let name = self.parse_identifier("a name for the argument")?;
                return Ok(SubroutineArgument::Quantum(QuantumArgument {
                    span: self.get_span_from(start),
                    name,
                    size,
                }));
            }
            TokenKind::Qreg | TokenKind::Creg => {
                let keyword = self.take();
                let name = self.parse_identifier("a name for the argument")?;
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                let span = self.get_span_from(start);
                return Ok(match keyword.kind {
                    TokenKind::Qreg => {
                        SubroutineArgument::Quantum(QuantumArgument { span, name, size })
                    }
                    _ => SubroutineArgument::Classical(ClassicalArgument {
                        span,
                        classical_type: get_bits_of_register(&keyword, size),
                        name,
                        access: None,
                    }),
                });
            }
            TokenKind::Readonly | TokenKind::Mutable => {
                let (array, access) = self.parse_array_reference_type()?;
                (array, Some(access))
            }
            _ => (self.parse_scalar_type()?, None),
        };
        let name = self.parse_identifier("a name for the argument")?;
        Ok(SubroutineArgument::Classical(ClassicalArgument {
            span: self.get_span_from(start),
            classical_type,
            name,
            access,
        }))
    }

    /// `-> type`, if it is there.
    pub(super) fn parse_return_signature(&mut self) -> Result<Option<ClassicalType>> {
        match self.accept(TokenKind::Arrow) {
            true => Ok(Some(self.parse_scalar_type()?)),
            false => Ok(None),
        }
    }

    /// `extern name(types) -> type;`
    pub(super) fn parse_extern(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the function")?;
        self.expect(TokenKind::LParen, "'('")?;
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_extern_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen, "')'")?;
        let return_type = self.parse_return_signature()?;
        self.end_statement("an 'extern'")?;
        self.check_is_global(start, "an 'extern'")?;
        Ok(StatementKind::ExternDeclaration {
            name,
            arguments,
            return_type,
        })
    }

    /// The type of an argument of an `extern`.
    pub(super) fn parse_extern_argument(&mut self) -> Result<ExternArgument> {
        let start = self.index;
        let (classical_type, access) = match self.kind() {
            TokenKind::Creg => {
                let keyword = self.take();
                let size = match self.kind() {
                    TokenKind::LBracket => Some(self.parse_designator()?),
                    _ => None,
                };
                (get_bits_of_register(&keyword, size), None)
            }
            TokenKind::Readonly | TokenKind::Mutable => {
                let (array, access) = self.parse_array_reference_type()?;
                (array, Some(access))
            }
            _ => (self.parse_scalar_type()?, None),
        };
        Ok(ExternArgument {
            span: self.get_span_from(start),
            classical_type,
            access,
        })
    }

    /// `gate name(parameters) qubits { body }`
    pub(super) fn parse_gate_definition(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the gate")?;
        let mut arguments = Vec::new();
        if self.accept(TokenKind::LParen) {
            if self.kind() != TokenKind::RParen {
                arguments = self.parse_identifiers("a parameter of the gate")?;
            }
            self.expect(TokenKind::RParen, "')'")?;
        }
        let qubits = self.parse_identifiers("a qubit of the gate")?;
        self.check_is_global(start, "the definition of a gate")?;
        let body = self.parse_definition_body(Base::Gate)?;
        Ok(StatementKind::QuantumGateDefinition {
            name,
            arguments,
            qubits,
            body,
        })
    }

    /// One or more names with commas between them. A comma may follow the last.
    pub(super) fn parse_identifiers(&mut self, what: &str) -> Result<Vec<Identifier>> {
        let mut identifiers = vec![self.parse_identifier(what)?];
        while self.accept(TokenKind::Comma) && self.kind() == TokenKind::Identifier {
            identifiers.push(self.parse_identifier(what)?);
        }
        Ok(identifiers)
    }

    /// `let target = a ++ b;`
    pub(super) fn parse_alias(&mut self) -> Result<StatementKind> {
        self.take();
        let target = self.parse_identifier("a name for the alias")?;
        self.expect(TokenKind::Equals, "'='")?;
        let value = self.parse_alias_expression()?;
        self.end_statement("an alias")?;
        Ok(StatementKind::AliasStatement { target, value })
    }
}

/// The type of `creg name[size]`: bits.
pub(super) fn get_bits_of_register(
    keyword: &crate::lexer::Token,
    size: Option<Expression>,
) -> ClassicalType {
    let mut span = get_span(keyword, keyword);
    if let Some(size) = &size {
        span.end_line = size.span.end_line;
        span.end_column = size.span.end_column;
    }
    ClassicalType {
        span,
        kind: ClassicalTypeKind::BitType {
            size: size.map(Box::new),
        },
    }
}
