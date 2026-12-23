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

use std::collections::BTreeMap;
use std::f64::consts::{E, PI, TAU};

use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    AssignmentOperator, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression,
    ExpressionKind, Identifier, IndexElement, IndexItem, IndexedIdentifier, Span, TimeUnit,
    UnaryOperator,
};

use super::get_error;
use super::options::Input;
use super::timing::Linear;

/// The most bits a whole number has.
const MAX_WIDTH: u32 = 64;
mod arrays;

pub(crate) use arrays::Array;

/// The functions of OpenPulse that read what a frame is at.
pub(crate) const FRAME_READS: &[&str] = &["get_phase", "get_frequency", "get_scale"];
/// 2^63: a float below it, and not below its negative, is in the range of an i64.
const WHOLE_LIMIT: f64 = 9_223_372_036_854_775_808.0;
/// The types a constant or a variable has.
const TYPES: &str = "a float, an angle, an int, a uint, a bool or a duration";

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

/// What a phase that is read as the schedule is compiled can be used in.
const PHASE_USES: &str = "it is what 'shift_phase' and 'set_phase' take, added to and \
                          multiplied by known numbers, and a 'float' or an 'angle' declared \
                          from it for them";

/// A phase that has in it what is read as the schedule is compiled: `radians`, and each
/// reading times its factor.
#[derive(Debug, Clone, Default)]
pub(crate) struct PhaseSum {
    pub(crate) radians: f64,
    pub(crate) readings: BTreeMap<String, f64>,
}

impl PhaseSum {
    pub(crate) fn add(mut self, other: &Self, factor: f64) -> Self {
        self.radians += factor * other.radians;
        for (reading, times) in &other.readings {
            *self.readings.entry(reading.clone()).or_default() += factor * times;
        }
        self
    }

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
        let is_array = self.arrays.last();
        let is_variable = self.scopes.last();
        is_variable.is_some_and(|scope| scope.contains_key(name))
            || self
                .stretchy
                .last()
                .is_some_and(|scope| scope.contains_key(name))
            || self
                .phases
                .last()
                .is_some_and(|scope| scope.contains_key(name))
            || is_array.is_some_and(|arrays| arrays.contains_key(name))
    }

    pub(crate) fn is_in_block(&self) -> bool {
        self.scopes.len() > 1
    }

    pub(crate) fn open_block(&mut self) {
        self.scopes.push(BTreeMap::new());
        self.arrays.push(BTreeMap::new());
        self.stretchy.push(BTreeMap::new());
        self.phases.push(BTreeMap::new());
    }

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

    pub(crate) fn has_phase(&self, name: &str) -> bool {
        self.get_phase_variable(name).is_some()
    }

    /// Keeps that the `get_phase` at `span` is read later, under `reading`.
    pub(crate) fn set_reading(&mut self, span: Span, reading: String) {
        self.clear_result(span);
        self.readings.push((span, reading));
    }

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
            Some(value) => Some(get_typed(kind, value, false).map_err(|fault| {
                let message = format!("the value of the {what} '{name}' {fault}");
                get_error(ErrorKind::InvalidInput, identifier.span, &message)
            })?),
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
        // The innermost one of the name is the one that is seen.
        let scopes = self.scopes.iter_mut().rev();
        if let Some(variable) = scopes.filter_map(|scope| scope.get_mut(name)).next() {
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
        let scopes = self.scopes.iter_mut().rev();
        if let Some(variable) = scopes.filter_map(|scope| scope.get_mut(name)).next() {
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
        self.get_value(expression)?.get_flag().ok_or_else(|| {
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

    /// An angle, in radians.
    pub(crate) fn get_angle(&self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression)?;
        get_real(value).ok_or_else(|| {
            let message = format!("expected an angle, found {}", get_kind_name(value));
            get_error(ErrorKind::InvalidInput, expression.span, &message)
        })
    }

    /// A value as `bit`, or as `bit[size]`, which is a whole number of that many bits.
    fn get_as_bits(&self, span: Span, size: Option<&Expression>, value: Value) -> Result<Value> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(size) = size else {
            return match value {
                Value::Bool(flag) | Value::Bit(flag) => Ok(Value::Bit(flag)),
                Value::Integer(number @ 0..=1) => Ok(Value::Bit(number == 1)),
                Value::Integer(number) => {
                    Err(invalid(&format!("a bit is 0 or 1, and never {number}")))
                }
                _ => {
                    let message = format!(
                        "the value that is cast is {}, not a bit",
                        get_kind_name(value)
                    );
                    Err(invalid(&message))
                }
            };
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
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let [IndexElement::Items(items)] = indexes else {
            let message = format!("a bit of '{name}' has one index, as '{name}[0]' has");
            return Err(invalid(&message));
        };
        let [IndexItem::Expression(index)] = items.as_slice() else {
            let message = format!(
                "several bits of '{name}' at once are not converted yet: a bit of it is \
                 '{name}[0]'"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        };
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
        let mut bits = number.cast_unsigned() & !(1u64 << place);
        bits |= u64::from(flag) << place;
        // The highest bit of an int is its sign.
        if let Type::Int(Some(width)) = variable.kind
            && width < MAX_WIDTH
            && bits >> (width - 1) & 1 == 1
        {
            bits |= u64::MAX << width;
        }
        let number = Value::Integer(bits.cast_signed());
        let number = get_typed(variable.kind, number, false).map_err(|fault| {
            let message = format!("the value that '{name}' is given {fault}");
            invalid(&message)
        })?;
        let scopes = self.scopes.iter_mut().rev();
        if let Some(variable) = scopes.filter_map(|scope| scope.get_mut(name)).next() {
            variable.value = Some(number);
        }
        Ok(())
    }

    pub(crate) fn get_integer(&self, expression: &Expression) -> Result<i64> {
        match self.get_value(expression)? {
            Value::Integer(value) => Ok(value),
            _ => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "expected a whole number",
            )),
        }
    }

    /// A duration that is not negative, in seconds.
    pub(crate) fn get_duration(&self, expression: &Expression) -> Result<f64> {
        let value = self.get_value(expression).map_err(|mut error| {
            if let Some(Detail::UnknownValue { is_duration, .. }) = error.detail.as_deref_mut() {
                *is_duration = true;
            }
            error
        })?;
        match value {
            Value::Duration(value) if value >= 0.0 => Ok(value),
            Value::Duration(_) => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "a duration cannot be negative",
            )),
            _ => Err(get_error(
                ErrorKind::InvalidInput,
                expression.span,
                "expected a duration, such as 100ns",
            )
            .with_detail(Detail::NotADuration {})),
        }
    }

    /// What a gate definition, a calibration or a subroutine sees: the constants of the
    /// program, and its own angles by name.
    ///
    /// What a `cal` declared is seen if `sees_calibrations`, as a constant of the value it has
    /// by now: by a calibration, and by what a calibration uses.
    pub(crate) fn get_for_gate(
        &self,
        angles: BTreeMap<String, Value>,
        sees_calibrations: bool,
    ) -> Self {
        let mut program = BTreeMap::new();
        let mut hidden = self.hidden.clone();
        for (index, scope) in self.scopes.iter().enumerate() {
            for (name, variable) in scope {
                let is_seen = if variable.is_of_calibration {
                    sees_calibrations
                } else {
                    variable.is_constant
                };
                if index == 0 && is_seen {
                    let constant = Variable {
                        is_constant: true,
                        is_of_calibration: false,
                        ..*variable
                    };
                    program.insert(name.clone(), constant);
                } else {
                    hidden.push(name.clone());
                }
            }
        }
        hidden.extend(self.arrays.iter().flat_map(|arrays| arrays.keys().cloned()));
        hidden.extend(self.stretchy.iter().flat_map(|scope| scope.keys().cloned()));
        hidden.extend(self.phases.iter().flat_map(|scope| scope.keys().cloned()));
        let arrays = match sees_calibrations {
            true => self.get_arrays_of_calibration(),
            false => BTreeMap::new(),
        };
        hidden.retain(|name| !program.contains_key(name) && !arrays.contains_key(name));
        let get_angle = |(name, value): (String, Value)| {
            let variable = Variable {
                kind: Type::Float,
                value: Some(value),
                computed: None,
                is_constant: true,
                is_of_calibration: false,
            };
            (name, variable)
        };
        Self {
            scopes: vec![program, angles.into_iter().map(get_angle).collect()],
            stretchy: vec![BTreeMap::new(), BTreeMap::new()],
            phases: vec![BTreeMap::new(), BTreeMap::new()],
            readings: Vec::new(),
            arrays: vec![arrays, BTreeMap::new()],
            hidden,
            subroutines: self.subroutines.clone(),
            bits: Vec::new(),
            sees_only_constants: false,
            results: Vec::new(),
            time_step: self.time_step,
        }
    }

    /// A number: a whole one stays whole.
    pub(crate) fn get_number(&self, expression: &Expression) -> Result<Number> {
        match self.get_value(expression)? {
            Value::Integer(number) => Ok(Number::Integer(number)),
            Value::Float(number) => Ok(Number::Float(number)),
            value => {
                let message = format!("expected a number, found {}", get_kind_name(value));
                Err(get_error(
                    ErrorKind::InvalidInput,
                    expression.span,
                    &message,
                ))
            }
        }
    }

    /// What an expression of constants and variables comes to.
    pub(crate) fn get_value(&self, expression: &Expression) -> Result<Value> {
        // An expression is worked out part inside part, and the deepest one is worked out at
        // the bottom of the deepest program: what each kind of part takes is in a method of
        // its own, so that the frame of this one is small.
        let span = expression.span;
        let value = match &expression.kind {
            ExpressionKind::IntegerLiteral { value } => get_whole(span, *value),
            ExpressionKind::FloatLiteral { value } => Ok(Value::Float(*value)),
            ExpressionKind::BooleanLiteral { value } => Ok(Value::Bool(*value)),
            // The bit on the right is bit 0.
            ExpressionKind::BitstringLiteral { value, .. } => get_bit_string(span, *value),
            ExpressionKind::DurationLiteral { value, unit } => self.get_length(span, *value, *unit),
            ExpressionKind::Identifier { name } => self.get_named(span, name),
            ExpressionKind::UnaryExpression { op, expression } => {
                self.get_of_one(span, *op, expression)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs }
                if matches!(op, BinaryOperator::And | BinaryOperator::Or) =>
            {
                self.get_logic(*op, lhs, rhs)
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.get_of_two(span, *op, lhs, rhs)
            }
            ExpressionKind::FunctionCall { name, .. } if FRAME_READS.contains(&&*name.name) => {
                self.get_frame_result(span, name)
            }
            ExpressionKind::FunctionCall { name, .. } if self.subroutines.contains(&name.name) => {
                self.get_call_result(span, name)
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                self.get_of_function(span, name, arguments)
            }
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => self.get_cast(span, classical_type, argument),
            ExpressionKind::DurationOf { .. } => self.get_duration_result(span),
            ExpressionKind::SizeOf { target, index } => {
                self.get_size(span, target, index.as_deref())
            }
            _ => self.get_other(expression),
        };
        check_is_finite(span, value)
    }

    #[inline(never)]
    fn get_of_one(&self, span: Span, op: UnaryOperator, operand: &Expression) -> Result<Value> {
        let value = self.get_value(operand)?;
        get_unary(op, value).map_err(|(kind, message)| get_error(kind, span, &message))
    }

    #[inline(never)]
    fn get_of_two(
        &self,
        span: Span,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<Value> {
        let (lhs, rhs) = (self.get_value(lhs)?, self.get_value(rhs)?);
        get_binary_at(span, op, lhs, rhs)
    }

    #[inline(never)]
    fn get_of_function(
        &self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<Value> {
        let arguments = arguments
            .iter()
            .map(|argument| self.get_value(argument))
            .collect::<Result<Vec<_>>>()?;
        get_function(&name.name, &arguments)
            .map_err(|(kind, message)| get_error(kind, span, &message))
    }

    #[inline(never)]
    fn get_cast(
        &self,
        span: Span,
        classical_type: &ClassicalType,
        argument: &Expression,
    ) -> Result<Value> {
        let value = self.get_value(argument)?;

        if let ClassicalTypeKind::BitType { size } = &classical_type.kind {
            return self.get_as_bits(span, size.as_deref(), value);
        }
        let Some(kind) = self.get_type(classical_type)? else {
            let message = "only a cast to float, angle, int, uint, bool or bit is evaluated";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        get_typed(kind, value, true).map_err(|fault| {
            let message = format!("the value that is cast {fault}");
            get_error(ErrorKind::InvalidInput, span, &message)
        })
    }

    #[inline(never)]
    fn get_duration_result(&self, span: Span) -> Result<Value> {
        let Some(value) = self.get_result(span) else {
            let message = "'durationof' is not converted yet here: in a gate definition";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        Ok(value)
    }

    /// What an index, an array or what else there is comes to.
    #[inline(never)]
    fn get_other(&self, expression: &Expression) -> Result<Value> {
        let span = expression.span;

        if let Some(element) = self.get_element(expression)? {
            return Ok(element);
        }
        if let Some(bits) = self.get_result(span) {
            return Ok(bits);
        }
        if let Some(bit) = self.get_bit_of_variable(expression)? {
            return Ok(bit);
        }
        // A part of bits, such as `c[0]`, is a value that is measured, and a part of
        // an array may be of one that is not seen here.
        // A name that is of nothing is a mistake, with an index as without one.
        if let Some(((name, named), _)) = arrays::get_indexed(expression)
            && self.get(name).is_none()
        {
            return Err(self.get_unknown(name, named));
        }
        if matches!(expression.kind, ExpressionKind::ArrayLiteral { .. }) {
            let message = "a list in braces is the value of an array where it is \
                                   declared, with a list in it for each dimension after the first";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        let message = "only numbers, durations, true and false, constants, variables \
                               and what is worked out of them are evaluated";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    #[inline(never)]
    fn get_length(&self, span: Span, value: f64, unit: TimeUnit) -> Result<Value> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);

        // Divided, not multiplied by 1e-9: 200 ns is then the number written 200e-9.
        let per_second = match unit {
            TimeUnit::Ns => 1e9,
            TimeUnit::Us => 1e6,
            TimeUnit::Ms => 1e3,
            TimeUnit::S => 1.0,
            TimeUnit::Dt => {
                let Some(time_step) = self.time_step else {
                    let message = "the unit 'dt' has no length here: give the time \
                                           step with the program, or write ns, us, ms or s";
                    return Err(get_error(ErrorKind::Unsupported, span, message));
                };
                // To the attosecond: 40dt of 1 ns is then the number written 40e-9.
                let seconds = (value * time_step * 1e18).round() / 1e18;
                if !seconds.is_finite() {
                    return Err(invalid("the value is not a finite number"));
                }
                return Ok(Value::Duration(seconds));
            }
        };
        Ok(Value::Duration(value / per_second))
    }

    #[inline(never)]
    fn get_named(&self, span: Span, name: &str) -> Result<Value> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        Ok(match get_built_in(name) {
            Some(number) => Value::Float(number),
            None => {
                let Some(variable) = self.get_seen(name) else {
                    // Bits that were given a value, which is kept as that of a call is.
                    return self
                        .get_result(span)
                        .ok_or_else(|| self.get_unknown(name, span));
                };
                if variable.computed.is_some() {
                    return Err(get_not_known(name, span));
                }
                variable
                    .value
                    .ok_or_else(|| invalid(&format!("'{name}' has no value yet")))?
            }
        })
    }

    #[inline(never)]
    fn get_logic(&self, op: BinaryOperator, lhs: &Expression, rhs: &Expression) -> Result<Value> {
        // As in C: the right side is not looked at when the left one decides.
        let is_and = op == BinaryOperator::And;
        if (self.get_side(lhs)?) != is_and {
            return Ok(Value::Bool(!is_and));
        }
        Ok(Value::Bool(self.get_side(rhs)?))
    }

    /// A side of `&&` or `||`.
    #[inline(never)]
    fn get_side(&self, side: &Expression) -> Result<bool> {
        let flag = self.get_value(side)?.get_flag();
        flag.ok_or_else(|| {
            let message = "'&&' and '||' take true or false";
            get_error(ErrorKind::InvalidInput, side.span, message)
        })
    }

    #[inline(never)]
    fn get_frame_result(&self, span: Span, name: &Identifier) -> Result<Value> {
        if self.get_reading(span).is_some() {
            let message =
                format!("this 'get_phase' is read when the schedule is compiled: {PHASE_USES}");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        let Some(value) = self.get_result(span) else {
            let message = format!(
                "'{}' is not converted yet here: what a frame is at is read in a \
                         statement of a 'cal' or of the body of a 'defcal'",
                name.name
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        };
        Ok(value)
    }

    #[inline(never)]
    fn get_call_result(&self, span: Span, name: &Identifier) -> Result<Value> {
        let Some(value) = self.get_result(span) else {
            let message = format!(
                "a call of the subroutine '{}' is not converted yet here: in the size \
                         of an argument, or in a gate that is worked out as one gate, with a \
                         power that is not a whole number or more controls than a gate has",
                name.name
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        };
        Ok(value)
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

    /// The error for a name that is no constant or variable here.
    /// The constant or the variable of a name, if it is seen here: a `cal` sees constants
    /// and what a `cal` declared.
    fn get_seen(&self, name: &str) -> Option<Variable> {
        self.get(name)
            .filter(|seen| match self.sees_only_constants {
                true => seen.is_constant || seen.is_of_calibration,
                false => !seen.is_of_calibration,
            })
    }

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
            let message = format!(
                "a value from '{name}' is not converted yet: what is measured is not known \
                 before the program is run"
            );
            let detail = Detail::MeasuredValue {
                name: name.to_owned(),
                gate: None,
            };
            return get_error(ErrorKind::Unsupported, span, &message).with_detail(detail);
        }
        if !is_hidden && self.has_array(name) {
            let message = format!("'{name}' is an array; an element of it is '{name}[0]'");
            return get_error(ErrorKind::InvalidInput, span, &message);
        }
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

/// The constant of the language that has the name.
fn get_built_in(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(PI),
        "tau" | "τ" => Some(TAU),
        "euler" | "ℇ" => Some(E),
        _ => None,
    }
}

/// A number that is not a duration, true or false.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Number {
    Integer(i64),
    Float(f64),
}

impl Number {
    pub(crate) fn get_real(self) -> f64 {
        match self {
            Self::Integer(number) => number as f64,
            Self::Float(number) => number,
        }
    }
}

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

pub(super) fn get_unary(op: UnaryOperator, value: Value) -> std::result::Result<Value, Refusal> {
    Ok(match (op, value) {
        (UnaryOperator::Negate, Value::Integer(value)) => Value::Integer(
            value
                .checked_neg()
                .ok_or_else(|| get_invalid("the number is too large"))?,
        ),
        (UnaryOperator::Negate, Value::Float(value)) => Value::Float(-value),
        (UnaryOperator::Negate, Value::Duration(value)) => Value::Duration(-value),
        (UnaryOperator::Negate, Value::Bool(_) | Value::Bit(_)) => {
            return Err(get_invalid("'-' takes a number or a duration"));
        }
        (UnaryOperator::Not, Value::Bool(value) | Value::Bit(value)) => Value::Bool(!value),
        (UnaryOperator::Not, _) => return Err(get_invalid("'!' takes true or false")),
        (UnaryOperator::BitNot, Value::Integer(value)) => Value::Integer(!value),
        (UnaryOperator::BitNot, Value::Bit(value)) => Value::Bit(!value),
        (UnaryOperator::BitNot, _) => return Err(get_invalid("'~' takes a whole number")),
    })
}

/// A value as a type. The error is what is wrong with the value, to follow what the value is
/// called.
///
/// A cast to a whole number drops the fraction, as in C, and a number that is cast to a
/// `bool` is true unless it is 0. The widths of `float` and `angle` are not applied.
pub(super) fn get_typed(
    kind: Type,
    value: Value,
    is_cast: bool,
) -> std::result::Result<Value, String> {
    let (is_signed, width) = match (kind, value) {
        (Type::Float, Value::Bool(flag)) if is_cast => {
            return Ok(Value::Float(f64::from(u8::from(flag))));
        }
        (Type::Float, _) => {
            return match get_real(value) {
                Some(number) => Ok(Value::Float(number)),
                None => Err(format!("is {}, not a number", get_kind_name(value))),
            };
        }
        (Type::Duration, Value::Duration(_)) | (Type::Bool, Value::Bool(_)) => return Ok(value),
        (Type::Bool, Value::Bit(flag)) => return Ok(Value::Bool(flag)),
        (Type::Duration, _) => return Err("is not a duration".to_owned()),
        (Type::Bool, Value::Integer(number)) if is_cast => return Ok(Value::Bool(number != 0)),
        (Type::Bool, Value::Float(number)) if is_cast => return Ok(Value::Bool(number != 0.0)),
        (Type::Bool, _) => {
            return Err(format!("is {}, not true or false", get_kind_name(value)));
        }
        (Type::Int(width), _) => (true, width),
        (Type::Uint(width), _) => (false, width),
    };
    let number = match value {
        Value::Integer(number) => number,
        Value::Bit(flag) => i64::from(flag),
        Value::Bool(flag) if is_cast => i64::from(flag),
        Value::Float(number) if is_cast => {
            let whole = number.trunc();
            // Every float in this range is a whole number that an i64 holds.
            if !(-WHOLE_LIMIT..WHOLE_LIMIT).contains(&whole) {
                return Err("is too large for a whole number".to_owned());
            }
            whole as i64
        }
        Value::Float(_) => return Err("is not a whole number".to_owned()),
        Value::Duration(_) | Value::Bool(_) => {
            return Err(format!("is {}, not a whole number", get_kind_name(value)));
        }
    };
    if !is_signed && number < 0 {
        return Err(format!("is {number}, and a uint is not negative"));
    }
    let type_name = if is_signed { "int" } else { "uint" };
    let fits = match (width, is_signed) {
        (None, _) => true,
        (Some(width), true) => {
            width == MAX_WIDTH || {
                let limit = 1_i64 << (width - 1);
                (-limit..limit).contains(&number)
            }
        }
        // A value is held in 63 bits and a sign, so one that is not negative fits in 63.
        (Some(width), false) => width >= MAX_WIDTH - 1 || number < 1_i64 << width,
    };
    match (fits, width) {
        (false, Some(width)) => Err(format!(
            "is {number}, which does not fit in {type_name}[{width}]"
        )),
        _ => Ok(Value::Integer(number)),
    }
}

/// A value as a bit: a bit, true or false, or the number 0 or 1.
pub(crate) fn get_bit(value: Value) -> std::result::Result<bool, String> {
    match value {
        Value::Bool(flag) | Value::Bit(flag) => Ok(flag),
        Value::Integer(number @ 0..=1) => Ok(number == 1),
        Value::Integer(number) => Err(format!("is {number}, and a bit is 0 or 1")),
        _ => Err(format!("is {}, not a bit", get_kind_name(value))),
    }
}

fn get_type_name(kind: Type) -> &'static str {
    match kind {
        Type::Int(_) => "an int",
        Type::Uint(_) => "a uint",
        Type::Float => "a float",
        Type::Duration => "a duration",
        Type::Bool => "a bool",
    }
}

fn get_real(value: Value) -> Option<f64> {
    match value {
        Value::Integer(value) => Some(value as f64),
        Value::Float(value) => Some(value),
        Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => None,
    }
}

/// What a value is, in an error.
pub(super) fn get_kind_name(value: Value) -> &'static str {
    match value {
        Value::Integer(_) | Value::Float(_) => "a number",
        Value::Duration(_) => "a duration",
        Value::Bool(_) => "true or false",
        Value::Bit(_) => "a bit",
    }
}

fn get_invalid(message: &str) -> Refusal {
    (ErrorKind::InvalidInput, message.to_owned())
}

/// The operator that `+=` and the like do before they assign; none for `=`.
pub(super) fn get_operator(op: AssignmentOperator) -> Option<BinaryOperator> {
    Some(match op {
        AssignmentOperator::Assign => return None,
        AssignmentOperator::Add => BinaryOperator::Add,
        AssignmentOperator::Subtract => BinaryOperator::Subtract,
        AssignmentOperator::Multiply => BinaryOperator::Multiply,
        AssignmentOperator::Divide => BinaryOperator::Divide,
        AssignmentOperator::BitAnd => BinaryOperator::BitAnd,
        AssignmentOperator::BitOr => BinaryOperator::BitOr,
        AssignmentOperator::BitXor => BinaryOperator::BitXor,
        AssignmentOperator::ShiftLeft => BinaryOperator::ShiftLeft,
        AssignmentOperator::ShiftRight => BinaryOperator::ShiftRight,
        AssignmentOperator::Modulo => BinaryOperator::Modulo,
        AssignmentOperator::Power => BinaryOperator::Power,
    })
}

pub(super) fn get_binary(
    op: BinaryOperator,
    lhs: Value,
    rhs: Value,
) -> std::result::Result<Value, Refusal> {
    use BinaryOperator::{
        Add, And, BitAnd, BitOr, BitXor, Divide, Equal, Greater, GreaterEqual, Less, LessEqual,
        Modulo, Multiply, NotEqual, Or, Power, ShiftLeft, ShiftRight, Subtract,
    };
    use Value::{Bit, Bool, Duration, Float, Integer};

    // A bit is true or false beside one, and beside another bit; beside a number, it is 0 or 1.
    let (lhs, rhs) = match (lhs, rhs) {
        (Bit(lhs), Bit(rhs)) => {
            return match op {
                BitAnd => Ok(Bit(lhs && rhs)),
                BitOr => Ok(Bit(lhs || rhs)),
                BitXor => Ok(Bit(lhs != rhs)),
                Equal | NotEqual | And | Or => get_binary(op, Bool(lhs), Bool(rhs)),
                _ => get_binary(op, Integer(i64::from(lhs)), Integer(i64::from(rhs))),
            };
        }
        (Bit(lhs), Bool(_)) => (Bool(lhs), rhs),
        (Bool(_), Bit(rhs)) => (lhs, Bool(rhs)),
        (Bit(lhs), _) => (Integer(i64::from(lhs)), rhs),
        (_, Bit(rhs)) => (lhs, Integer(i64::from(rhs))),
        sides => sides,
    };
    if let (Bool(lhs), Bool(rhs)) = (lhs, rhs) {
        return match op {
            Equal => Ok(Bool(lhs == rhs)),
            NotEqual | BitXor => Ok(Bool(lhs != rhs)),
            And | BitAnd => Ok(Bool(lhs && rhs)),
            Or | BitOr => Ok(Bool(lhs || rhs)),
            _ => Err(get_invalid("true and false are not numbers")),
        };
    }
    if matches!(lhs, Bool(_)) || matches!(rhs, Bool(_)) {
        let message = "true or false is not combined with a number or a duration";
        return Err(get_invalid(message));
    }
    if matches!(op, And | Or) {
        return Err(get_invalid("'&&' and '||' take true or false"));
    }
    if matches!(
        op,
        Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual
    ) {
        let order = match (lhs, rhs) {
            (Integer(lhs), Integer(rhs)) => Some(lhs.cmp(&rhs)),
            (Duration(lhs), Duration(rhs)) => lhs.partial_cmp(&rhs),
            (lhs, rhs) => match (get_real(lhs), get_real(rhs)) {
                (Some(lhs), Some(rhs)) => lhs.partial_cmp(&rhs),
                _ => {
                    let message = "a duration is compared with a duration, not a number";
                    return Err(get_invalid(message));
                }
            },
        };
        let Some(order) = order else {
            return Err(get_invalid("the values cannot be compared"));
        };
        return Ok(Bool(match op {
            Equal => order.is_eq(),
            NotEqual => order.is_ne(),
            Less => order.is_lt(),
            LessEqual => order.is_le(),
            Greater => order.is_gt(),
            _ => order.is_ge(),
        }));
    }
    let too_large = || get_invalid("the number is too large");
    match (op, lhs, rhs) {
        (BitAnd, Integer(lhs), Integer(rhs)) => Ok(Integer(lhs & rhs)),
        (BitOr, Integer(lhs), Integer(rhs)) => Ok(Integer(lhs | rhs)),
        (BitXor, Integer(lhs), Integer(rhs)) => Ok(Integer(lhs ^ rhs)),
        (ShiftLeft | ShiftRight, Integer(lhs), Integer(rhs)) => {
            match u32::try_from(rhs).ok().filter(|bits| *bits < MAX_WIDTH) {
                // A shift that drops a bit that is set, or sets the sign, is past 63 bits.
                Some(bits) if op == ShiftLeft => Some(lhs << bits)
                    .filter(|shifted| shifted >> bits == lhs && (*shifted < 0) == (lhs < 0))
                    .map(Integer)
                    .ok_or_else(too_large),
                Some(bits) => Ok(Integer(lhs >> bits)),
                None => Err(get_invalid("a shift is by 0 to 63 bits")),
            }
        }
        (BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight, _, _) => Err(get_invalid(
            "'&', '|', '^', '<<' and '>>' take whole numbers",
        )),
        (Add, Integer(lhs), Integer(rhs)) => {
            lhs.checked_add(rhs).map(Integer).ok_or_else(too_large)
        }
        (Subtract, Integer(lhs), Integer(rhs)) => {
            lhs.checked_sub(rhs).map(Integer).ok_or_else(too_large)
        }
        (Multiply, Integer(lhs), Integer(rhs)) => {
            lhs.checked_mul(rhs).map(Integer).ok_or_else(too_large)
        }
        (Divide | Modulo, Integer(_) | Float(_) | Duration(_), Integer(0)) => {
            Err(get_invalid("division by zero"))
        }
        // As in C: the division of whole numbers is a whole number.
        (Divide, Integer(lhs), Integer(rhs)) => {
            lhs.checked_div(rhs).map(Integer).ok_or_else(too_large)
        }
        (Modulo, Integer(lhs), Integer(rhs)) => {
            lhs.checked_rem(rhs).map(Integer).ok_or_else(too_large)
        }
        (Modulo, _, _) => Err(get_invalid("'%' takes whole numbers")),
        (Power, Integer(lhs), Integer(rhs)) if rhs >= 0 => u32::try_from(rhs)
            .ok()
            .and_then(|rhs| lhs.checked_pow(rhs))
            .map(Integer)
            .ok_or_else(too_large),
        (Add, Duration(lhs), Duration(rhs)) => Ok(Duration(lhs + rhs)),
        (Subtract, Duration(lhs), Duration(rhs)) => Ok(Duration(lhs - rhs)),
        (Divide, Duration(lhs), Duration(rhs)) => Ok(Float(lhs / rhs)),
        (Multiply, Duration(duration), number) | (Multiply, number, Duration(duration)) => {
            match get_real(number) {
                Some(number) => Ok(Duration(duration * number)),
                None => Err(get_invalid("a duration is not multiplied by a duration")),
            }
        }
        (Divide, Duration(duration), number) => match get_real(number) {
            Some(number) => Ok(Duration(duration / number)),
            None => unreachable!("a duration by a duration is matched above"),
        },
        (_, Duration(_), _) | (_, _, Duration(_)) => Err(get_invalid(
            "a duration and a number are not combined this way",
        )),
        (op, lhs, rhs) => {
            let (lhs, rhs) = match (get_real(lhs), get_real(rhs)) {
                (Some(lhs), Some(rhs)) => (lhs, rhs),
                _ => unreachable!("durations, true and false are matched above"),
            };
            Ok(Float(match op {
                Add => lhs + rhs,
                Subtract => lhs - rhs,
                Multiply => lhs * rhs,
                Divide => lhs / rhs,
                _ => lhs.powf(rhs),
            }))
        }
    }
}

/// 2^63: a whole number is below it.
const MAX_WHOLE: f64 = 9_223_372_036_854_775_808.0;

/// The functions of the language, of which some are not evaluated yet.
const FUNCTIONS: &[&str] = &[
    "sin", "cos", "tan", "arcsin", "arccos", "arctan", "exp", "log", "sqrt", "floor", "ceiling",
    "mod", "popcount", "pow", "rotl", "rotr", "real", "imag",
];

/// Whether a name is a function of the language.
pub(crate) fn is_function(name: &str) -> bool {
    FUNCTIONS.contains(&name)
}

pub(super) fn get_function(name: &str, arguments: &[Value]) -> std::result::Result<Value, Refusal> {
    let function: fn(f64) -> f64 = match name {
        "sin" => f64::sin,
        "cos" => f64::cos,
        "tan" => f64::tan,
        "arcsin" => f64::asin,
        "arccos" => f64::acos,
        "arctan" => f64::atan,
        "exp" => f64::exp,
        "log" => f64::ln,
        "sqrt" => f64::sqrt,
        "floor" => f64::floor,
        "ceiling" => f64::ceil,
        "mod" => {
            let [Value::Integer(_), Value::Integer(_)] = arguments else {
                return Err(get_invalid("'mod' takes two whole numbers"));
            };
            return get_binary(BinaryOperator::Modulo, arguments[0], arguments[1]);
        }
        "popcount" => {
            return match arguments {
                [Value::Integer(number @ 0..)] => Ok(Value::Integer(number.count_ones().into())),
                [Value::Bit(flag)] => Ok(Value::Integer(i64::from(*flag))),
                _ => Err(get_invalid(
                    "'popcount' takes bits, or a number that is not negative",
                )),
            };
        }
        _ if is_function(name) => {
            let message = format!("the function '{name}' is not evaluated");
            return Err((ErrorKind::Unsupported, message));
        }
        _ => {
            let message = format!(
                "there is no function or subroutine named '{name}': a subroutine is defined \
                 before it is called"
            );
            return Err((ErrorKind::InvalidInput, message));
        }
    };
    match arguments {
        [argument] => match get_real(*argument) {
            Some(argument) => Ok(Value::Float(function(argument))),
            None => Err(get_invalid(&format!(
                "'{name}' takes a number, not {}",
                get_kind_name(*argument)
            ))),
        },
        _ => Err(get_invalid(&format!("'{name}' takes one number"))),
    }
}

/// What an `input` of a type, or an element of one that is an array, is given.
fn get_input_value(kind: Type, identifier: &Identifier, input: &Input) -> Result<Value> {
    let name = &identifier.name;
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, identifier.span, message);
    // JSON does not tell 2.0 from 2, so a whole number is one however it is written.
    let is_whole = matches!(kind, Type::Int(_) | Type::Uint(_));
    let value = match (kind, input) {
        (_, Input::Float(value)) if is_whole && value.is_finite() && value.fract() == 0.0 => {
            if value.abs() >= MAX_WHOLE {
                let message = format!(
                    "the value of the input '{name}' is too large: a whole number is at most \
                     2^63 - 1"
                );
                return Err(invalid(&message));
            }
            Value::Integer(*value as i64)
        }
        (Type::Duration, Input::Integer(seconds)) => Value::Duration(*seconds as f64),
        (Type::Duration, Input::Float(seconds)) => Value::Duration(*seconds),
        (_, Input::Bool(value)) => Value::Bool(*value),
        (_, Input::Integer(value)) => Value::Integer(*value),
        (_, Input::Float(value)) => Value::Float(*value),
        (_, Input::Array(_)) => {
            let message = format!(
                "the value of the input '{name}' is a list where it is one value: a list is \
                 for an array, with a list in it for each dimension after the first"
            );
            return Err(invalid(&message));
        }
    };
    if let Value::Float(number) | Value::Duration(number) = value
        && !number.is_finite()
    {
        let message = format!("the value of the input '{name}' is not a finite number");
        return Err(invalid(&message));
    }
    Ok(value)
}

#[inline(never)]
fn get_whole(span: Span, value: u64) -> Result<Value> {
    let number = i64::try_from(value).map_err(|_| {
        let message = format!("{value} is too large a whole number");
        get_error(ErrorKind::InvalidInput, span, &message)
    })?;
    Ok(Value::Integer(number))
}

#[inline(never)]
fn get_bit_string(span: Span, value: u64) -> Result<Value> {
    let number = i64::try_from(value).map_err(|_| {
        let message = "a string of bits as a number has 63 bits at most";
        get_error(ErrorKind::InvalidInput, span, message)
    })?;
    Ok(Value::Integer(number))
}

#[inline(never)]
fn check_is_finite(span: Span, value: Result<Value>) -> Result<Value> {
    match value {
        Ok(Value::Float(number) | Value::Duration(number)) if !number.is_finite() => {
            let message = "the value is not a finite number";
            Err(get_error(ErrorKind::InvalidInput, span, message))
        }
        value => value,
    }
}

#[inline(never)]
fn get_binary_at(span: Span, op: BinaryOperator, lhs: Value, rhs: Value) -> Result<Value> {
    get_binary(op, lhs, rhs).map_err(|(kind, message)| get_error(kind, span, &message))
}
