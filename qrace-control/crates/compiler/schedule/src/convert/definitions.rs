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

//! Gate definitions, and how a call of one expands into gates.

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    GateModifierName, Identifier, Operand, QuantumGateModifier, Span, Statement, StatementKind,
};

use super::expand::Applied;
use super::values::{Number, Value, Variables};
use super::{
    Call, Converter, Definition, GATE_LIBRARIES, MAX_DEPTH, MAX_GATES, MAX_LEVELS,
    OLD_GATE_LIBRARY, expand, get_angles, get_arity_error, get_count, get_error, get_repeated,
    get_sizes_differ, get_statement_name, get_too_deep, in_gate, merge, options, power,
};

/// The gate the language has built in, which no program defines.
const BUILT_IN_GATE: &str = "U";

impl Converter<'_> {
    /// Defines `gate name(angles) qubits { body }`.
    pub(super) fn add_definition(
        &mut self,
        name: &Identifier,
        angles: &[Identifier],
        qubits: &[Identifier],
        body: &[Statement],
    ) -> Result<()> {
        let gate = name.name.as_str();
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        if self.variables.is_in_block() {
            return Err(invalid(name.span, "gates are defined outside every block"));
        }
        if gate == BUILT_IN_GATE {
            let message = format!("'{gate}' is built in and cannot be defined");
            return Err(invalid(name.span, &message));
        }
        // A gate of a file the program does not include may be defined: one that is only in
        // "qelib1.inc" is often defined by a program that includes "stdgates.inc".
        let is_old_alone = expand::is_of_old_library_alone(gate);
        let library = match (self.has_library, self.has_old_library) {
            (true, _) if !is_old_alone => Some(GATE_LIBRARIES[0]),
            (_, true) => Some(OLD_GATE_LIBRARY),
            _ => None,
        };
        // `i` is built in as `id` is, and is in neither file, so a program may define it.
        let is_of_library = expand::get_counts(gate).is_some() && gate != "i";
        if let (Some(library), true) = (library, is_of_library) {
            let message =
                format!("'{gate}' is a gate of \"{library}\", which the program includes");
            return Err(invalid(name.span, &message));
        }
        self.check_is_new(name)?;
        let mut names: Vec<&str> = Vec::new();
        for identifier in angles.iter().chain(qubits) {
            Variables::check_name(identifier)?;
            if names.contains(&identifier.name.as_str()) {
                let message = format!("the gate '{gate}' has '{}' twice", identifier.name);
                return Err(invalid(identifier.span, &message));
            }
            names.push(&identifier.name);
        }
        let mut depth = 1;
        for statement in body {
            let (modifiers, called) = match &statement.kind {
                StatementKind::QuantumGate {
                    modifiers, name, ..
                } => (modifiers, Some(name)),
                StatementKind::QuantumPhase { modifiers, .. } => (modifiers, None),
                StatementKind::QuantumBarrier { .. } => continue,
                StatementKind::ForInLoop { .. }
                | StatementKind::WhileLoop { .. }
                | StatementKind::BranchingStatement { .. }
                | StatementKind::SwitchStatement { .. } => {
                    let message = format!(
                        "{} in a gate definition is not converted yet",
                        get_statement_name(&statement.kind)
                    );
                    return Err(get_error(ErrorKind::Unsupported, statement.span, &message));
                }
                _ => return Err(invalid(statement.span, "a gate definition has only gates")),
            };
            check_modifier_count(modifiers)?;
            let Some(called) = called else { continue };
            if let Some(definition) = self.definitions.get(&called.name) {
                depth = depth.max(definition.depth + 1);
            } else if expand::get_counts(&called.name).is_none() {
                let message = format!("there is no gate named '{}'", called.name);
                let detail = Detail::UnknownGate {
                    name: called.name.clone(),
                };
                return Err(invalid(called.span, &message).with_detail(detail));
            }
        }
        if depth > MAX_DEPTH {
            let message =
                format!("gate definitions that use one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, name.span, &message));
        }
        let get_names = |identifiers: &[Identifier]| -> Vec<String> {
            let names = identifiers.iter().map(|identifier| identifier.name.clone());
            names.collect()
        };
        let definition = Definition {
            angles: get_names(angles),
            qubits: get_names(qubits),
            body: body.to_vec(),
            depth,
            file: self.file.clone(),
        };
        self.definitions.insert(gate.to_owned(), definition);
        Ok(())
    }

    /// Adds a gate that has modifiers, or that is made of other gates: on registers, on the
    /// qubits of each in turn.
    pub(super) fn add_expanded(&mut self, call: &Call<'_>, operands: &[Operand]) -> Result<()> {
        check_modifier_count(call.modifiers)?;
        let mut registers = Vec::with_capacity(operands.len());
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let count = registers.iter().map(Vec::len).max().unwrap_or(1);
        if registers
            .iter()
            .any(|qubits| qubits.len() != count && qubits.len() != 1)
        {
            let sizes: Vec<String> = registers
                .iter()
                .map(|qubits| qubits.len().to_string())
                .collect();
            let message = format!(
                "'{}' is on registers of {} qubits; they have as many, or one qubit",
                call.get_name(),
                sizes.join(" and ")
            );
            let sizes = registers.iter().map(|qubits| qubits.len());
            let detail = get_sizes_differ(call.get_name(), sizes);
            let error = get_error(ErrorKind::InvalidInput, call.span, &message);
            return Err(error.with_detail(detail));
        }
        let mut placed = Vec::new();
        let mut is_made = Vec::new();
        for turn in 0..count {
            // One qubit goes with each qubit of the registers beside it.
            let qubits: Vec<String> = registers
                .iter()
                .map(|qubits| qubits[turn % qubits.len()].clone())
                .collect();
            for gate in self.expand(call, &qubits, &self.variables, self.levels)? {
                if !expand::add_gates(&gate, &mut placed, MAX_GATES) {
                    // More than the limit, however many more there would be.
                    check_gate_count(MAX_GATES + 1, call.span)?;
                }
                is_made.resize(placed.len(), !gate.is_written());
            }
        }
        self.work.spend(placed.len() as u64, call.span)?;
        for (gate, qubits) in merge::merge(placed, &is_made) {
            self.tracks.add(&mut self.schedule, Some(&qubits), gate);
        }
        Ok(())
    }

    /// What a gate with its modifiers is, on `qubits`: the control qubits of its first
    /// modifier first, and those of the gate itself last. `levels` is how deep it is.
    ///
    /// The modifiers are gone through one after another, not one inside another: what the
    /// stack takes does not grow with them.
    pub(super) fn expand(
        &self,
        call: &Call<'_>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        // From the first modifier in, what each takes of the qubits.
        let mut rest = qubits;
        let mut controls = Vec::with_capacity(call.modifiers.len());
        for modifier in call.modifiers {
            let (of_modifier, others) = self.split_controls(call, modifier, rest, variables)?;
            controls.push(of_modifier);
            rest = others;
        }
        let inner = Call {
            modifiers: &[],
            ..*call
        };
        let mut gates = self.expand_gate(&inner, rest, variables, levels)?;
        // And from the last one out, what each does to the gates.
        for (modifier, controls) in call.modifiers.iter().zip(controls).rev() {
            gates = self.apply_modifier(call, modifier, controls, gates, variables)?;
        }
        Ok(gates)
    }

    /// The qubits of `qubits` that a modifier has control the gate, and the others.
    pub(super) fn split_controls<'q>(
        &self,
        call: &Call<'_>,
        modifier: &QuantumGateModifier,
        qubits: &'q [String],
        variables: &Variables,
    ) -> Result<(&'q [String], &'q [String])> {
        let gate = call.get_name();
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let name = get_modifier_name(modifier.modifier);
        match modifier.modifier {
            GateModifierName::Inv => return Ok((&[], qubits)),
            GateModifierName::Pow => {
                if modifier.argument.is_none() {
                    return Err(invalid(modifier.span, "'pow' takes an exponent"));
                }
                return Ok((&[], qubits));
            }
            GateModifierName::Ctrl | GateModifierName::Negctrl => {}
        }
        let count = match &modifier.argument {
            None => 1,
            Some(argument) => {
                let count = usize::try_from(variables.get_integer(argument)?).unwrap_or(0);
                if count == 0 {
                    let message = format!("'{name}' takes 1 control qubit or more");
                    return Err(invalid(argument.span, &message));
                }
                count
            }
        };
        if qubits.len() < count {
            let message = format!(
                "'{name}' needs {}; '{gate}' is on {}",
                get_count(count, "control qubit", "control qubits"),
                get_count(qubits.len(), "qubit", "qubits")
            );
            return Err(invalid(modifier.span, &message));
        }
        let (controls, others) = qubits.split_at(count);
        if let Some(twice) = controls.iter().find(|control| others.contains(control)) {
            let message = format!("'{gate}' is on one qubit twice: '{twice}'");
            return Err(invalid(call.span, &message).with_detail(get_repeated(gate, twice)));
        }
        Ok((controls, others))
    }

    /// What a modifier makes of the gates inside it. `controls` are the qubits it has control
    /// them.
    pub(super) fn apply_modifier(
        &self,
        call: &Call<'_>,
        modifier: &QuantumGateModifier,
        controls: &[String],
        gates: Vec<Applied>,
        variables: &Variables,
    ) -> Result<Vec<Applied>> {
        let gate = call.get_name();
        let gates = match modifier.modifier {
            GateModifierName::Inv => expand::get_inverse(&gates),
            GateModifierName::Pow => {
                let Some(argument) = &modifier.argument else {
                    unreachable!("a 'pow' without an exponent is refused before this");
                };
                // A float that is a whole number is one: the gates are done that many times.
                let exponent = match variables.get_number(argument)? {
                    Number::Float(exponent) if exponent.fract() == 0.0 => {
                        Number::Integer(exponent as i64)
                    }
                    exponent => exponent,
                };
                match exponent {
                    Number::Integer(exponent) => {
                        let gates = if exponent < 0 {
                            expand::get_inverse(&gates)
                        } else {
                            gates
                        };
                        let times = usize::try_from(exponent.unsigned_abs()).unwrap_or(usize::MAX);
                        check_gate_count(gates.len().saturating_mul(times), call.span)?;
                        let repeated = std::iter::repeat_n(gates, times).flatten();
                        repeated.collect()
                    }
                    // One gate on one qubit is one gate to the power; anything else is
                    // worked out as a matrix.
                    Number::Float(exponent) => match expand::get_power(&gates, exponent) {
                        Some(gates) => gates,
                        None => power::get_power(&gates, exponent).map_err(|refusal| {
                            let why = match refusal {
                                power::Refusal::TooManyQubits => {
                                    format!("it is on more than {} qubits", power::MAX_QUBITS)
                                }
                                power::Refusal::NotWorkedOut => {
                                    "its matrix was not taken apart".to_owned()
                                }
                            };
                            let message = format!(
                                "'{gate}' to a power that is not a whole number is not converted \
                                 yet: {why}"
                            );
                            get_error(ErrorKind::Unsupported, modifier.span, &message)
                        })?,
                    },
                }
            }
            GateModifierName::Ctrl | GateModifierName::Negctrl => {
                let controlled = gates.into_iter().map(|gate| gate.get_controlled(controls));
                if modifier.modifier == GateModifierName::Ctrl {
                    controlled.collect()
                } else {
                    // Done if the controls are 0: flip them, and flip them back afterwards.
                    let flips = expand::get_flips(controls);
                    let flipped = flips.iter().cloned().chain(controlled).chain(flips.clone());
                    flipped.collect()
                }
            }
        };
        check_gate_count(gates.len(), call.span)?;
        Ok(gates)
    }

    /// What a gate without modifiers is, on `qubits`.
    pub(super) fn expand_gate(
        &self,
        call: &Call<'_>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        self.work.spend(1, call.span)?;
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(name) = call.name else {
            let [argument] = call.arguments else {
                return Err(invalid(call.span, "'gphase' takes 1 angle"));
            };
            if !qubits.is_empty() {
                let message = "'gphase' is on no qubit of its own, only on control qubits";
                return Err(invalid(call.span, message));
            }
            return Ok(vec![Applied::Phase {
                angle: variables.get_angle(argument)?,
                controls: Vec::new(),
            }]);
        };
        let gate = name.name.as_str();
        let definition = self.definitions.get(gate);
        let counts = match definition {
            Some(definition) => Some((definition.angles.len(), definition.qubits.len())),
            None => expand::get_counts(gate),
        };
        let Some((angle_count, qubit_count)) = counts else {
            let message = format!("there is no gate named '{gate}'");
            let detail = Detail::UnknownGate {
                name: gate.to_owned(),
            };
            return Err(invalid(name.span, &message).with_detail(detail));
        };
        let get_wrong = |message: &str| {
            let takes = (angle_count, qubit_count);
            let given = (call.arguments.len(), qubits.len());
            get_arity_error(name.span, gate, takes, given, message)
        };
        if call.arguments.len() != angle_count {
            let message = format!(
                "'{gate}' takes {}, not {}",
                get_count(angle_count, "angle", "angles"),
                call.arguments.len()
            );
            return Err(get_wrong(&message));
        }
        if qubits.len() != qubit_count {
            let message = format!(
                "'{gate}' is on {}, not on {}",
                get_count(qubit_count, "qubit", "qubits"),
                qubits.len()
            );
            return Err(get_wrong(&message));
        }
        let is_twice = |(index, qubit): &(usize, &String)| qubits[..*index].contains(qubit);
        if let Some((_, twice)) = qubits.iter().enumerate().find(is_twice) {
            let message = format!("'{gate}' is on one qubit twice: '{twice}'");
            return Err(invalid(call.span, &message).with_detail(get_repeated(gate, twice)));
        }
        let angles = get_angles(call.arguments, variables).map_err(|error| in_gate(error, gate))?;
        let Some(definition) = definition else {
            return Ok(expand::get_standard_gate(gate, &angles, qubits));
        };
        let values = definition
            .angles
            .iter()
            .cloned()
            .zip(angles.into_iter().map(Value::Float));
        let inside = variables.get_for_gate(values.collect(), !self.pulses.bodies.is_empty());
        // How deep definitions are when they are done is not only how deep they were when
        // they were defined: a body may name a gate that is defined after it.
        if levels >= MAX_LEVELS {
            return Err(get_too_deep(call.span));
        }
        // An error of a body that is in another file than what uses it says where in the file.
        let file = definition.file.as_deref();
        self.expand_body(gate, definition, call, qubits, &inside, levels + 1)
            .map_err(|error| match file == call.file {
                true => error,
                false => options::get_error_in_file(error, file, call.span),
            })
    }

    /// What the body of a gate definition is, on `qubits`, with the angles it is given.
    pub(super) fn expand_body(
        &self,
        gate: &str,
        definition: &Definition,
        call: &Call<'_>,
        qubits: &[String],
        inside: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let mut gates = Vec::new();
        for statement in &definition.body {
            let (inner, operands) = match &statement.kind {
                StatementKind::QuantumGate {
                    duration: Some(duration),
                    ..
                } => {
                    // Its gates are done one by one wherever they can be.
                    let message = format!(
                        "a gate that is given a duration in the definition of '{gate}' is \
                         not converted yet where '{gate}' is worked out as one gate: with a \
                         power that is not a whole number, or more controls than a gate has"
                    );
                    return Err(get_error(ErrorKind::Unsupported, duration.span, &message));
                }
                StatementKind::QuantumGate {
                    modifiers,
                    name,
                    arguments,
                    qubits,
                    ..
                } => {
                    let inner = Call {
                        span: statement.span,
                        modifiers,
                        name: Some(name),
                        arguments,
                        file: definition.file.as_deref(),
                    };
                    (inner, qubits)
                }
                StatementKind::QuantumPhase {
                    modifiers,
                    argument,
                    qubits,
                } => {
                    let inner = Call {
                        span: statement.span,
                        modifiers,
                        name: None,
                        arguments: std::slice::from_ref(argument),
                        file: definition.file.as_deref(),
                    };
                    (inner, qubits)
                }
                _ => continue,
            };
            let mut its_qubits = Vec::with_capacity(operands.len());
            for operand in operands {
                let Operand::Identifier(identifier) = operand else {
                    let message = "a qubit of a gate definition is not indexed";
                    return Err(invalid(statement.span, message));
                };
                let position = definition
                    .qubits
                    .iter()
                    .position(|qubit| *qubit == identifier.name);
                let Some(position) = position else {
                    let message =
                        format!("'{}' is not a qubit of the gate '{gate}'", identifier.name);
                    return Err(invalid(identifier.span, &message));
                };
                its_qubits.push(qubits[position].clone());
            }
            gates.extend(self.expand(&inner, &its_qubits, inside, levels)?);
            check_gate_count(gates.len(), call.span)?;
        }
        Ok(gates)
    }
}

fn check_modifier_count(modifiers: &[QuantumGateModifier]) -> Result<()> {
    match modifiers.get(MAX_DEPTH) {
        Some(modifier) => {
            let message = format!("a gate with more than {MAX_DEPTH} modifiers");
            Err(get_error(ErrorKind::Unsupported, modifier.span, &message))
        }
        None => Ok(()),
    }
}

fn check_gate_count(count: usize, span: Span) -> Result<()> {
    if count > MAX_GATES {
        let message = format!("the statement is more than {MAX_GATES} gates");
        return Err(get_error(ErrorKind::Unsupported, span, &message));
    }
    Ok(())
}

fn get_modifier_name(modifier: GateModifierName) -> &'static str {
    match modifier {
        GateModifierName::Inv => "inv",
        GateModifierName::Pow => "pow",
        GateModifierName::Ctrl => "ctrl",
        GateModifierName::Negctrl => "negctrl",
    }
}
