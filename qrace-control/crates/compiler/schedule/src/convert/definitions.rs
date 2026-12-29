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

//! Gate definitions, and how a call of one expands into gates.

use qrace_control_error::{Detail, Error, ErrorKind, Result};
use qrace_control_qasm::ast::{
    GateModifierName, Identifier, Operand, QuantumGateModifier, Span, Statement, StatementKind,
};

use super::expand::{Applied, Placed};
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
        self.check_is_definable(name)?;
        check_names_are_distinct(&name.name, angles, qubits)?;
        let depth = self.get_definition_depth(name.span, body)?;
        let definition = Definition {
            angles: get_names(angles),
            qubits: get_names(qubits),
            body: body.to_vec(),
            depth,
            file: self.file.clone(),
        };
        self.definitions.insert(name.name.clone(), definition);
        Ok(())
    }

    /// Adds a gate that has modifiers, or that is made of other gates: on registers, on the
    /// qubits of each in turn.
    pub(super) fn add_expanded(&mut self, call: &Call<'_>, operands: &[Operand]) -> Result<()> {
        check_modifier_count(call.modifiers)?;
        let registers = self.get_operand_qubits(operands)?;
        let turns = get_turn_count(call, &registers)?;
        let (placed, is_made) = self.expand_in_turns(call, &registers, turns)?;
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
            let (of_modifier, others) = split_controls(call, modifier, rest, variables)?;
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
            gates = apply_modifier(call, modifier, controls, gates, variables)?;
        }
        Ok(gates)
    }

    /// Refuses a gate definition in a block, or under a name that a gate or anything else
    /// has already.
    fn check_is_definable(&self, name: &Identifier) -> Result<()> {
        let gate = name.name.as_str();
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, name.span, message);
        if self.variables.is_in_block() {
            return Err(invalid("gates are defined outside every block"));
        }
        if gate == BUILT_IN_GATE {
            let message = format!("'{gate}' is built in and cannot be defined");
            return Err(invalid(&message));
        }
        if let Some(library) = self.get_including_library(gate) {
            let message =
                format!("'{gate}' is a gate of \"{library}\", which the program includes");
            return Err(invalid(&message));
        }
        self.check_is_new(name)
    }

    /// The gate library the program includes that has a gate of the name, if one does.
    fn get_including_library(&self, gate: &str) -> Option<&'static str> {
        // `i` is built in as `id` is, and is in neither file, so a program may define it.
        let is_of_library = expand::get_counts(gate).is_some() && gate != "i";
        if !is_of_library {
            return None;
        }
        // A gate of a file the program does not include may be defined: one that is only in
        // "qelib1.inc" is often defined by a program that includes "stdgates.inc".
        let is_old_alone = expand::is_of_old_library_alone(gate);
        match (self.has_library, self.has_old_library) {
            (true, _) if !is_old_alone => Some(GATE_LIBRARIES[0]),
            (_, true) => Some(OLD_GATE_LIBRARY),
            _ => None,
        }
    }

    /// How many definitions deep a body goes, which has only gates that there are.
    fn get_definition_depth(&self, span: Span, body: &[Statement]) -> Result<usize> {
        let mut depth = 1;
        for statement in body {
            let Some((modifiers, called)) = get_body_gate(statement)? else {
                continue;
            };
            check_modifier_count(modifiers)?;
            let Some(called) = called else { continue };
            if let Some(definition) = self.definitions.get(&called.name) {
                depth = depth.max(definition.depth + 1);
            } else if expand::get_counts(&called.name).is_none() {
                return Err(get_unknown_gate(called));
            }
        }
        if depth > MAX_DEPTH {
            let message =
                format!("gate definitions that use one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        Ok(depth)
    }

    /// The qubits that each operand of a gate names.
    fn get_operand_qubits(&mut self, operands: &[Operand]) -> Result<Vec<Vec<String>>> {
        let mut registers = Vec::with_capacity(operands.len());
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        Ok(registers)
    }

    /// The gates of a call on each turn of its registers, with for each gate whether it was
    /// worked out from others rather than written.
    fn expand_in_turns(
        &self,
        call: &Call<'_>,
        registers: &[Vec<String>],
        turns: usize,
    ) -> Result<(Vec<Placed>, Vec<bool>)> {
        let mut placed = Vec::new();
        let mut is_made = Vec::new();
        for turn in 0..turns {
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
        Ok((placed, is_made))
    }

    /// What a gate without modifiers is, on `qubits`.
    fn expand_gate(
        &self,
        call: &Call<'_>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        self.work.spend(1, call.span)?;
        let Some(name) = call.name else {
            return expand_phase(call, qubits, variables);
        };
        let gate = name.name.as_str();
        let definition = self.definitions.get(gate);
        check_call_fits(call, name, definition, qubits)?;
        check_qubits_are_distinct(call.span, gate, qubits)?;
        let angles = get_angles(call.arguments, variables).map_err(|error| in_gate(error, gate))?;
        let Some(definition) = definition else {
            return Ok(expand::get_standard_gate(gate, &angles, qubits));
        };
        self.expand_defined(call, definition, angles, qubits, variables, levels)
    }

    /// What a gate that the program defines is, on `qubits`, with its `angles`.
    fn expand_defined(
        &self,
        call: &Call<'_>,
        definition: &Definition,
        angles: Vec<f64>,
        qubits: &[String],
        variables: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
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
        let expanded = self.expand_body(definition, call, qubits, &inside, levels + 1);
        // An error of a body that is in another file than what uses it says where in the file.
        let file = definition.file.as_deref();
        expanded.map_err(|error| match file == call.file {
            true => error,
            false => options::get_error_in_file(error, file, call.span),
        })
    }

    /// What the body of a gate definition is, on `qubits`, with the angles it is given.
    fn expand_body(
        &self,
        definition: &Definition,
        call: &Call<'_>,
        qubits: &[String],
        inside: &Variables,
        levels: usize,
    ) -> Result<Vec<Applied>> {
        let gate = call.get_name();
        let mut gates = Vec::new();
        for statement in &definition.body {
            let Some((inner, operands)) = get_inner_call(gate, definition, statement)? else {
                continue;
            };
            let its_qubits = get_body_qubits(gate, definition, statement.span, operands, qubits)?;
            gates.extend(self.expand(&inner, &its_qubits, inside, levels)?);
            check_gate_count(gates.len(), call.span)?;
        }
        Ok(gates)
    }
}

/// Refuses a gate definition that has one name for two of its angles and qubits.
fn check_names_are_distinct(
    gate: &str,
    angles: &[Identifier],
    qubits: &[Identifier],
) -> Result<()> {
    let mut names: Vec<&str> = Vec::new();
    for identifier in angles.iter().chain(qubits) {
        Variables::check_name(identifier)?;
        if names.contains(&identifier.name.as_str()) {
            let message = format!("the gate '{gate}' has '{}' twice", identifier.name);
            let span = identifier.span;
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        names.push(&identifier.name);
    }
    Ok(())
}

/// The modifiers and the name of the gate that a statement of a definition's body applies;
/// `gphase` has no name, and a barrier applies no gate.
fn get_body_gate(
    statement: &Statement,
) -> Result<Option<(&[QuantumGateModifier], Option<&Identifier>)>> {
    match &statement.kind {
        StatementKind::QuantumGate {
            modifiers, name, ..
        } => Ok(Some((modifiers, Some(name)))),
        StatementKind::QuantumPhase { modifiers, .. } => Ok(Some((modifiers, None))),
        StatementKind::QuantumBarrier { .. } => Ok(None),
        StatementKind::ForInLoop { .. }
        | StatementKind::WhileLoop { .. }
        | StatementKind::BranchingStatement { .. }
        | StatementKind::SwitchStatement { .. } => {
            let message = format!(
                "{} in a gate definition is not converted yet",
                get_statement_name(&statement.kind)
            );
            Err(get_error(ErrorKind::Unsupported, statement.span, &message))
        }
        _ => {
            let message = "a gate definition has only gates";
            Err(get_error(ErrorKind::InvalidInput, statement.span, message))
        }
    }
}

/// The error of a call of a gate that there is none of.
fn get_unknown_gate(called: &Identifier) -> Error {
    let message = format!("there is no gate named '{}'", called.name);
    let detail = Detail::UnknownGate {
        name: called.name.clone(),
    };
    get_error(ErrorKind::InvalidInput, called.span, &message).with_detail(detail)
}

/// The names that are written, one for each identifier.
pub(super) fn get_names(identifiers: &[Identifier]) -> Vec<String> {
    let names = identifiers.iter().map(|identifier| identifier.name.clone());
    names.collect()
}

/// How many turns a gate on registers takes: as many as its longest register has qubits.
fn get_turn_count(call: &Call<'_>, registers: &[Vec<String>]) -> Result<usize> {
    let turns = registers.iter().map(Vec::len).max().unwrap_or(1);
    let is_uneven = registers
        .iter()
        .any(|qubits| qubits.len() != turns && qubits.len() != 1);
    if !is_uneven {
        return Ok(turns);
    }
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
    Err(error.with_detail(detail))
}

/// The qubits of `qubits` that a modifier has control the gate, and the others.
// `'q`: both halves are borrowed from `qubits`, not copied.
fn split_controls<'q>(
    call: &Call<'_>,
    modifier: &QuantumGateModifier,
    qubits: &'q [String],
    variables: &Variables,
) -> Result<(&'q [String], &'q [String])> {
    let gate = call.get_name();
    let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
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
    let name = get_modifier_name(modifier.modifier);
    let count = get_control_count(name, modifier, variables)?;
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

/// How many control qubits `ctrl` or `negctrl` takes: 1 unless it says.
fn get_control_count(
    name: &str,
    modifier: &QuantumGateModifier,
    variables: &Variables,
) -> Result<usize> {
    let Some(argument) = &modifier.argument else {
        return Ok(1);
    };
    let count = usize::try_from(variables.get_integer(argument)?).unwrap_or(0);
    if count == 0 {
        let message = format!("'{name}' takes 1 control qubit or more");
        return Err(get_error(ErrorKind::InvalidInput, argument.span, &message));
    }
    Ok(count)
}

/// What a modifier makes of the gates inside it. `controls` are the qubits it has control
/// them.
fn apply_modifier(
    call: &Call<'_>,
    modifier: &QuantumGateModifier,
    controls: &[String],
    gates: Vec<Applied>,
    variables: &Variables,
) -> Result<Vec<Applied>> {
    let gates = match modifier.modifier {
        GateModifierName::Inv => expand::get_inverse(&gates),
        GateModifierName::Pow => apply_power(call, modifier, gates, variables)?,
        GateModifierName::Ctrl => add_controls(gates, controls),
        GateModifierName::Negctrl => {
            // Done if the controls are 0: flip them, and flip them back afterwards.
            let flips = expand::get_flips(controls);
            let mut flipped = flips.clone();
            flipped.extend(add_controls(gates, controls));
            flipped.extend(flips);
            flipped
        }
    };
    check_gate_count(gates.len(), call.span)?;
    Ok(gates)
}

/// The gates, each done only where every control qubit is 1.
fn add_controls(gates: Vec<Applied>, controls: &[String]) -> Vec<Applied> {
    let controlled = gates.into_iter().map(|gate| gate.get_controlled(controls));
    controlled.collect()
}

/// The gates to the power that a `pow` modifier says.
fn apply_power(
    call: &Call<'_>,
    modifier: &QuantumGateModifier,
    gates: Vec<Applied>,
    variables: &Variables,
) -> Result<Vec<Applied>> {
    let Some(argument) = &modifier.argument else {
        unreachable!("a 'pow' without an exponent is refused before this");
    };
    // A float that is a whole number is one: the gates are done that many times.
    let exponent = match variables.get_number(argument)? {
        Number::Float(exponent) if exponent.fract() == 0.0 => Number::Integer(exponent as i64),
        exponent => exponent,
    };
    match exponent {
        Number::Integer(exponent) => repeat_gates(gates, exponent, call.span),
        // One gate on one qubit is one gate to the power; anything else is worked out as a
        // matrix.
        Number::Float(exponent) => {
            if let Some(gates) = expand::get_power(&gates, exponent) {
                return Ok(gates);
            }
            power::get_power(&gates, exponent)
                .map_err(|refusal| get_power_error(call.get_name(), modifier.span, refusal))
        }
    }
}

/// The gates done `exponent` times, or their inverse if it is negative.
fn repeat_gates(gates: Vec<Applied>, exponent: i64, span: Span) -> Result<Vec<Applied>> {
    let gates = if exponent < 0 {
        expand::get_inverse(&gates)
    } else {
        gates
    };
    let times = usize::try_from(exponent.unsigned_abs()).unwrap_or(usize::MAX);
    check_gate_count(gates.len().saturating_mul(times), span)?;
    let repeated = std::iter::repeat_n(gates, times).flatten();
    Ok(repeated.collect())
}

/// The error of a power of a gate that cannot be worked out.
fn get_power_error(gate: &str, span: Span, refusal: power::Refusal) -> Error {
    let why = match refusal {
        power::Refusal::TooManyQubits => {
            format!("it is on more than {} qubits", power::MAX_QUBITS)
        }
        power::Refusal::NotWorkedOut => "its matrix was not taken apart".to_owned(),
    };
    let message =
        format!("'{gate}' to a power that is not a whole number is not converted yet: {why}");
    get_error(ErrorKind::Unsupported, span, &message)
}

/// What `gphase` is: a phase, with no qubit of its own.
fn expand_phase(call: &Call<'_>, qubits: &[String], variables: &Variables) -> Result<Vec<Applied>> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, call.span, message);
    let [argument] = call.arguments else {
        return Err(invalid("'gphase' takes 1 angle"));
    };
    if !qubits.is_empty() {
        let message = "'gphase' is on no qubit of its own, only on control qubits";
        return Err(invalid(message));
    }
    Ok(vec![Applied::Phase {
        angle: variables.get_angle(argument)?,
        controls: Vec::new(),
    }])
}

/// Refuses a call of a gate that there is not, or that takes other angles or qubits.
fn check_call_fits(
    call: &Call<'_>,
    name: &Identifier,
    definition: Option<&Definition>,
    qubits: &[String],
) -> Result<()> {
    let gate = name.name.as_str();
    let counts = match definition {
        Some(definition) => Some((definition.angles.len(), definition.qubits.len())),
        None => expand::get_counts(gate),
    };
    let Some((angle_count, qubit_count)) = counts else {
        return Err(get_unknown_gate(name));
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
    Ok(())
}

/// Refuses a gate that is on one qubit twice.
// `impl AsRef<str>`: the names may be owned or borrowed.
pub(super) fn check_qubits_are_distinct(
    span: Span,
    gate: &str,
    qubits: &[impl AsRef<str>],
) -> Result<()> {
    for (index, qubit) in qubits.iter().enumerate() {
        let qubit = qubit.as_ref();
        if qubits[..index].iter().any(|other| other.as_ref() == qubit) {
            let message = format!("'{gate}' is on one qubit twice: '{qubit}'");
            let error = get_error(ErrorKind::InvalidInput, span, &message);
            return Err(error.with_detail(get_repeated(gate, qubit)));
        }
    }
    Ok(())
}

/// The call that a statement of a definition's body is, with the qubits it names; none for a
/// statement that is no gate.
// `'a`: the call borrows the statement and the definition rather than copying them.
fn get_inner_call<'a>(
    gate: &str,
    definition: &'a Definition,
    statement: &'a Statement,
) -> Result<Option<(Call<'a>, &'a [Operand])>> {
    let (modifiers, name, arguments, qubits) = match &statement.kind {
        StatementKind::QuantumGate {
            duration: Some(duration),
            ..
        } => {
            // Its gates are done one by one wherever they can be.
            let message = format!(
                "a gate that is given a duration in the definition of '{gate}' is not converted \
                 yet where '{gate}' is worked out as one gate: with a power that is not a whole \
                 number, or more controls than a gate has"
            );
            return Err(get_error(ErrorKind::Unsupported, duration.span, &message));
        }
        StatementKind::QuantumGate {
            modifiers,
            name,
            arguments,
            qubits,
            ..
        } => (modifiers, Some(name), arguments.as_slice(), qubits),
        StatementKind::QuantumPhase {
            modifiers,
            argument,
            qubits,
        } => (modifiers, None, std::slice::from_ref(argument), qubits),
        _ => return Ok(None),
    };
    let call = Call {
        span: statement.span,
        modifiers,
        name,
        arguments,
        file: definition.file.as_deref(),
    };
    Ok(Some((call, qubits)))
}

/// Which of the gate's `qubits` the operands of a statement of its body name.
fn get_body_qubits(
    gate: &str,
    definition: &Definition,
    span: Span,
    operands: &[Operand],
    qubits: &[String],
) -> Result<Vec<String>> {
    let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let mut named = Vec::with_capacity(operands.len());
    for operand in operands {
        let Operand::Identifier(identifier) = operand else {
            return Err(invalid(span, "a qubit of a gate definition is not indexed"));
        };
        let position = definition
            .qubits
            .iter()
            .position(|qubit| *qubit == identifier.name);
        let Some(position) = position else {
            let message = format!("'{}' is not a qubit of the gate '{gate}'", identifier.name);
            return Err(invalid(identifier.span, &message));
        };
        named.push(qubits[position].clone());
    }
    Ok(named)
}

/// Refuses a gate with more modifiers than [`MAX_DEPTH`].
fn check_modifier_count(modifiers: &[QuantumGateModifier]) -> Result<()> {
    match modifiers.get(MAX_DEPTH) {
        Some(modifier) => {
            let message = format!("a gate with more than {MAX_DEPTH} modifiers");
            Err(get_error(ErrorKind::Unsupported, modifier.span, &message))
        }
        None => Ok(()),
    }
}

/// Refuses a statement that is more gates than [`MAX_GATES`].
fn check_gate_count(count: usize, span: Span) -> Result<()> {
    if count > MAX_GATES {
        let message = format!("the statement is more than {MAX_GATES} gates");
        return Err(get_error(ErrorKind::Unsupported, span, &message));
    }
    Ok(())
}

/// A modifier as it is written.
fn get_modifier_name(modifier: GateModifierName) -> &'static str {
    match modifier {
        GateModifierName::Inv => "inv",
        GateModifierName::Pow => "pow",
        GateModifierName::Ctrl => "ctrl",
        GateModifierName::Negctrl => "negctrl",
    }
}
