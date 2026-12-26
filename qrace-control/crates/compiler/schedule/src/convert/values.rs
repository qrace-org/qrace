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

//! The values of a program: what its constants and variables are, and what an expression of
//! them comes to.

mod arrays;
mod evaluate;
mod operators;

use std::collections::BTreeMap;

use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    AssignmentOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    IndexElement, IndexItem, IndexedIdentifier, Span,
};

use self::evaluate::{get_built_in, get_input_value};
use super::get_error;
use super::options::Input;
use super::timing::Linear;
pub(crate) use arrays::Array;
pub(super) use operators::{
    get_binary, get_function, get_kind_name, get_operator, get_typed, get_unary,
};
pub(crate) use operators::{get_bit, is_function};
use operators::{get_real, get_type_name};

/// The most bits a whole number has.
const MAX_WIDTH: u32 = 64;
/// The functions of OpenPulse that read what a frame is at.
pub(crate) const FRAME_READS: &[&str] = &["get_phase", "get_frequency", "get_scale"];
/// 2^63: a float below it, and not below its negative, is in the range of an i64.
const WHOLE_LIMIT: f64 = 9_223_372_036_854_775_808.0;
/// The types a constant or a variable has.
const TYPES: &str = "a float, an angle, an int, a uint, a bool or a duration";
/// What a phase that is read as the schedule is compiled can be used in.
const PHASE_USES: &str = "it is what 'shift_phase' and 'set_phase' take, added to and \
                          multiplied by known numbers, and a 'float' or an 'angle' declared \
                          from it for them";

/// What an expression comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    Integer(i64),
    Float(f64),
    /// In seconds.
    Duration(f64),
    Bool(bool),
    /// A bit, which is read as true or false and as the number 0 or 1.
    Bit(bool),
}

/// A phase that has in it what is read as the schedule is compiled: `radians`, and each
/// reading times its factor.
#[derive(Debug, Clone, Default)]
pub(crate) struct PhaseSum {
    pub(crate) radians: f64,
    pub(crate) readings: BTreeMap<String, f64>,
}

impl PhaseSum {
    /// This phase with `factor` times another added to it.
    pub(crate) fn add(mut self, other: &Self, factor: f64) -> Self {
        self.radians += factor * other.radians;
        for (reading, times) in &other.readings {
            *self.readings.entry(reading.clone()).or_default() += factor * times;
        }
        self
    }

    /// This phase times `factor`.
    pub(crate) fn get_scaled(&self, factor: f64) -> Self {
        Self::default().add(self, factor)
    }
}

impl Value {
    /// What a condition on the value comes to: a bit that is 1 holds, as `true` does.
    pub(crate) fn get_flag(self) -> Option<bool> {
        match self {
            Self::Bool(flag) | Self::Bit(flag) => Some(flag),
            _ => None,
        }
    }
}

/// The type a constant or a variable is declared with. A whole number has its width in bits,
/// if it was given one; a `float` and an `angle` are both a float of 64 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Type {
    Int(Option<u32>),
    Uint(Option<u32>),
    Float,
    Duration,
    Bool,
}

/// What is known of a constant or a variable.
#[derive(Debug, Clone, Copy)]
struct Variable {
    kind: Type,
    /// None until the variable is given a value.
    value: Option<Value>,
    /// The node of the value of one that is worked out from what is measured, which has no
    /// `value` then.
    computed: Option<usize>,
    is_constant: bool,
    /// Whether a `cal` declared it: a calibration sees it, where it sees no other variable.
    is_of_calibration: bool,
}

/// The constants and variables a program has declared, by name. A block has its own, which
/// hide those of the same name outside it and end with it.
#[derive(Clone, Debug)]
pub(crate) struct Variables {
    /// The innermost block last; the first is the program.
    scopes: Vec<BTreeMap<String, Variable>>,
    /// The durations with a stretch in them of each of the scopes.
    stretchy: Vec<BTreeMap<String, Linear>>,
    /// The variables of each of the scopes that have a phase which is read later.
    phases: Vec<BTreeMap<String, PhaseSum>>,
    /// The reading of each `get_phase` that is read later, by where the call is.
    readings: Vec<(Span, String)>,
    /// The arrays of each of the scopes.
    arrays: Vec<BTreeMap<String, Array>>,
    /// The names that are declared and not seen here: a gate definition, a calibration and a
    /// subroutine see only the constants of the program.
    hidden: Vec<String>,
    /// The names of the subroutines of the program.
    subroutines: Vec<String>,
    /// The names of the bits of the program, whose values are not known here.
    bits: Vec<String>,
    /// Whether only constants are seen, as in a `cal`.
    sees_only_constants: bool,
    /// What the calls of subroutines in the expression that is worked out returned, by where
    /// each call is.
    results: Vec<(Span, Value)>,
    /// How long `1dt` is, in seconds, if the program was given it.
    time_step: Option<f64>,
}

impl Default for Variables {
    fn default() -> Self {
        Self {
            scopes: vec![BTreeMap::new()],
            stretchy: vec![BTreeMap::new()],
            phases: vec![BTreeMap::new()],
            readings: Vec::new(),
            arrays: vec![BTreeMap::new()],
            hidden: Vec::new(),
            subroutines: Vec::new(),
            bits: Vec::new(),
            sees_only_constants: false,
            results: Vec::new(),
            time_step: None,
        }
    }
}

impl Variables {
    /// Whether the block that is open, or the program if none is, declared the name.
    pub(crate) fn has(&self, name: &str) -> bool {
        let is_variable = self
            .scopes
            .last()
            .is_some_and(|scope| scope.contains_key(name));
        let is_stretchy = self
            .stretchy
            .last()
            .is_some_and(|scope| scope.contains_key(name));
        let is_phase = self
            .phases
            .last()
            .is_some_and(|scope| scope.contains_key(name));
        let is_array = self
            .arrays
            .last()
            .is_some_and(|scope| scope.contains_key(name));
        is_variable || is_stretchy || is_phase || is_array
    }

    /// Whether a block is open.
    pub(crate) fn is_in_block(&self) -> bool {
        self.scopes.len() > 1
    }

    /// Begins a block, whose names end with it.
    pub(crate) fn open_block(&mut self) {
        self.scopes.push(BTreeMap::new());
        self.arrays.push(BTreeMap::new());
        self.stretchy.push(BTreeMap::new());
        self.phases.push(BTreeMap::new());
    }

    /// Ends the block that is open, if one is.
    pub(crate) fn close_block(&mut self) {
        if self.is_in_block() {
            self.scopes.pop();
            self.arrays.pop();
            self.stretchy.pop();
            self.phases.pop();
        }
    }

    /// Declares a duration with a stretch in it, which is checked to be new already.
    pub(crate) fn add_stretchy(&mut self, name: &str, length: Linear) {
        if let Some(scope) = self.stretchy.last_mut() {
            scope.insert(name.to_owned(), length);
        }
    }

    /// The duration with a stretch in it that a name is of here, if it is of one.
    pub(crate) fn get_stretchy(&self, name: &str) -> Option<&Linear> {
        for (stretchy, variables) in self.stretchy.iter().zip(&self.scopes).rev() {
            if let Some(length) = stretchy.get(name) {
                return Some(length);
            }
            if variables.contains_key(name) {
                return None;
            }
        }
        None
    }

    /// Whether a name is of a duration with a stretch in it.
    pub(crate) fn has_stretchy(&self, name: &str) -> bool {
        self.get_stretchy(name).is_some()
    }

    /// Declares a variable of a phase that is read later, which is checked to be new
    /// already.
    pub(crate) fn add_phase_variable(&mut self, name: &str, sum: PhaseSum) {
        if let Some(scope) = self.phases.last_mut() {
            scope.insert(name.to_owned(), sum);
        }
    }

    /// The phase that is read later that a name is of here, if it is of one.
    pub(crate) fn get_phase_variable(&self, name: &str) -> Option<&PhaseSum> {
        for (phases, variables) in self.phases.iter().zip(&self.scopes).rev() {
            if let Some(sum) = phases.get(name) {
                return Some(sum);
            }
            if variables.contains_key(name) {
                return None;
            }
        }
        None
    }

    /// Whether a name is of a phase that is read later.
    pub(crate) fn has_phase(&self, name: &str) -> bool {
        self.get_phase_variable(name).is_some()
    }

    /// Keeps that the `get_phase` at `span` is read later, under `reading`.
    pub(crate) fn set_reading(&mut self, span: Span, reading: String) {
        self.clear_result(span);
        self.readings.push((span, reading));
    }

    /// The reading that the `get_phase` at `span` is read under, if it is read later.
    pub(crate) fn get_reading(&self, span: Span) -> Option<&str> {
        let reading = self.readings.iter().find(|(read, _)| *read == span);
        reading.map(|(_, name)| name.as_str())
    }

    /// Whether an expression has in it a phase that is read later.
    pub(crate) fn mentions_phase(&self, expression: &Expression) -> bool {
        match &expression.kind {
            ExpressionKind::Identifier { name } => self.has_phase(name),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => {
                self.mentions_phase(lhs) || self.mentions_phase(rhs)
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.mentions_phase(expression),
            ExpressionKind::Cast { argument, .. } => self.mentions_phase(argument),
            ExpressionKind::FunctionCall { arguments, .. } => {
                self.get_reading(expression.span).is_some()
                    || arguments
                        .iter()
                        .any(|argument| self.mentions_phase(argument))
            }
            _ => false,
        }
    }

    /// Declares `const <type> <identifier> = <value>;`.
    pub(crate) fn add_constant(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: &Expression,
    ) -> Result<()> {
        let what = "constant";
        let kind = self.get_declared_type(classical_type, identifier, what)?;
        let value = self.get_value(value)?;
        self.add(kind, identifier, Some(value), what, true)
    }

    /// Declares `<type> <identifier>;` or `<type> <identifier> = <value>;`.
    pub(crate) fn add_variable(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Expression>,
    ) -> Result<()> {
        if let ClassicalTypeKind::ArrayType {
            base_type,
            dimensions,
        } = &classical_type.kind
        {
            return self.add_array(base_type, dimensions, identifier, value);
        }
        let what = "variable";
        let kind = self.get_declared_type(classical_type, identifier, what)?;
        let value = match value {
            Some(value) => Some(self.get_value(value)?),
            None => None,
        };
        self.add(kind, identifier, value, what, false)
    }

    /// Declares the variable of a loop, which is a constant each time the body is run.
    pub(crate) fn add_loop_value(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Value,
    ) -> Result<()> {
        self.add_given(classical_type, identifier, value, "loop variable", true)
    }

    /// Declares a constant or a variable with a value that is worked out already. `what` is
    /// what it is called in an error: "variable", "argument" and the like.
    pub(crate) fn add_given(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Value,
        what: &str,
        is_constant: bool,
    ) -> Result<()> {
        let kind = self.get_declared_type(classical_type, identifier, what)?;
        self.add(kind, identifier, Some(value), what, is_constant)
    }

    /// Declares `input <type> <identifier>;` with the value it was given, as a constant. A
    /// duration is given as a number of seconds.
    pub(crate) fn add_input(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        input: &Input,
    ) -> Result<()> {
        let what = "input";
        let kind = self.get_declared_type(classical_type, identifier, what)?;
        let value = get_input_value(kind, identifier, input)?;
        self.add(kind, identifier, Some(value), what, true)
    }

    /// Sets how long `1dt` is, in seconds.
    pub(crate) fn set_time_step(&mut self, time_step: Option<f64>) {
        self.time_step = time_step;
    }

    /// Keeps what the call of a subroutine at `span` returned, for the expression it is in.
    pub(crate) fn set_result(&mut self, span: Span, value: Value) {
        self.results.retain(|(called, _)| *called != span);
        self.results.push((span, value));
    }

    /// Forgets what was kept for the expression at `span`.
    pub(crate) fn clear_result(&mut self, span: Span) {
        self.results.retain(|(called, _)| *called != span);
        self.readings.retain(|(read, _)| *read != span);
    }

    /// What was kept for the expression at `span`: what a call returned, or what bits are.
    fn get_result(&self, span: Span) -> Option<Value> {
        let result = self.results.iter().find(|(called, _)| *called == span);
        result.map(|(_, value)| *value)
    }

    /// Notes the name of bits, for the error of a value that is worked out of them.
    pub(crate) fn add_bits(&mut self, name: &str) {
        self.bits.push(name.to_owned());
    }

    /// Hides the variables, or shows them again: a `cal` sees only constants. Returns what
    /// was set before.
    pub(crate) fn set_sees_only_constants(&mut self, sees_only_constants: bool) -> bool {
        std::mem::replace(&mut self.sees_only_constants, sees_only_constants)
    }

    /// Refuses a name that the language has a constant of: it would never be read.
    pub(crate) fn check_name(identifier: &Identifier) -> Result<()> {
        if get_built_in(&identifier.name).is_none() {
            return Ok(());
        }
        let message = format!(
            "'{}' is a constant of the language, and nothing else is given its name",
            identifier.name
        );
        Err(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ))
    }

    /// Notes the name of a subroutine, for the error of a call that is not converted.
    pub(crate) fn add_subroutine(&mut self, name: &str) {
        self.subroutines.push(name.to_owned());
    }

    /// A value as a type, such as what a subroutine returns as the type it says it returns.
    /// `what` is what the value is called in an error.
    pub(crate) fn get_as(
        &self,
        classical_type: &ClassicalType,
        value: Value,
        span: Span,
        what: &str,
    ) -> Result<Value> {
        let Some(kind) = self.get_type(classical_type)? else {
            let message = format!("{what} is not {TYPES}");
            return Err(get_error(
                ErrorKind::Unsupported,
                classical_type.span,
                &message,
            ));
        };
        get_typed(kind, value, false).map_err(|fault| {
            let message = format!("{what} {fault}");
            get_error(ErrorKind::InvalidInput, span, &message)
        })
    }

    /// The type of a declaration of `what`: "constant", "variable" or "loop variable".
    fn get_declared_type(
        &self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        what: &str,
    ) -> Result<Type> {
        self.get_type(classical_type)?.ok_or_else(|| {
            let message = format!("the {what} '{}' is not {TYPES}", identifier.name);
            get_error(ErrorKind::Unsupported, classical_type.span, &message)
        })
    }

    /// Adds a constant or a variable to the innermost scope.
    fn add(
        &mut self,
        kind: Type,
        identifier: &Identifier,
        value: Option<Value>,
        what: &str,
        is_constant: bool,
    ) -> Result<()> {
        let name = &identifier.name;
        Self::check_name(identifier)?;
        let value = match value {
            Some(value) => Some(get_declared_value(kind, identifier, value, what)?),
            None => None,
        };
        let variable = Variable {
            kind,
            value,
            computed: None,
            is_constant,
            is_of_calibration: self.sees_only_constants,
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.clone(), variable);
        }
        Ok(())
    }

    /// Gives a variable a value: `name = value;`, or `name += value;` and the like, which is
    /// the operator on what the variable is and the value.
    pub(crate) fn assign(
        &mut self,
        span: Span,
        identifier: &Identifier,
        op: AssignmentOperator,
        value: &Expression,
    ) -> Result<()> {
        self.get_assignable(identifier)?;
        let value = self.get_value(value)?;
        self.assign_value(span, identifier, op, value)
    }

    /// Gives a variable a value that is worked out already.
    pub(crate) fn assign_value(
        &mut self,
        span: Span,
        identifier: &Identifier,
        op: AssignmentOperator,
        value: Value,
    ) -> Result<()> {
        let name = &identifier.name;
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, identifier.span, message);
        let variable = self.get_assignable(identifier)?;
        let value = match get_operator(op) {
            None => value,
            Some(operator) => {
                let Some(current) = variable.value else {
                    return Err(invalid(&format!("'{name}' has no value yet")));
                };
                get_binary(operator, current, value)
                    .map_err(|(kind, message)| get_error(kind, span, &message))?
            }
        };
        let value = get_typed(variable.kind, value, false).map_err(|fault| {
            let message = format!("the value that '{name}' is given {fault}");
            invalid(&message)
        })?;
        if let Some(variable) = self.get_innermost_mut(name) {
            variable.value = Some(value);
            variable.computed = None;
        }
        Ok(())
    }

    /// Declares a variable whose value is worked out from what is measured, at `node`.
    pub(super) fn add_computed(
        &mut self,
        kind: Type,
        identifier: &Identifier,
        node: usize,
    ) -> Result<()> {
        self.add(kind, identifier, None, "variable", false)?;
        self.set_computed(&identifier.name, node);
        Ok(())
    }

    /// Gives a variable a value that is worked out from what is measured, at `node`.
    pub(super) fn set_computed(&mut self, name: &str, node: usize) {
        if let Some(variable) = self.get_innermost_mut(name) {
            variable.value = None;
            variable.computed = Some(node);
        }
    }

    /// The node of a variable whose value is worked out from what is measured.
    pub(super) fn get_computed(&self, name: &str) -> Option<usize> {
        self.get_seen(name).and_then(|variable| variable.computed)
    }

    /// The type of a variable that may be given a value.
    pub(super) fn get_assignable_type(&self, identifier: &Identifier) -> Result<Type> {
        self.get_assignable(identifier)
            .map(|variable| variable.kind)
    }

    /// The type and the value of a variable, or the node of one that is worked out from
    /// what is measured.
    pub(super) fn get_state(&self, name: &str) -> Option<(Option<Value>, Option<usize>)> {
        let variable = self.get_seen(name)?;
        Some((variable.value, variable.computed))
    }

    /// The variable of a name, which is not a constant.
    fn get_assignable(&self, identifier: &Identifier) -> Result<Variable> {
        let name = &identifier.name;
        let Some(variable) = self.get_seen(name) else {
            return Err(self.get_unknown(name, identifier.span));
        };
        if variable.is_constant {
            let message = format!("'{name}' is a constant, and is given no other value");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        Ok(variable)
    }

    /// Whether a condition holds.
    pub(crate) fn get_condition(&self, expression: &Expression) -> Result<bool> {
        let value = self.get_value(expression)?;
        value.get_flag().ok_or_else(|| {
            let message = "a condition is true or false; a number is compared, as in 'n != 0'";
            get_error(ErrorKind::InvalidInput, expression.span, message)
        })
    }

    /// The type a declaration or a cast names; none for one that is not evaluated.
    pub(super) fn get_type(&self, classical_type: &ClassicalType) -> Result<Option<Type>> {
        Ok(Some(match &classical_type.kind {
            ClassicalTypeKind::IntType { size } => Type::Int(self.get_width(size.as_deref())?),
            ClassicalTypeKind::UintType { size } => Type::Uint(self.get_width(size.as_deref())?),
            ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. } => {
                Type::Float
            }
            ClassicalTypeKind::DurationType => Type::Duration,
            ClassicalTypeKind::BoolType => Type::Bool,
            _ => return Ok(None),
        }))
    }

    /// The width in bits that an `int` or a `uint` is given, if any.
    pub(super) fn get_width(&self, size: Option<&Expression>) -> Result<Option<u32>> {
        let Some(size) = size else {
            return Ok(None);
        };
        match u32::try_from(self.get_integer(size)?) {
            Ok(width) if (1..=MAX_WIDTH).contains(&width) => Ok(Some(width)),
            _ => {
                let message = format!("a whole number has 1 to {MAX_WIDTH} bits");
                Err(get_error(ErrorKind::InvalidInput, size.span, &message))
            }
        }
    }

    /// A value as `bit`, or as `bit[size]`, which is a whole number of that many bits.
    fn get_as_bits(&self, span: Span, size: Option<&Expression>, value: Value) -> Result<Value> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(size) = size else {
            return get_cast_bit(span, value);
        };
        let width = self.get_width(Some(size))?;
        get_typed(Type::Uint(width), value, true).map_err(|fault| {
            let message = format!("the value that is cast {fault}");
            invalid(&message)
        })
    }

    /// The variable that is a whole number that `name[index]` is a bit of, with the number
    /// of the bit, if the expression is one.
    fn get_bit_place(
        &self,
        name: &str,
        span: Span,
        indexes: &[&IndexElement],
    ) -> Result<Option<(Variable, u32)>> {
        let Some(variable) = self.get_seen(name) else {
            return Ok(None);
        };
        let width = match variable.kind {
            Type::Int(width) | Type::Uint(width) => width.unwrap_or(MAX_WIDTH),
            _ => return Ok(None),
        };
        let index = get_single_index(name, span, indexes)?;
        let number = self.get_integer(index)?;
        // A negative index counts from the end.
        let place = if number < 0 {
            number + i64::from(width)
        } else {
            number
        };
        match u32::try_from(place).ok().filter(|place| *place < width) {
            Some(place) => Ok(Some((variable, place))),
            None => {
                let message = format!("'{name}' has {width} bits, and no bit {number}");
                Err(get_error(ErrorKind::InvalidInput, index.span, &message))
            }
        }
    }

    /// The value of `name[index]`, if the name is of a whole number: bit 0 is the lowest.
    fn get_bit_of_variable(&self, expression: &Expression) -> Result<Option<Value>> {
        let Some(((name, _), indexes)) = arrays::get_indexed(expression) else {
            return Ok(None);
        };
        let Some((variable, place)) = self.get_bit_place(name, expression.span, &indexes)? else {
            return Ok(None);
        };
        if variable.computed.is_some() {
            return Err(get_not_known(name, expression.span));
        }
        let Some(Value::Integer(number)) = variable.value else {
            let message = format!("'{name}' has no value yet");
            return Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                &message,
            ));
        };
        Ok(Some(Value::Bit((number >> place) & 1 == 1)))
    }

    /// Gives a bit of a variable that is a whole number a value: `name[index] = value;`, or
    /// with an operator.
    pub(crate) fn assign_bit(
        &mut self,
        span: Span,
        target: &IndexedIdentifier,
        op: AssignmentOperator,
        value: Value,
    ) -> Result<()> {
        let identifier = &target.name;
        let name = &identifier.name;
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let assignable = self.get_assignable(identifier)?;
        let indexes: Vec<&IndexElement> = target.indices.iter().collect();
        let Some((variable, place)) = self.get_bit_place(name, target.span, &indexes)? else {
            let message = format!(
                "'{name}' is {}, which has no bits to index",
                get_type_name(assignable.kind)
            );
            return Err(invalid(&message));
        };
        let Some(Value::Integer(number)) = variable.value else {
            return Err(invalid(&format!("'{name}' has no value yet")));
        };
        let current = Value::Bit((number >> place) & 1 == 1);
        let value = match get_operator(op) {
            None => value,
            Some(operator) => get_binary(operator, current, value)
                .map_err(|(kind, message)| get_error(kind, span, &message))?,
        };
        let flag = get_bit(value).map_err(|fault| {
            let message = format!("the value that a bit of '{name}' is given {fault}");
            invalid(&message)
        })?;
        let number = Value::Integer(with_bit(number, place, flag, variable.kind));
        let number = get_typed(variable.kind, number, false).map_err(|fault| {
            let message = format!("the value that '{name}' is given {fault}");
            invalid(&message)
        })?;
        if let Some(variable) = self.get_innermost_mut(name) {
            variable.value = Some(number);
        }
        Ok(())
    }

    /// The innermost constant or variable of a name.
    fn get(&self, name: &str) -> Option<Variable> {
        let scopes = self.scopes.iter().zip(&self.arrays).rev();
        for (scope, arrays) in scopes {
            if let Some(variable) = scope.get(name) {
                return Some(*variable);
            }
            // An array of a block hides a variable of the name outside it.
            if arrays.contains_key(name) {
                return None;
            }
        }
        None
    }

    /// The innermost constant or variable of a name, to be changed.
    fn get_innermost_mut(&mut self, name: &str) -> Option<&mut Variable> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                return Some(variable);
            }
        }
        None
    }

    /// The constant or the variable of a name, if it is seen here: a `cal` sees constants
    /// and what a `cal` declared.
    fn get_seen(&self, name: &str) -> Option<Variable> {
        let variable = self.get(name)?;
        let is_seen = if self.sees_only_constants {
            variable.is_constant || variable.is_of_calibration
        } else {
            !variable.is_of_calibration
        };
        is_seen.then_some(variable)
    }

    /// The error for a name that is no constant or variable here.
    fn get_unknown(&self, name: &str, span: Span) -> Error {
        if self.has_phase(name) {
            let message = format!(
                "'{name}' has a phase that is read when the schedule is compiled: {PHASE_USES}"
            );
            return get_error(ErrorKind::Unsupported, span, &message);
        }
        if self.has_stretchy(name) {
            let message = format!(
                "'{name}' has a stretch in it: only a 'delay' takes it, added to and \
                 multiplied by known numbers"
            );
            return get_error(ErrorKind::Unsupported, span, &message);
        }
        let is_hidden =
            self.hidden.iter().any(|hidden| hidden == name) || self.is_array_hidden(name);
        if !is_hidden && self.get(name).is_none() && self.bits.iter().any(|bits| bits == name) {
            return get_not_known(name, span);
        }
        if !is_hidden && self.has_array(name) {
            let message = format!("'{name}' is an array; an element of it is '{name}[0]'");
            return get_error(ErrorKind::InvalidInput, span, &message);
        }
        self.get_undeclared(name, span, is_hidden)
    }

    /// The error for a name that nothing here is declared under: one that is declared
    /// somewhere this cannot see, or one that is not declared.
    fn get_undeclared(&self, name: &str, span: Span, is_hidden: bool) -> Error {
        let of_calibration = self.get(name).filter(|seen| seen.is_of_calibration);
        let is_of_calibration = (of_calibration.is_some() && !self.sees_only_constants)
            || self.is_array_of_calibration(name);
        let message = if is_of_calibration {
            format!("'{name}' is declared in a 'cal', and is seen in a calibration alone")
        } else if is_hidden || self.get(name).is_some() {
            format!(
                "'{name}' is not seen here: a gate definition, a calibration and a subroutine \
                 see only the constants of the program"
            )
        } else {
            let message = format!("'{name}' is not a constant or a variable");
            let detail = Detail::UnknownValue {
                function: None,
                is_duration: false,
                name: name.to_owned(),
                gate: None,
            };
            return get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail);
        };
        get_error(ErrorKind::InvalidInput, span, &message)
    }
}

/// A number that is not a duration, true or false.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Number {
    Integer(i64),
    Float(f64),
}

impl Number {
    /// The number as a float.
    pub(crate) fn get_real(self) -> f64 {
        match self {
            Self::Integer(number) => number as f64,
            Self::Float(number) => number,
        }
    }
}

/// Why a value could not be worked out: the kind of the error and its message, for the caller
/// to say where.
pub(super) type Refusal = (ErrorKind, String);

/// The error for a value that is worked out from what is measured, where it has to be known.
pub(super) fn get_not_known(name: &str, span: Span) -> Error {
    let message = format!(
        "a value from '{name}' is not converted yet: what is measured is not known before the \
         program is run"
    );
    let detail = Detail::MeasuredValue {
        name: name.to_owned(),
        gate: None,
    };
    get_error(ErrorKind::Unsupported, span, &message).with_detail(detail)
}

/// The value a declaration of `what` is given, as the type it is declared with.
fn get_declared_value(
    kind: Type,
    identifier: &Identifier,
    value: Value,
    what: &str,
) -> Result<Value> {
    get_typed(kind, value, false).map_err(|fault| {
        let message = format!("the value of the {what} '{}' {fault}", identifier.name);
        get_error(ErrorKind::InvalidInput, identifier.span, &message)
    })
}

/// A value that is cast to `bit`.
fn get_cast_bit(span: Span, value: Value) -> Result<Value> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    match value {
        Value::Bool(flag) | Value::Bit(flag) => Ok(Value::Bit(flag)),
        Value::Integer(number @ 0..=1) => Ok(Value::Bit(number == 1)),
        Value::Integer(number) => Err(invalid(&format!("a bit is 0 or 1, and never {number}"))),
        _ => {
            let message = format!(
                "the value that is cast is {}, not a bit",
                get_kind_name(value)
            );
            Err(invalid(&message))
        }
    }
}

/// The one index that a bit of a whole number named `name` has.
// `'a`: the index is borrowed from the program rather than copied.
fn get_single_index<'a>(
    name: &str,
    span: Span,
    indexes: &[&'a IndexElement],
) -> Result<&'a Expression> {
    let [IndexElement::Items(items)] = indexes else {
        let message = format!("a bit of '{name}' has one index, as '{name}[0]' has");
        return Err(get_error(ErrorKind::InvalidInput, span, &message));
    };
    let [IndexItem::Expression(index)] = items.as_slice() else {
        let message = format!(
            "several bits of '{name}' at once are not converted yet: a bit of it is '{name}[0]'"
        );
        return Err(get_error(ErrorKind::Unsupported, span, &message));
    };
    Ok(index)
}

/// A whole number of a type with the bit at `place` set to `flag`.
fn with_bit(number: i64, place: u32, flag: bool, kind: Type) -> i64 {
    let mut bits = number.cast_unsigned() & !(1u64 << place);
    bits |= u64::from(flag) << place;
    // The highest bit of an int is its sign.
    if let Type::Int(Some(width)) = kind
        && width < MAX_WIDTH
        && bits >> (width - 1) & 1 == 1
    {
        bits |= u64::MAX << width;
    }
    bits.cast_signed()
}
