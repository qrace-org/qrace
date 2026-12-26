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

//! The syntax tree of an OpenQASM 3 program.
//!
//! It has the shape of `openqasm3.ast`, the tree of the Python reference parser: the same
//! nodes, with the same names and fields. As JSON, a node is an object with its name under
//! `node`, its [`Span`] under `span`, and its fields.

use serde::{Serialize, Serializer};

/// Where a node is in the text: from its first character to its last.
///
/// Lines count from 1 and columns from 0, in characters, as in the reference. An expression in
/// parentheses, or in the brackets of a size or duration, takes them into its span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Span {
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct Program {
    pub span: Span,
    pub statements: Vec<Statement>,
    /// What follows `OPENQASM`, as written: `3` or `3.0`.
    pub version: Option<String>,
}

/// A statement, the annotations before it, and where they are.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub span: Span,
    pub annotations: Vec<Annotation>,
    pub kind: StatementKind,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub enum StatementKind {
    /// `pragma` and the rest of its line. It takes no annotations.
    Pragma {
        command: String,
    },
    /// Statements in braces.
    CompoundStatement {
        statements: Vec<Statement>,
    },
    Include {
        filename: String,
    },
    ExpressionStatement {
        expression: Expression,
    },
    /// `qubit[size] name;` or `qreg name[size];`
    QubitDeclaration {
        qubit: Identifier,
        size: Option<Expression>,
    },
    QuantumGateDefinition {
        name: Identifier,
        arguments: Vec<Identifier>,
        qubits: Vec<Identifier>,
        body: Vec<Statement>,
    },
    ExternDeclaration {
        name: Identifier,
        arguments: Vec<ExternArgument>,
        return_type: Option<ClassicalType>,
    },
    /// A gate applied to qubits. A hardware qubit, `$0`, is an identifier of that name.
    QuantumGate {
        modifiers: Vec<QuantumGateModifier>,
        name: Identifier,
        arguments: Vec<Expression>,
        qubits: Vec<Operand>,
        duration: Option<Expression>,
    },
    /// `gphase`
    QuantumPhase {
        modifiers: Vec<QuantumGateModifier>,
        argument: Expression,
        qubits: Vec<Operand>,
    },
    QuantumNop {
        operands: Vec<Operand>,
    },
    /// `measure q -> c;` or `c = measure q;`
    QuantumMeasurementStatement {
        measure: Measurement,
        target: Option<Operand>,
    },
    QuantumBarrier {
        qubits: Vec<Operand>,
    },
    QuantumReset {
        qubits: Operand,
    },
    /// A classical variable. `creg name[size];` is a declaration of bits.
    ClassicalDeclaration {
        #[serde(rename = "type")]
        classical_type: ClassicalType,
        identifier: Identifier,
        init_expression: Option<Value>,
    },
    IODeclaration {
        io_identifier: IOKeyword,
        #[serde(rename = "type")]
        classical_type: ClassicalType,
        identifier: Identifier,
    },
    ConstantDeclaration {
        #[serde(rename = "type")]
        classical_type: ClassicalType,
        identifier: Identifier,
        init_expression: Value,
    },
    /// `defcalgrammar "name";`
    CalibrationGrammarDeclaration {
        name: String,
    },
    /// `cal { body }`. In the body, `port`, `frame` and `waveform` are types.
    CalibrationStatement {
        body: Vec<Statement>,
    },
    /// `defcal`. The name can be `measure`, `reset` or `delay`.
    CalibrationDefinition {
        name: Identifier,
        arguments: Vec<CalibrationArgument>,
        qubits: Vec<Identifier>,
        return_type: Option<ClassicalType>,
        body: Vec<Statement>,
    },
    SubroutineDefinition {
        name: Identifier,
        arguments: Vec<SubroutineArgument>,
        body: Vec<Statement>,
        return_type: Option<ClassicalType>,
    },
    ReturnStatement {
        expression: Option<Value>,
    },
    BreakStatement,
    ContinueStatement,
    EndStatement,
    /// `if`
    BranchingStatement {
        condition: Expression,
        if_block: Vec<Statement>,
        else_block: Vec<Statement>,
    },
    WhileLoop {
        while_condition: Expression,
        block: Vec<Statement>,
    },
    ForInLoop {
        #[serde(rename = "type")]
        classical_type: ClassicalType,
        identifier: Identifier,
        set_declaration: SetDeclaration,
        block: Vec<Statement>,
    },
    /// Each case is its values and its statements.
    SwitchStatement {
        target: Expression,
        cases: Vec<(Vec<Expression>, CompoundStatement)>,
        default: Option<CompoundStatement>,
    },
    DelayInstruction {
        duration: Expression,
        qubits: Vec<Operand>,
    },
    Box {
        duration: Option<Expression>,
        body: Vec<Statement>,
    },
    /// `let target = value;`
    AliasStatement {
        target: Identifier,
        value: Expression,
    },
    ClassicalAssignment {
        lvalue: Operand,
        op: AssignmentOperator,
        rvalue: Expression,
    },
}

/// `@keyword command`, before a statement.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct Annotation {
    pub span: Span,
    pub keyword: String,
    pub command: Option<String>,
}

/// The statements of one case of a `switch`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct CompoundStatement {
    pub span: Span,
    pub annotations: Vec<Annotation>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Expression {
    pub span: Span,
    #[serde(flatten)]
    pub kind: ExpressionKind,
}

// A `Box` is a pointer to a node: an expression cannot hold another of its own kind in place,
// as it would have no size.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub enum ExpressionKind {
    Identifier {
        name: String,
    },
    UnaryExpression {
        op: UnaryOperator,
        expression: Box<Expression>,
    },
    BinaryExpression {
        op: BinaryOperator,
        lhs: Box<Expression>,
        rhs: Box<Expression>,
    },
    IntegerLiteral {
        value: u64,
    },
    FloatLiteral {
        value: f64,
    },
    /// `2im` has the value 2.
    ImaginaryLiteral {
        value: f64,
    },
    BooleanLiteral {
        value: bool,
    },
    /// `"0110"` has the value 6 and the width 4.
    BitstringLiteral {
        value: u64,
        width: u32,
    },
    DurationLiteral {
        value: f64,
        unit: TimeUnit,
    },
    ArrayLiteral {
        values: Vec<Expression>,
    },
    FunctionCall {
        name: Identifier,
        arguments: Vec<Expression>,
    },
    Cast {
        #[serde(rename = "type")]
        classical_type: Box<ClassicalType>,
        argument: Box<Expression>,
    },
    IndexExpression {
        collection: Box<Expression>,
        index: IndexElement,
    },
    /// `lhs ++ rhs`, in an alias.
    Concatenation {
        lhs: Box<Expression>,
        rhs: Box<Expression>,
    },
    DurationOf {
        target: Vec<Statement>,
    },
    SizeOf {
        target: Box<Expression>,
        index: Option<Box<Expression>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "node")]
pub struct Identifier {
    pub span: Span,
    pub name: String,
}

/// A name with one or more indices after it: `q[0]`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct IndexedIdentifier {
    pub span: Span,
    pub name: Identifier,
    pub indices: Vec<IndexElement>,
}

/// What a gate, a measurement or an assignment acts on.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Operand {
    Identifier(Identifier),
    IndexedIdentifier(IndexedIdentifier),
}

/// What is between one pair of index brackets.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum IndexElement {
    /// `[{0, 2}]`
    DiscreteSet(DiscreteSet),
    /// `[0, 1:3]`
    Items(Vec<IndexItem>),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum IndexItem {
    Expression(Expression),
    RangeDefinition(RangeDefinition),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct DiscreteSet {
    pub span: Span,
    pub values: Vec<Expression>,
}

/// `start:end` or `start:step:end`, each part optional.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct RangeDefinition {
    pub span: Span,
    pub start: Option<Expression>,
    pub end: Option<Expression>,
    pub step: Option<Expression>,
}

/// What a `for` loop runs over.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SetDeclaration {
    RangeDefinition(RangeDefinition),
    DiscreteSet(DiscreteSet),
    Expression(Expression),
}

/// `measure q`
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct QuantumMeasurement {
    pub span: Span,
    pub qubit: Operand,
}

/// A call on qubits that gives a value, as `measure` does: `name(arguments) qubits`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct QuantumCallExpression {
    pub span: Span,
    pub name: Identifier,
    pub arguments: Vec<Expression>,
    pub qubits: Vec<Operand>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Measurement {
    QuantumMeasurement(QuantumMeasurement),
    QuantumCallExpression(QuantumCallExpression),
}

/// What a declaration or a `return` takes its value from.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Expression(Expression),
    Measurement(Measurement),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct QuantumGateModifier {
    pub span: Span,
    pub modifier: GateModifierName,
    pub argument: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClassicalType {
    pub span: Span,
    #[serde(flatten)]
    pub kind: ClassicalTypeKind,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub enum ClassicalTypeKind {
    IntType {
        size: Option<Box<Expression>>,
    },
    UintType {
        size: Option<Box<Expression>>,
    },
    FloatType {
        size: Option<Box<Expression>>,
    },
    /// The base type, if given, is a `FloatType`.
    ComplexType {
        base_type: Option<Box<ClassicalType>>,
    },
    AngleType {
        size: Option<Box<Expression>>,
    },
    BitType {
        size: Option<Box<Expression>>,
    },
    BoolType,
    ArrayType {
        base_type: Box<ClassicalType>,
        dimensions: Vec<Expression>,
    },
    /// An array argument of a subroutine.
    ArrayReferenceType {
        base_type: Box<ClassicalType>,
        dimensions: ArrayReferenceDimensions,
    },
    DurationType,
    StretchType,
    /// The types of OpenPulse, which only a calibration has.
    PortType,
    FrameType,
    WaveformType,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ArrayReferenceDimensions {
    /// `#dim = count`
    Count(Box<Expression>),
    Sizes(Vec<Expression>),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct ClassicalArgument {
    pub span: Span,
    #[serde(rename = "type")]
    pub classical_type: ClassicalType,
    pub name: Identifier,
    pub access: Option<AccessControl>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct QuantumArgument {
    pub span: Span,
    pub name: Identifier,
    pub size: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "node")]
pub struct ExternArgument {
    pub span: Span,
    #[serde(rename = "type")]
    pub classical_type: ClassicalType,
    pub access: Option<AccessControl>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SubroutineArgument {
    Classical(ClassicalArgument),
    Quantum(QuantumArgument),
}

/// An argument of a `defcal`: a parameter with its type, or a value it is defined for.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CalibrationArgument {
    Classical(ClassicalArgument),
    Quantum(QuantumArgument),
    Expression(Expression),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AccessControl {
    Readonly,
    Mutable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum IOKeyword {
    Input,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GateModifierName {
    Inv,
    Pow,
    Ctrl,
    Negctrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeUnit {
    /// The backend's time step.
    Dt,
    Ns,
    Us,
    Ms,
    S,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UnaryOperator {
    #[serde(rename = "~")]
    BitNot,
    #[serde(rename = "!")]
    Not,
    #[serde(rename = "-")]
    Negate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BinaryOperator {
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = "<")]
    Less,
    #[serde(rename = ">=")]
    GreaterEqual,
    #[serde(rename = "<=")]
    LessEqual,
    #[serde(rename = "==")]
    Equal,
    #[serde(rename = "!=")]
    NotEqual,
    #[serde(rename = "&&")]
    And,
    #[serde(rename = "||")]
    Or,
    #[serde(rename = "|")]
    BitOr,
    #[serde(rename = "^")]
    BitXor,
    #[serde(rename = "&")]
    BitAnd,
    #[serde(rename = "<<")]
    ShiftLeft,
    #[serde(rename = ">>")]
    ShiftRight,
    #[serde(rename = "+")]
    Add,
    #[serde(rename = "-")]
    Subtract,
    #[serde(rename = "*")]
    Multiply,
    #[serde(rename = "/")]
    Divide,
    #[serde(rename = "%")]
    Modulo,
    #[serde(rename = "**")]
    Power,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum AssignmentOperator {
    #[serde(rename = "=")]
    Assign,
    #[serde(rename = "+=")]
    Add,
    #[serde(rename = "-=")]
    Subtract,
    #[serde(rename = "*=")]
    Multiply,
    #[serde(rename = "/=")]
    Divide,
    #[serde(rename = "&=")]
    BitAnd,
    #[serde(rename = "|=")]
    BitOr,
    #[serde(rename = "^=")]
    BitXor,
    #[serde(rename = "<<=")]
    ShiftLeft,
    #[serde(rename = ">>=")]
    ShiftRight,
    #[serde(rename = "%=")]
    Modulo,
    #[serde(rename = "**=")]
    Power,
}

impl Serialize for Statement {
    /// A statement is written flat, as the reference has it: its kind's name and fields beside
    /// its span and annotations. A pragma has no annotations to write.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // `'a` says that these borrow from the statement rather than copy it.
        #[derive(Serialize)]
        struct Annotated<'a> {
            span: Span,
            annotations: &'a [Annotation],
            #[serde(flatten)]
            kind: &'a StatementKind,
        }
        #[derive(Serialize)]
        struct Bare<'a> {
            span: Span,
            #[serde(flatten)]
            kind: &'a StatementKind,
        }

        let (span, kind) = (self.span, &self.kind);
        if matches!(kind, StatementKind::Pragma { .. }) {
            return Bare { span, kind }.serialize(serializer);
        }
        Annotated {
            span,
            annotations: &self.annotations,
            kind,
        }
        .serialize(serializer)
    }
}

impl Operand {
    /// Where the operand is in the text.
    pub fn get_span(&self) -> Span {
        match self {
            Self::Identifier(identifier) => identifier.span,
            Self::IndexedIdentifier(indexed) => indexed.span,
        }
    }
}
