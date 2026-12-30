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

//! Declarations: of variables, constants, inputs and outputs, registers, qubits, subroutines,
//! externs and gates.

use crate::error::Result;

use crate::qasm::ast::{
    AccessControl, ClassicalArgument, ClassicalType, ClassicalTypeKind, Expression, ExternArgument,
    IOKeyword, Identifier, QuantumArgument, StatementKind, SubroutineArgument,
};
use crate::qasm::lexer::{Token, TokenKind};
use crate::qasm::parser::{Base, Parser, get_span};

impl Parser {
    /// `type name;` or `type name = value;`
    pub(super) fn parse_declaration(&mut self) -> Result<StatementKind> {
        let start = self.index;
        let classical_type = self.parse_type()?;
        let identifier = self.parse_identifier("a name for the variable")?;
        let init_expression = if self.accept(TokenKind::Equals) {
            Some(self.parse_value()?)
        } else {
            None
        };
        self.end_statement("a declaration")?;
        self.check_declaration_place(start, &classical_type)?;
        Ok(StatementKind::ClassicalDeclaration {
            classical_type,
            identifier,
            init_expression,
        })
    }

    /// Refuses a variable in a gate, and an array anywhere but at the top of the program.
    fn check_declaration_place(&self, start: usize, classical_type: &ClassicalType) -> Result<()> {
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
        Ok(())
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
        let io_identifier = match keyword.kind {
            TokenKind::Input => IOKeyword::Input,
            _ => IOKeyword::Output,
        };
        Ok(StatementKind::IODeclaration {
            io_identifier,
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
        let size = self.parse_optional_designator()?;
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
        let size = self.parse_optional_designator()?;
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
        let arguments = self.parse_subroutine_arguments()?;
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

    /// The arguments between the parentheses of a subroutine.
    fn parse_subroutine_arguments(&mut self) -> Result<Vec<SubroutineArgument>> {
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        Ok(arguments)
    }

    /// An argument in the definition of a subroutine: classical, or qubits.
    pub(super) fn parse_argument(&mut self) -> Result<SubroutineArgument> {
        match self.kind() {
            TokenKind::Qubit => self.parse_qubit_argument(),
            TokenKind::Qreg | TokenKind::Creg => self.parse_register_argument(),
            _ => self.parse_classical_argument(),
        }
    }

    /// `qubit[size] name`
    fn parse_qubit_argument(&mut self) -> Result<SubroutineArgument> {
        let start = self.index;
        self.take();
        let size = self.parse_optional_designator()?;
        let name = self.parse_identifier("a name for the argument")?;
        Ok(SubroutineArgument::Quantum(QuantumArgument {
            span: self.get_span_from(start),
            name,
            size,
        }))
    }

    /// `qreg name[size]` or `creg name[size]`, as OpenQASM 2 has them.
    fn parse_register_argument(&mut self) -> Result<SubroutineArgument> {
        let start = self.index;
        let keyword = self.take();
        let name = self.parse_identifier("a name for the argument")?;
        let size = self.parse_optional_designator()?;
        let span = self.get_span_from(start);
        if keyword.kind == TokenKind::Qreg {
            let argument = QuantumArgument { span, name, size };
            return Ok(SubroutineArgument::Quantum(argument));
        }
        Ok(SubroutineArgument::Classical(ClassicalArgument {
            span,
            classical_type: get_bits_of_register(&keyword, size),
            name,
            access: None,
        }))
    }

    /// `type name`
    fn parse_classical_argument(&mut self) -> Result<SubroutineArgument> {
        let start = self.index;
        let (classical_type, access) = self.parse_argument_type()?;
        let name = self.parse_identifier("a name for the argument")?;
        Ok(SubroutineArgument::Classical(ClassicalArgument {
            span: self.get_span_from(start),
            classical_type,
            name,
            access,
        }))
    }

    /// The type of a classical argument, and for an array what may be done with it.
    fn parse_argument_type(&mut self) -> Result<(ClassicalType, Option<AccessControl>)> {
        if matches!(self.kind(), TokenKind::Readonly | TokenKind::Mutable) {
            let (array, access) = self.parse_array_reference_type()?;
            return Ok((array, Some(access)));
        }
        Ok((self.parse_scalar_type()?, None))
    }

    /// `-> type`, if it is there.
    pub(super) fn parse_return_signature(&mut self) -> Result<Option<ClassicalType>> {
        if !self.accept(TokenKind::Arrow) {
            return Ok(None);
        }
        Ok(Some(self.parse_scalar_type()?))
    }

    /// `extern name(types) -> type;`
    pub(super) fn parse_extern(&mut self) -> Result<StatementKind> {
        let start = self.index;
        self.take();
        let name = self.parse_identifier("a name for the function")?;
        self.expect(TokenKind::LParen, "'('")?;
        let arguments = self.parse_extern_arguments()?;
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

    /// The types between the parentheses of an `extern`.
    fn parse_extern_arguments(&mut self) -> Result<Vec<ExternArgument>> {
        let mut arguments = Vec::new();
        while self.kind() != TokenKind::RParen {
            arguments.push(self.parse_extern_argument()?);
            if !self.accept(TokenKind::Comma) {
                break;
            }
        }
        Ok(arguments)
    }

    /// The type of an argument of an `extern`.
    pub(super) fn parse_extern_argument(&mut self) -> Result<ExternArgument> {
        let start = self.index;
        let (classical_type, access) = if self.kind() == TokenKind::Creg {
            let keyword = self.take();
            let size = self.parse_optional_designator()?;
            (get_bits_of_register(&keyword, size), None)
        } else {
            self.parse_argument_type()?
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
        let arguments = self.parse_gate_parameters()?;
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

    /// `(a, b)` if it is there; the names.
    fn parse_gate_parameters(&mut self) -> Result<Vec<Identifier>> {
        let mut parameters = Vec::new();
        if self.accept(TokenKind::LParen) {
            if self.kind() != TokenKind::RParen {
                parameters = self.parse_identifiers("a parameter of the gate")?;
            }
            self.expect(TokenKind::RParen, "')'")?;
        }
        Ok(parameters)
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
pub(super) fn get_bits_of_register(keyword: &Token, size: Option<Expression>) -> ClassicalType {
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
