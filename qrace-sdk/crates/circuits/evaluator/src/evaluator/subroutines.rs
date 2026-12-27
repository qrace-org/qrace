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

//! Subroutines: `def name(arguments) -> type { body }`, calls of them, and `return`.

use std::rc::Rc;

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{
    self, ClassicalArgument, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind,
    Identifier, QuantumArgument, Span, Statement, SubroutineArgument,
};

use crate::errors::{get_invalid, get_unsupported};
use crate::evaluator::array_arguments::{GivenArray, check_share_nothing};
use crate::evaluator::declarations::get_library_gate_message;
use crate::evaluator::quantum::get_operand;
use crate::evaluator::{Evaluator, Flow, MAX_DEPTH, Subroutine, refuse};
use crate::scopes::{Binding, Bindings, Members};
use crate::values::{self, Value};

impl Evaluator<'_> {
    /// `def name(arguments) -> return_type { body }`
    pub(super) fn define_subroutine(
        &mut self,
        name: &Identifier,
        arguments: &[SubroutineArgument],
        return_type: Option<&ClassicalType>,
        body: &[Statement],
    ) -> Result<()> {
        if !self.scopes.is_outermost() {
            let message = "subroutines are defined outside every block";
            return Err(get_invalid(name.span, message));
        }
        if self.subroutines.contains_key(&name.name) {
            let message = format!("the subroutine '{}' is defined already", name.name);
            return Err(get_invalid(name.span, message));
        }
        if self.definitions.contains_key(&name.name) {
            let message = format!("'{}' is a gate already", name.name);
            return Err(get_invalid(name.span, message));
        }
        if self.is_library_gate(&name.name) {
            let message = get_library_gate_message(&name.name);
            return Err(get_invalid(name.span, message));
        }
        if self.scopes.get(&name.name).is_some() {
            let message = format!("'{}' is declared already", name.name);
            return Err(get_invalid(name.span, message));
        }
        let subroutine = Subroutine {
            arguments: arguments.to_vec(),
            return_type: return_type.cloned(),
            body: body.to_vec(),
        };
        self.subroutines
            .insert(name.name.clone(), Rc::new(subroutine));
        Ok(())
    }

    /// The subroutine a name stands for, if the program defines one of that name.
    pub(super) fn find_subroutine(&self, name: &str) -> Option<Rc<Subroutine>> {
        // A second pointer to the subroutine, so that its body can be run while `self` is
        // changed by it.
        self.subroutines.get(name).map(Rc::clone)
    }

    /// `name(arguments);` as a statement of its own: what it returns, if anything, is dropped.
    pub(super) fn run_expression(&mut self, expression: &Expression) -> Result<()> {
        if let ExpressionKind::FunctionCall { name, arguments } = &expression.kind
            && let Some(subroutine) = self.find_subroutine(&name.name)
        {
            self.call_subroutine(expression.span, name, &subroutine, arguments)?;
            return Ok(());
        }
        self.get_value(expression)?;
        Ok(())
    }

    /// Runs the body of a subroutine with its arguments standing for what it is given, and
    /// gives what it returns. None for a subroutine that returns nothing.
    pub(super) fn call_subroutine(
        &mut self,
        span: Span,
        name: &Identifier,
        subroutine: &Subroutine,
        given: &[Expression],
    ) -> Result<Option<Value>> {
        self.check_is_outside_gates(span, "a subroutine is called")?;
        self.count_call(span)?;
        check_argument_count(name, subroutine.arguments.len(), given.len())?;
        // The arguments are worked out where the call is: the body does not see the names
        // around the call.
        let mut bindings = Bindings::new();
        let mut arrays = Vec::new();
        for (argument, given) in subroutine.arguments.iter().zip(given) {
            if let Some(array) = self.find_given_array(argument, given)? {
                arrays.push(array);
                continue;
            }
            let (name, binding) = self.bind_argument(argument, given)?;
            bindings.insert(name, binding);
        }
        check_share_nothing(&arrays)?;
        for array in &arrays {
            bindings.insert(array.argument.clone(), self.copy_given(array)?);
        }
        let (flow, left) = self.run_body(subroutine, bindings)?;
        self.copy_back(&arrays, &left);
        if flow == Flow::End {
            return self.end_program(span);
        }
        let returned = self.returned.take();
        self.fit_returned(name, subroutine.return_type.as_ref(), returned)
    }

    /// `return value;`, `return measure qubits;` or `return;`
    pub(super) fn run_return(&mut self, span: Span, value: Option<&ast::Value>) -> Result<Flow> {
        if self.call_depth == 0 {
            return Err(get_invalid(span, "a return outside a subroutine"));
        }
        self.returned = match value {
            None => None,
            Some(ast::Value::Expression(value)) => Some(self.get_value(value)?),
            Some(ast::Value::Measurement(measurement)) => {
                Some(self.measure_to_value(span, measurement, None)?)
            }
        };
        Ok(Flow::Return)
    }

    /// Ends the program from within a call, which may be in the middle of an expression: as an error
    /// that every caller passes on, and that [`Evaluator::run_program`] takes for the end it is.
    fn end_program<T>(&mut self, span: Span) -> Result<T> {
        if self.fork_depth > 0 || self.is_asking {
            let message = "an 'end' depends on a bit whose value is known only in a run";
            return Err(get_unsupported(span, message));
        }
        self.has_ended = true;
        Err(get_invalid(span, "the program has ended"))
    }

    fn count_call(&mut self, span: Span) -> Result<()> {
        if self.call_depth == MAX_DEPTH {
            let message = format!(
                "subroutines call subroutines more than {MAX_DEPTH} deep: one of them may call \
                 itself without end"
            );
            return Err(get_invalid(span, message));
        }
        if self.calls == self.limits.calls {
            let message = format!(
                "the program calls its subroutines more than {} times",
                self.limits.calls
            );
            return Err(get_unsupported(span, message));
        }
        self.calls += 1;
        Ok(())
    }

    /// The name of an argument, and what it stands for in the body: the value or the qubits
    /// the call gives it.
    fn bind_argument(
        &mut self,
        argument: &SubroutineArgument,
        given: &Expression,
    ) -> Result<(String, Binding)> {
        match argument {
            SubroutineArgument::Classical(argument) => self.bind_value(argument, given),
            SubroutineArgument::Quantum(argument) => self.bind_qubits(argument, given),
        }
    }

    /// The array a call gives an argument, if the argument is one.
    fn find_given_array(
        &mut self,
        argument: &SubroutineArgument,
        given: &Expression,
    ) -> Result<Option<GivenArray>> {
        let SubroutineArgument::Classical(argument) = argument else {
            return Ok(None);
        };
        match &argument.classical_type.kind {
            ClassicalTypeKind::ArrayReferenceType {
                base_type,
                dimensions,
            } => {
                let array = self.select_given(argument, base_type, dimensions, given)?;
                Ok(Some(array))
            }
            _ => Ok(None),
        }
    }

    /// A value is given as a copy: the body changes its own.
    fn bind_value(
        &mut self,
        argument: &ClassicalArgument,
        given: &Expression,
    ) -> Result<(String, Binding)> {
        let Some(value_type) = self.get_value_type(&argument.classical_type)? else {
            return refuse(argument.span, "an argument of this type");
        };
        let value = self.get_value(given)?;
        let value =
            values::fit(value, value_type).map_err(|fault| get_invalid(given.span, fault))?;
        let binding = Binding::Variable {
            value_type,
            value: Some(value),
        };
        Ok((argument.name.name.clone(), binding))
    }

    /// Qubits are given as themselves: a gate on the argument is a gate on them.
    fn bind_qubits(
        &mut self,
        argument: &QuantumArgument,
        given: &Expression,
    ) -> Result<(String, Binding)> {
        let name = &argument.name.name;
        let Some(operand) = get_operand(given) else {
            let message = format!("the argument '{name}' is given qubits by their name");
            return Err(get_invalid(given.span, message));
        };
        let qubits = self.select_qubits(&operand)?;
        let wanted = match &argument.size {
            Some(size) => self.get_integer(size)?,
            None => 1,
        };
        if qubits.len() as i64 != wanted {
            let message = format!(
                "the argument '{name}' takes {wanted} qubits, and is given {}",
                qubits.len()
            );
            return Err(get_invalid(given.span, message));
        }
        let members = Members {
            indices: qubits,
            is_indexed: argument.size.is_some(),
        };
        Ok((name.clone(), Binding::Qubits(members)))
    }

    /// Runs the body in a scope that has its arguments, and sees no name around the call but
    /// the constants of the program. A `break` in it leaves no loop that the call is in. Gives
    /// how the body ended, and what its names stood for then.
    fn run_body(
        &mut self,
        subroutine: &Subroutine,
        bindings: Bindings,
    ) -> Result<(Flow, Bindings)> {
        self.scopes.enter_body();
        for (name, binding) in bindings {
            self.scopes.declare(&name, binding);
        }
        let loop_depth = self.loop_depth;
        self.loop_depth = 0;
        self.call_depth += 1;
        let flow = self.run_statements(&subroutine.body);
        self.call_depth -= 1;
        self.loop_depth = loop_depth;
        let left = self.scopes.leave();
        Ok((flow?, left))
    }

    /// What a subroutine returned, as a value of the type it says it returns.
    fn fit_returned(
        &mut self,
        name: &Identifier,
        return_type: Option<&ClassicalType>,
        returned: Option<Value>,
    ) -> Result<Option<Value>> {
        let name_text = &name.name;
        let (return_type, returned) = match (return_type, returned) {
            (None, None) => return Ok(None),
            (Some(return_type), Some(returned)) => (return_type, returned),
            (None, Some(_)) => {
                let message = format!("'{name_text}' returns a value, and says it returns none");
                return Err(get_invalid(name.span, message));
            }
            (Some(_), None) => {
                let message = format!("'{name_text}' ends without the value it says it returns");
                return Err(get_invalid(name.span, message));
            }
        };
        let Some(value_type) = self.get_value_type(return_type)? else {
            return refuse(return_type.span, "a subroutine that returns this type");
        };
        let fitted =
            values::fit(returned, value_type).map_err(|fault| get_invalid(name.span, fault))?;
        Ok(Some(fitted))
    }
}

fn check_argument_count(name: &Identifier, wanted: usize, given: usize) -> Result<()> {
    if wanted == given {
        return Ok(());
    }
    let message = format!(
        "'{}' takes {wanted} arguments, and is given {given}",
        name.name
    );
    Err(get_invalid(name.span, message))
}
