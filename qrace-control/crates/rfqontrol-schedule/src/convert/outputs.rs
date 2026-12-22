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

//! The `output` variables of a program, and what is worked out from what is measured: a
//! cluster computes nothing, so the host does, for each shot, from the bits of the shot.
//!
//! What a variable or a bit is, where it depends on what is measured, is a node: an
//! operation on earlier nodes, whose leaves are bits that are measured and values that are
//! known. The nodes of a shot are worked out in their order.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    AssignmentOperator, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression,
    ExpressionKind, Identifier, IndexedIdentifier, Operand, Span, UnaryOperator,
};
use serde::Serialize;

use super::bits::BitState;
use super::values::{self, Refusal, Type, Value};
use super::{Converter, get_error};

/// The most bits that are one whole number.
const MAX_BITS: usize = 63;
/// The most values the outputs of a run are, all repetitions together.
const MAX_VALUES: usize = 1 << 28;

/// How the `output` variables of a program are worked out from the bits a run of it
/// measures, from [`convert_to_schedule_with_outputs`](crate::convert_to_schedule_with_outputs).
#[derive(Debug, Clone, Default)]
pub struct Outputs {
    nodes: Vec<(Node, Span)>,
    outputs: Vec<Output>,
    /// How many acquisitions each repetition has of each label of a bit.
    acquisitions: BTreeMap<String, u32>,
}

/// The type an `output` is declared with, or the type of its elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputType {
    Bool,
    Int,
    Uint,
    Float,
    /// In radians.
    Angle,
    Bit,
}

/// What an `output` is in each repetition.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputResult {
    pub kind: OutputType,
    /// The width in bits that an `int` or a `uint` is declared with, if any.
    pub width: Option<u32>,
    /// Empty for one value; the size of a register of bits, or the dimensions of an array.
    pub shape: Vec<usize>,
    /// Repetition by repetition; within one, the elements in the order of their indexes,
    /// the last index changing first. Bit 0 of a register is first.
    pub values: OutputValues,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputValues {
    /// Of a `bool` and of bits.
    Bool(Vec<bool>),
    /// Of an `int` and a `uint`.
    Int(Vec<i64>),
    /// Of a `float` and an `angle`.
    Float(Vec<f64>),
}

#[derive(Debug, Clone)]
struct Output {
    name: String,
    kind: OutputType,
    width: Option<u32>,
    shape: Vec<usize>,
    /// The node of each element.
    elements: Vec<usize>,
}

#[derive(Debug, Clone)]
enum Node {
    Constant(Value),
    /// The acquisition of that number, from 0, of the label of a bit.
    Bit {
        label: String,
        index: u32,
    },
    /// Bits as a whole number, the first the lowest.
    Register(Vec<usize>),
    Unary(UnaryOperator, usize),
    Binary(BinaryOperator, usize, usize),
    Function(String, Vec<usize>),
    Cast(Type, usize),
    /// A cast to `bit`, or to `bit[width]`.
    ToBits(Option<u32>, usize),
    /// What a variable of the type is given.
    Typed(Type, usize),
    /// What one bit is given.
    Flag(usize),
    /// A bit of a whole number.
    BitOf(usize, u32),
    /// A whole number of the type with the bit at a place replaced.
    SetBit {
        kind: Type,
        number: usize,
        place: u32,
        flag: usize,
    },
    /// What cannot be worked out, with why.
    Refused(String),
}

/// What is worked out from what is measured while a program is converted.
#[derive(Clone, Default)]
pub(super) struct Computation {
    nodes: Vec<(Node, Span)>,
    /// A value of the type of each node, to refuse what has the wrong type before a run.
    samples: Vec<Value>,
    /// The node of each bit that is worked out, by its label.
    pub(super) bits: BTreeMap<String, usize>,
    acquisitions: BTreeMap<String, u32>,
    /// The `output` declarations, in their order.
    declared: Vec<Declared>,
}

#[derive(Clone)]
struct Declared {
    identifier: Identifier,
    kind: OutputType,
    width: Option<u32>,
}

impl Computation {
    /// Counts an acquisition of the label of a bit, and gives which of them it is.
    pub(super) fn count_acquisition(&mut self, label: &str) -> u32 {
        let count = self.acquisitions.entry(label.to_owned()).or_default();
        *count += 1;
        *count - 1
    }

    /// Adds a node, and refuses one whose operands have types it does not take.
    fn add(&mut self, node: Node, span: Span) -> Result<usize> {
        let sample = self
            .get_sample(&node)
            .map_err(|(kind, message)| get_error(kind, span, &message))?;
        self.nodes.push((node, span));
        self.samples.push(sample);
        Ok(self.nodes.len() - 1)
    }

    fn get_sample(&self, node: &Node) -> std::result::Result<Value, Refusal> {
        let get = |node: &usize| self.samples[*node];
        let invalid = |message: String| (ErrorKind::InvalidInput, message);
        // What is worked out stands for any value of its type: 1, which divides.
        let generalize = |value: Value| match value {
            Value::Integer(_) => Value::Integer(1),
            Value::Float(_) => Value::Float(1.0),
            Value::Duration(_) => Value::Duration(1.0),
            value => value,
        };
        Ok(generalize(match node {
            Node::Constant(value) => return Ok(*value),
            Node::Bit { .. } | Node::Flag(_) | Node::BitOf(..) => Value::Bit(false),
            Node::Register(_) | Node::SetBit { .. } | Node::Refused(_) => Value::Integer(1),
            Node::Unary(op, operand) => values::get_unary(*op, get(operand))?,
            Node::Binary(op, lhs, rhs) => values::get_binary(*op, get(lhs), get(rhs))?,
            Node::Function(name, arguments) => {
                let arguments: Vec<Value> = arguments.iter().map(get).collect();
                values::get_function(name, &arguments)?
            }
            Node::Cast(kind, operand) | Node::Typed(kind, operand) => {
                let is_cast = matches!(node, Node::Cast(..));
                let any = match kind {
                    Type::Int(_) => Type::Int(None),
                    Type::Uint(_) => Type::Uint(None),
                    kind => *kind,
                };
                values::get_typed(any, get(operand), is_cast)
                    .map_err(|fault| invalid(format!("the value that is given {fault}")))?
            }
            Node::ToBits(width, _) => match width {
                None => Value::Bit(false),
                Some(_) => Value::Integer(1),
            },
        }))
    }
}

impl Converter<'_> {
    /// The node of what an expression comes to, which may depend on what is measured. The
    /// subroutines it calls are done already.
    pub(super) fn defer(&mut self, expression: &Expression) -> Result<usize> {
        let span = expression.span;
        if self.get_measured(expression).is_none() {
            let value = self.variables.get_value(expression)?;
            return self.computation.add(Node::Constant(value), span);
        }
        if let Some(operand) = self.get_bits_operand(expression) {
            return self.defer_bits(span, &operand);
        }
        let node = match &expression.kind {
            ExpressionKind::Identifier { name } => match self.variables.get_computed(name) {
                Some(node) => return Ok(node),
                None => return Err(values::get_not_known(name, span)),
            },
            ExpressionKind::UnaryExpression { op, expression } => {
                // `~` of a register of bits turns over each of them.
                let bits = self.get_bits_operand(expression);
                if let (UnaryOperator::BitNot, Some(bits)) = (op, bits)
                    && self.registers.is_register(&bits)
                {
                    let flags = self.defer_each_bit(expression.span, &bits)?;
                    let flags = flags
                        .into_iter()
                        .map(|flag| self.computation.add(Node::Unary(*op, flag), span))
                        .collect::<Result<Vec<_>>>()?;
                    Node::Register(flags)
                } else {
                    Node::Unary(*op, self.defer(expression)?)
                }
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                Node::Binary(*op, self.defer(lhs)?, self.defer(rhs)?)
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => {
                let argument = self.defer(argument)?;
                if let ClassicalTypeKind::BitType { size } = &classical_type.kind {
                    Node::ToBits(self.variables.get_width(size.as_deref())?, argument)
                } else if let Some(kind) = self.variables.get_type(classical_type)? {
                    Node::Cast(kind, argument)
                } else {
                    let message =
                        "only a cast to float, angle, int, uint, bool or bit is evaluated";
                    return Err(get_error(ErrorKind::Unsupported, span, message));
                }
            }
            ExpressionKind::FunctionCall { name, arguments }
                if values::is_function(&name.name) && self.get_call(expression).is_none() =>
            {
                let arguments = arguments.iter().map(|argument| self.defer(argument));
                Node::Function(name.name.clone(), arguments.collect::<Result<_>>()?)
            }
            ExpressionKind::IndexExpression { collection, index } => {
                if let Some(node) = self.variables.get_computed_element(expression) {
                    return Ok(node);
                }
                let number = match &collection.kind {
                    ExpressionKind::Identifier { name } => self.variables.get_computed(name),
                    _ => None,
                };
                let Some(number) = number else {
                    return Err(get_not_deferred(span));
                };
                let place = self.get_bit_index(span, index)?;
                Node::BitOf(number, place)
            }
            _ => return Err(get_not_deferred(span)),
        };
        self.computation.add(node, span)
    }

    /// The place of a bit of a whole number that is worked out: a whole number that is not
    /// negative.
    fn get_bit_index(&self, span: Span, index: &rfqontrol_qasm::ast::IndexElement) -> Result<u32> {
        use rfqontrol_qasm::ast::{IndexElement, IndexItem};
        if let IndexElement::Items(items) = index
            && let [IndexItem::Expression(index)] = items.as_slice()
            && let Ok(place) = u32::try_from(self.variables.get_integer(index)?)
            && place < MAX_BITS as u32
        {
            return Ok(place);
        }
        let message = "a bit of a value that is worked out from what is measured has one \
                       index, from 0 to 62";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    /// The node of bits: one bit, or the whole number that a register of them is.
    fn defer_bits(&mut self, span: Span, operand: &Operand) -> Result<usize> {
        let is_register = self.registers.is_register(operand);
        let bits = self.defer_each_bit(span, operand)?;
        match bits.as_slice() {
            [bit] if !is_register => Ok(*bit),
            _ if bits.len() > MAX_BITS => {
                let message = format!("more than {MAX_BITS} bits are not one whole number");
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
            _ => self.computation.add(Node::Register(bits), span),
        }
    }

    fn defer_each_bit(&mut self, span: Span, operand: &Operand) -> Result<Vec<usize>> {
        let labels = self.registers.get_bits(operand, &self.variables)?;
        labels
            .iter()
            .map(|label| {
                let state = self.get_bit_state(label);
                if matches!(state, BitState::Unset) {
                    let message = format!("'{label}' has no value yet");
                    return Err(get_error(ErrorKind::InvalidInput, span, &message));
                }
                self.defer_state(span, label, state)
            })
            .collect()
    }

    /// The node of what a bit holds; a bit that holds nothing is 0.
    fn defer_state(&mut self, span: Span, label: &str, state: BitState) -> Result<usize> {
        let node = match state {
            BitState::Known(flag) => Node::Constant(Value::Bit(flag)),
            BitState::Unset => Node::Constant(Value::Bit(false)),
            BitState::Computed(node) => return Ok(node),
            BitState::Measured(measured) if measured.is_conditional => Node::Refused(format!(
                "'{label}' was measured into in an 'if' on what is measured: what it is then \
                 is not worked out yet"
            )),
            BitState::Measured(measured) => Node::Bit {
                label: measured.label,
                index: measured.index,
            },
        };
        self.computation.add(node, span)
    }

    /// What a value of a node gives to one bit, or to a register of `size` bits.
    pub(super) fn split_into_bits(
        &mut self,
        span: Span,
        node: usize,
        size: Option<usize>,
    ) -> Result<Vec<BitState>> {
        let Some(size) = size else {
            let flag = self.computation.add(Node::Flag(node), span)?;
            return Ok(vec![BitState::Computed(flag)]);
        };
        if size > MAX_BITS {
            let message = format!("a whole number given to more than {MAX_BITS} bits");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        let width = u32::try_from(size).ok();
        let number = self.computation.add(Node::ToBits(width, node), span)?;
        (0..size as u32)
            .map(|place| {
                let bit = self.computation.add(Node::BitOf(number, place), span)?;
                Ok(BitState::Computed(bit))
            })
            .collect()
    }

    /// `bits op= value;` where either is worked out from what is measured.
    pub(super) fn get_computed_states(
        &mut self,
        span: Span,
        target: &Operand,
        operator: BinaryOperator,
        value: &Expression,
    ) -> Result<Vec<BitState>> {
        let size = self.registers.is_register(target);
        let count = self.registers.get_bits(target, &self.variables)?.len();
        let current = self.defer_bits(span, target)?;
        let given = self.defer(value)?;
        let node = Node::Binary(operator, current, given);
        let node = self.computation.add(node, span)?;
        self.split_into_bits(span, node, size.then_some(count))
    }

    /// Declares a variable with a value that is worked out from what is measured.
    pub(super) fn add_computed_variable(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: &Expression,
    ) -> Result<()> {
        let Some(kind) = self.variables.get_type(classical_type)? else {
            return self.check_is_known(value, "a value from");
        };
        let node = self.defer(value)?;
        let node = self
            .computation
            .add(Node::Typed(kind, node), identifier.span)?;
        self.variables.add_computed(kind, identifier, node)
    }

    /// Gives a variable, or a bit of one, a value where either is worked out from what is
    /// measured; returns false where neither is.
    pub(super) fn add_computed_assignment(
        &mut self,
        span: Span,
        lvalue: &Operand,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<bool> {
        let (identifier, indexed) = match lvalue {
            Operand::Identifier(identifier) => (identifier, None),
            Operand::IndexedIdentifier(indexed) => (&indexed.name, Some(indexed)),
        };
        let name = &identifier.name;
        let is_call = self.get_call(rvalue).is_some();
        let current = self.variables.get_computed(name);
        let is_measured = !is_call && self.get_measured(rvalue).is_some();
        // A value that is given anew to a variable ends what it was.
        let is_kept = op != AssignmentOperator::Assign || indexed.is_some();
        if !is_measured && !(current.is_some() && is_kept) {
            return Ok(false);
        }
        let kind = self.variables.get_assignable_type(identifier)?;
        let given = if is_call {
            let given = self.get_given(rvalue)?;
            self.computation.add(Node::Constant(given), rvalue.span)?
        } else {
            self.defer(rvalue)?
        };
        let get_current = |converter: &mut Self| match converter.variables.get_state(name) {
            Some((_, Some(node))) => Ok(node),
            Some((Some(value), None)) => converter.computation.add(Node::Constant(value), span),
            _ => {
                let message = format!("'{name}' has no value yet");
                Err(get_error(ErrorKind::InvalidInput, span, &message))
            }
        };
        let operator = values::get_operator(op);
        let node = match indexed {
            None => match operator {
                None => given,
                Some(operator) => {
                    let current = get_current(self)?;
                    let node = Node::Binary(operator, current, given);
                    self.computation.add(node, span)?
                }
            },
            Some(indexed) => {
                let [index] = indexed.indices.as_slice() else {
                    return Err(get_not_deferred(span));
                };
                if !matches!(kind, Type::Int(_) | Type::Uint(_)) {
                    let message = format!("'{name}' has no bits to index");
                    return Err(get_error(ErrorKind::InvalidInput, span, &message));
                }
                let place = self.get_bit_index(span, index)?;
                let number = get_current(self)?;
                let flag = match operator {
                    None => given,
                    Some(operator) => {
                        let bit = self.computation.add(Node::BitOf(number, place), span)?;
                        let node = Node::Binary(operator, bit, given);
                        self.computation.add(node, span)?
                    }
                };
                let flag = self.computation.add(Node::Flag(flag), span)?;
                let node = Node::SetBit {
                    kind,
                    number,
                    place,
                    flag,
                };
                self.computation.add(node, span)?
            }
        };
        let node = self.computation.add(Node::Typed(kind, node), span)?;
        self.variables.set_computed(name, node);
        Ok(true)
    }

    /// Gives an element of an array a value that is worked out from what is measured.
    pub(super) fn add_computed_element(
        &mut self,
        span: Span,
        indexed: &IndexedIdentifier,
        op: AssignmentOperator,
        rvalue: &Expression,
    ) -> Result<()> {
        let name = &indexed.name.name;
        let (place, kind) = self.variables.get_element_place(indexed)?;
        let mut node = self.defer(rvalue)?;
        if let Some(operator) = values::get_operator(op) {
            let current = match self.variables.get_element_state(name, place) {
                (Some(value), _) => self.computation.add(Node::Constant(value), span)?,
                (None, Some(current)) => current,
                (None, None) => {
                    let message = format!("an element of '{name}' has no value yet");
                    return Err(get_error(ErrorKind::InvalidInput, span, &message));
                }
            };
            node = self
                .computation
                .add(Node::Binary(operator, current, node), span)?;
        }
        let node = self.computation.add(Node::Typed(kind, node), span)?;
        self.variables.set_computed_element(name, place, node);
        Ok(())
    }

    /// Declares `output <type> <identifier>;`, which is a variable, or bits.
    pub(super) fn add_output(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
    ) -> Result<()> {
        let span = classical_type.span;
        let element = match &classical_type.kind {
            ClassicalTypeKind::ArrayType { base_type, .. } => &base_type.kind,
            kind => kind,
        };
        let (kind, width) = match element {
            ClassicalTypeKind::BoolType => (OutputType::Bool, None),
            ClassicalTypeKind::IntType { size } => {
                (OutputType::Int, self.variables.get_width(size.as_deref())?)
            }
            ClassicalTypeKind::UintType { size } => {
                (OutputType::Uint, self.variables.get_width(size.as_deref())?)
            }
            ClassicalTypeKind::FloatType { .. } => (OutputType::Float, None),
            ClassicalTypeKind::AngleType { .. } => (OutputType::Angle, None),
            ClassicalTypeKind::BitType { .. } => (OutputType::Bit, None),
            _ => {
                let message = "an 'output' is bits, a bool, an int, a uint, a float, an \
                               angle or an array of these";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            }
        };
        if let ClassicalTypeKind::BitType { size } = &classical_type.kind {
            self.registers
                .add_bits(identifier, size.as_deref(), &self.variables)?;
            self.variables.add_bits(&identifier.name);
        } else {
            self.variables
                .add_variable(classical_type, identifier, None)?;
        }
        self.computation.declared.push(Declared {
            identifier: identifier.clone(),
            kind,
            width,
        });
        Ok(())
    }

    /// How the outputs are worked out, once the program was converted: each is what it is at
    /// the end of the program.
    pub(super) fn get_outputs(&mut self) -> Result<Outputs> {
        let declared = std::mem::take(&mut self.computation.declared);
        let mut outputs = Vec::with_capacity(declared.len());
        for Declared {
            identifier,
            kind,
            width,
        } in declared
        {
            let (name, span) = (&identifier.name, identifier.span);
            let no_value = || {
                let message = format!("the output '{name}' is given no value");
                get_error(ErrorKind::InvalidInput, span, &message)
            };
            let (shape, elements) = if kind == OutputType::Bit {
                let target = Operand::Identifier(identifier.clone());
                let labels = self.registers.get_bits(&target, &self.variables)?;
                let shape = match self.registers.is_register(&target) {
                    true => vec![labels.len()],
                    false => Vec::new(),
                };
                let elements = labels
                    .iter()
                    .map(|label| {
                        let state = self.get_bit_state(label);
                        self.defer_state(span, label, state)
                    })
                    .collect::<Result<Vec<_>>>()?;
                (shape, elements)
            } else {
                let shape = self.variables.get_dimensions(name);
                let states = match shape.is_empty() {
                    true => vec![self.variables.get_state(name).unwrap_or((None, None))],
                    false => (0..shape.iter().product())
                        .map(|place| self.variables.get_element_state(name, place))
                        .collect(),
                };
                let elements = states
                    .into_iter()
                    .map(|state| match state {
                        (Some(value), _) => self.computation.add(Node::Constant(value), span),
                        (None, Some(node)) => Ok(node),
                        (None, None) => Err(no_value()),
                    })
                    .collect::<Result<Vec<_>>>()?;
                (shape, elements)
            };
            outputs.push(Output {
                name: name.clone(),
                kind,
                width,
                shape,
                elements,
            });
        }
        // A program with no outputs needs none of what was worked out.
        if outputs.is_empty() {
            return Ok(Outputs::default());
        }
        Ok(Outputs {
            nodes: std::mem::take(&mut self.computation.nodes),
            outputs,
            acquisitions: std::mem::take(&mut self.computation.acquisitions),
        })
    }
}

fn get_not_deferred(span: Span) -> Error {
    let message = "this is not worked out from what is measured yet: operators, casts, the \
                   functions of the language, bits and elements are";
    get_error(ErrorKind::Unsupported, span, message)
}

impl Outputs {
    /// Whether the program has no `output`.
    pub fn is_empty(&self) -> bool {
        self.outputs.is_empty()
    }

    /// What each output is in each of `repetitions` shots, by its name.
    ///
    /// `get_bit(label, index, count, shot)` is what acquisition `index`, from 0, of the
    /// `count` that a shot has of the label came to in that shot. It is asked only for what
    /// an output depends on.
    ///
    /// Fails with what `get_bit` fails with, and with `InvalidInput` if a value cannot be
    /// worked out in a shot: a division by zero, or a value that does not fit its type.
    pub fn compute(
        &self,
        repetitions: u32,
        mut get_bit: impl FnMut(&str, u32, u32, u32) -> Result<bool>,
    ) -> Result<BTreeMap<String, OutputResult>> {
        let elements = self.outputs.iter().map(|output| output.elements.len());
        let count = (repetitions as usize).saturating_mul(elements.sum());
        if count > MAX_VALUES {
            let message = format!(
                "the outputs of {repetitions} repetitions are {count} values, more than \
                 {MAX_VALUES}"
            );
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        let is_used = self.get_used();
        let mut results: Vec<OutputResult> = self
            .outputs
            .iter()
            .map(|output| OutputResult {
                kind: output.kind,
                width: output.width,
                shape: output.shape.clone(),
                values: match output.kind {
                    OutputType::Bool | OutputType::Bit => OutputValues::Bool(Vec::new()),
                    OutputType::Int | OutputType::Uint => OutputValues::Int(Vec::new()),
                    OutputType::Float | OutputType::Angle => OutputValues::Float(Vec::new()),
                },
            })
            .collect();
        let mut values: Vec<Result<Value>> = Vec::with_capacity(self.nodes.len());
        for shot in 0..repetitions {
            values.clear();
            for ((node, span), is_used) in self.nodes.iter().zip(&is_used) {
                let value = match node {
                    _ if !is_used => Ok(Value::Bit(false)),
                    Node::Bit { label, index } => {
                        let count = self.acquisitions.get(label).copied().unwrap_or(0);
                        Ok(Value::Bit(get_bit(label, *index, count, shot)?))
                    }
                    node => evaluate(node, *span, &values),
                };
                values.push(value);
            }
            for (output, result) in self.outputs.iter().zip(&mut results) {
                for element in &output.elements {
                    let value = values[*element].clone().map_err(|error| {
                        let message = format!(
                            "the output '{}' in shot {shot}: {}",
                            output.name, error.message
                        );
                        match error.position {
                            Some(position) => Error::at(error.kind, position, message),
                            None => Error::new(error.kind, message),
                        }
                    })?;
                    push(&mut result.values, value);
                }
            }
        }
        let names = self.outputs.iter().map(|output| output.name.clone());
        Ok(names.zip(results).collect())
    }

    /// Which nodes an output depends on.
    fn get_used(&self) -> Vec<bool> {
        let mut is_used = vec![false; self.nodes.len()];
        for output in &self.outputs {
            for element in &output.elements {
                is_used[*element] = true;
            }
        }
        for index in (0..self.nodes.len()).rev() {
            if !is_used[index] {
                continue;
            }
            let mut mark = |node: &usize| is_used[*node] = true;
            match &self.nodes[index].0 {
                Node::Constant(_) | Node::Bit { .. } | Node::Refused(_) => {}
                Node::Register(nodes) | Node::Function(_, nodes) => nodes.iter().for_each(mark),
                Node::Unary(_, node)
                | Node::Cast(_, node)
                | Node::ToBits(_, node)
                | Node::Typed(_, node)
                | Node::Flag(node)
                | Node::BitOf(node, _) => mark(node),
                Node::Binary(_, lhs, rhs) => {
                    mark(lhs);
                    mark(rhs);
                }
                Node::SetBit { number, flag, .. } => {
                    mark(number);
                    mark(flag);
                }
            }
        }
        is_used
    }
}

fn push(values: &mut OutputValues, value: Value) {
    match (values, value) {
        (OutputValues::Bool(values), Value::Bool(flag) | Value::Bit(flag)) => values.push(flag),
        (OutputValues::Int(values), Value::Integer(number)) => values.push(number),
        (OutputValues::Float(values), Value::Float(number)) => values.push(number),
        // Each element is given as the type of the output is.
        (_, value) => unreachable!("an output holds {}", values::get_kind_name(value)),
    }
}

/// What a node that is not a measured bit comes to, from the values of the earlier ones.
fn evaluate(node: &Node, span: Span, values: &[Result<Value>]) -> Result<Value> {
    let get = |node: &usize| values[*node].clone();
    let refuse = |(kind, message): Refusal| get_error(kind, span, &message);
    let invalid = |message: String| get_error(ErrorKind::InvalidInput, span, &message);
    let get_flag = |value: Value| {
        value
            .get_flag()
            .ok_or_else(|| invalid("'&&' and '||' take true or false".to_owned()))
    };
    let get_number = |node: &usize| match get(node)? {
        Value::Integer(number) => Ok(number),
        value => Err(invalid(format!(
            "expected a whole number, found {}",
            values::get_kind_name(value)
        ))),
    };
    let get_bit = |node: &usize| {
        values::get_bit(get(node)?).map_err(|fault| invalid(format!("what a bit is given {fault}")))
    };
    let typed = |kind: Type, value: Value, is_cast: bool| {
        values::get_typed(kind, value, is_cast)
            .map_err(|fault| invalid(format!("the value that is given {fault}")))
    };
    let value = match node {
        Node::Constant(value) => *value,
        Node::Bit { .. } => unreachable!("a measured bit is read from the results"),
        Node::Register(bits) => {
            let mut number = 0_i64;
            for bit in bits.iter().rev() {
                number = (number << 1) | i64::from(get_bit(bit)?);
            }
            Value::Integer(number)
        }
        Node::Unary(op, operand) => values::get_unary(*op, get(operand)?).map_err(refuse)?,
        // As in C: the right side is not looked at when the left one decides.
        Node::Binary(op @ (BinaryOperator::And | BinaryOperator::Or), lhs, rhs) => {
            let is_and = *op == BinaryOperator::And;
            let decided = get_flag(get(lhs)?)? != is_and;
            Value::Bool(if decided {
                !is_and
            } else {
                get_flag(get(rhs)?)?
            })
        }
        Node::Binary(op, lhs, rhs) => {
            values::get_binary(*op, get(lhs)?, get(rhs)?).map_err(refuse)?
        }
        Node::Function(name, arguments) => {
            let arguments = arguments.iter().map(get).collect::<Result<Vec<_>>>()?;
            values::get_function(name, &arguments).map_err(refuse)?
        }
        Node::Cast(kind, operand) => typed(*kind, get(operand)?, true)?,
        Node::Typed(kind, operand) => typed(*kind, get(operand)?, false)?,
        Node::ToBits(None, operand) => Value::Bit(get_bit(operand)?),
        Node::ToBits(Some(width), operand) => typed(Type::Uint(Some(*width)), get(operand)?, true)?,
        Node::Flag(operand) => Value::Bit(get_bit(operand)?),
        Node::BitOf(number, place) => Value::Bit((get_number(number)? >> place) & 1 == 1),
        Node::SetBit {
            kind,
            number,
            place,
            flag,
        } => {
            let width = match kind {
                Type::Int(width) | Type::Uint(width) => width.unwrap_or(64),
                _ => 64,
            };
            if *place >= width {
                return Err(invalid(format!("there is no bit {place} of {width}")));
            }
            let mut bits = get_number(number)?.cast_unsigned() & !(1_u64 << place);
            bits |= u64::from(get_bit(flag)?) << place;
            // The highest bit of an int is its sign.
            if matches!(kind, Type::Int(_)) && width < 64 && bits >> (width - 1) & 1 == 1 {
                bits |= u64::MAX << width;
            }
            Value::Integer(bits.cast_signed())
        }
        Node::Refused(message) => {
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
    };
    match value {
        Value::Float(number) if !number.is_finite() => {
            Err(invalid("the value is not a finite number".to_owned()))
        }
        value => Ok(value),
    }
}
