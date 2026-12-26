// This code is part of alqontrol.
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

//! Blocks, branches and loops.

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{ClassicalType, Expression, Identifier, SetDeclaration, Span, Statement};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::{Evaluator, Flow, MAX_LOOP_PASSES, refuse};
use crate::scopes::Binding;
use crate::values::{self, Value, ValueType};

impl Evaluator {
    /// Runs statements in a scope of their own, so that what they declare ends with them.
    pub(super) fn run_block(&mut self, statements: &[Statement]) -> Result<Flow> {
        self.scopes.enter_block();
        let flow = self.run_statements(statements);
        self.scopes.leave();
        flow
    }

    pub(super) fn run_if(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<Flow> {
        if self.is_true(condition)? {
            return self.run_block(if_block);
        }
        self.run_block(else_block)
    }

    pub(super) fn run_while(
        &mut self,
        span: Span,
        condition: &Expression,
        block: &[Statement],
    ) -> Result<Flow> {
        while self.is_true(condition)? {
            let flow = self.run_loop_pass(span, block)?;
            if flow != Flow::Next {
                return Ok(get_flow_after_loop(flow));
            }
        }
        Ok(Flow::Next)
    }

    /// `for type name in values { block }`
    pub(super) fn run_for(
        &mut self,
        classical_type: &ClassicalType,
        name: &Identifier,
        values: &SetDeclaration,
        block: &[Statement],
    ) -> Result<Flow> {
        let value_type = get_loop_type(classical_type)?;
        for value in self.get_loop_values(values)? {
            let flow = self.run_for_pass(name, value_type, value, block)?;
            if flow != Flow::Next {
                return Ok(get_flow_after_loop(flow));
            }
        }
        Ok(Flow::Next)
    }

    /// `break` or `continue`, which only a loop can take.
    pub(super) fn leave_loop(&self, span: Span, flow: Flow) -> Result<Flow> {
        if self.loop_depth == 0 {
            return Err(get_invalid(span, "this is outside every loop"));
        }
        Ok(flow)
    }

    /// One pass of a `for`: its variable has the pass's value, in a scope that ends with it.
    fn run_for_pass(
        &mut self,
        name: &Identifier,
        value_type: ValueType,
        value: Value,
        block: &[Statement],
    ) -> Result<Flow> {
        let fitted =
            values::fit(value, value_type).map_err(|fault| get_invalid(name.span, fault))?;
        let variable = Binding::Variable {
            value_type,
            value: Some(fitted),
        };
        self.scopes.enter_block();
        self.scopes.declare(&name.name, variable);
        let flow = self.run_loop_pass(name.span, block);
        self.scopes.leave();
        flow
    }

    /// Runs the body of a loop once. What it gives is `Next` to go on with the loop, and
    /// `Break` or `End` to leave it.
    fn run_loop_pass(&mut self, span: Span, block: &[Statement]) -> Result<Flow> {
        self.count_loop_pass(span)?;
        self.loop_depth += 1;
        let flow = self.run_block(block);
        self.loop_depth -= 1;
        match flow? {
            Flow::Continue => Ok(Flow::Next),
            other => Ok(other),
        }
    }

    fn count_loop_pass(&mut self, span: Span) -> Result<()> {
        if self.loop_passes == MAX_LOOP_PASSES {
            let message = format!(
                "the loops of the program run more than {MAX_LOOP_PASSES} times: one of them may \
                 never end"
            );
            return Err(get_unsupported(span, message));
        }
        self.loop_passes += 1;
        Ok(())
    }

    fn get_loop_values(&self, values: &SetDeclaration) -> Result<Vec<Value>> {
        match values {
            SetDeclaration::RangeDefinition(range) => {
                let numbers = self.get_range_values(range, None, None)?;
                Ok(numbers.into_iter().map(Value::Integer).collect())
            }
            SetDeclaration::DiscreteSet(set) => {
                let mut members = Vec::with_capacity(set.values.len());
                for member in &set.values {
                    members.push(self.get_value(member)?);
                }
                Ok(members)
            }
            SetDeclaration::Expression(array) => refuse(array.span, "a loop over an array"),
        }
    }
}

fn get_loop_type(classical_type: &ClassicalType) -> Result<ValueType> {
    match values::get_value_type(&classical_type.kind) {
        Some(value_type) => Ok(value_type),
        None => refuse(classical_type.span, "a loop over values of this type"),
    }
}

/// A `break` ends with its loop. An `end` goes on ending the program.
fn get_flow_after_loop(flow: Flow) -> Flow {
    match flow {
        Flow::End => Flow::End,
        _ => Flow::Next,
    }
}
