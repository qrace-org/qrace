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

//! What a program is given when it is converted: the values of its inputs, and the files it
//! includes.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{
    ClassicalType, ClassicalTypeKind, IOKeyword, Identifier, Program, Span, Statement,
    StatementKind,
};
use crate::qasm::parse;
use serde::{Deserialize, Serialize};

use super::tracks::Tracks;
use super::{Converter, GATE_LIBRARIES, MAX_DEPTH, MAX_INCLUDES, Place, get_error};
use crate::schedule::device::QuantumDevice;
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::{LoopStrategy, Schedule};

/// What a program is given when it is converted. It is made with `default()` and then given
/// its fields, as more may be added.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConversionOptions {
    /// The value of each `input` of the program, by its name.
    pub inputs: BTreeMap<String, Input>,
    /// The text of each file the program includes, by the name it is included as. The gate
    /// libraries `stdgates.inc` and `qelib1.inc` are known without being given.
    pub includes: BTreeMap<String, String>,
    /// How long `1dt` is, in seconds: the time step of the hardware the program is for. A
    /// program that uses `dt` is `Unsupported` without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_step: Option<f64>,
    /// How a `for` over a range is converted whose passes differ only in what a loop of the
    /// instrument can step. It is such a loop unless this is `Unrolled`, which writes every
    /// loop out, pass after pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loop_strategy: Option<LoopStrategy>,
    /// The device the program is converted for, which says how long its gates take, for a
    /// `durationof` or a `stretch` beside them. `compile_with` sets it to the device it
    /// compiles for. Without it, what takes the duration of a gate is `Unsupported`. It is
    /// not part of the options as JSON.
    #[serde(skip)]
    pub device: Option<QuantumDevice>,
    /// Whether a gate on two qubits that no edge of `device` joins is refused already here,
    /// with its place in the program, which compiling the schedule no longer knows.
    /// `compile_with` sets it. It is not part of the options as JSON either.
    #[serde(skip)]
    pub should_check_edges: bool,
    /// The most operations the schedule may have, those inside loops, conditionals and
    /// schedules included, each counted once. A program that needs more is `Unsupported`,
    /// which is seen as it is converted: loops that are written out stop there. No limit if
    /// not given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_operations: Option<u64>,
}

impl ConversionOptions {
    /// Reads options from JSON: `{"inputs": {"theta": 0.5}, "includes": {"my.inc": "..."}}`,
    /// either of which may be left out.
    pub fn from_json(text: &str) -> Result<Self> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|error| get_unreadable(&error.to_string()))?;
        if !value.is_object() {
            return Err(get_unreadable("expected an object"));
        }
        check_input_values(&value)?;
        serde_json::from_value(value).map_err(|error| get_unreadable(&error.to_string()))
    }
}

/// The error of options that cannot be read.
fn get_unreadable(fault: &str) -> Error {
    let message = format!("the conversion options cannot be read: {fault}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// Refuses options that give an input what is not the value of one, which says more than
/// what reading them would.
fn check_input_values(options: &serde_json::Value) -> Result<()> {
    let Some(inputs) = options.get("inputs").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    for (name, value) in inputs {
        if !is_input(value) {
            let fault = format!(
                "the value of the input '{name}' is not a number, true or false, or a list of \
                 these for an array"
            );
            return Err(Error::new(ErrorKind::InvalidInput, fault));
        }
    }
    Ok(())
}

/// The value of an `input` of a program. A duration is a number of seconds, and an array is
/// a list of its elements, with a list in it for each dimension after the first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Input {
    Bool(bool),
    Integer(i64),
    Float(f64),
    Array(Vec<Input>),
}

/// Whether JSON is the value of an input: a number, true or false, or a list of these.
fn is_input(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Array(elements) => elements.iter().all(is_input),
        value => value.is_number() || value.is_boolean(),
    }
}

/// An error of a file, at the place the file is used from, that says where in the file.
///
/// `file` is none for the program itself, which a file uses a definition of.
pub(super) fn get_error_in_file(error: Error, file: Option<&str>, span: Span) -> Error {
    let mut wrapped = get_error(error.kind, span, &get_message_in_file(&error, file));
    wrapped.detail = error.detail;
    wrapped
}

fn get_message_in_file(error: &Error, file: Option<&str>) -> String {
    let place = match error.position {
        Some(position) => format!(", line {}, column {}", position.line, position.column),
        None => String::new(),
    };
    match file {
        Some(file) => format!("in '{file}'{place}: {}", error.message),
        None => format!("in the program{place}: {}", error.message),
    }
}

/// Refuses an `input` or an `include` in a block of these statements, whether or not the
/// block is done: what a program is given does not depend on what it computes.
pub(super) fn check_are_at_top(statements: &[Statement]) -> Result<()> {
    for statement in statements {
        for block in get_blocks(statement) {
            check_has_no_top(block)?;
        }
    }
    Ok(())
}

fn check_has_no_top(statements: &[Statement]) -> Result<()> {
    for statement in statements {
        let what = match &statement.kind {
            StatementKind::IODeclaration {
                io_identifier: IOKeyword::Input,
                ..
            } => Some("an 'input' declaration"),
            StatementKind::Include { .. } => Some("'include'"),
            _ => None,
        };
        if let Some(what) = what {
            return Err(get_not_at_top(statement.span, what));
        }
        for block in get_blocks(statement) {
            check_has_no_top(block)?;
        }
    }
    Ok(())
}

/// The blocks of a statement that is not a definition or a calibration.
fn get_blocks(statement: &Statement) -> Vec<&[Statement]> {
    match &statement.kind {
        StatementKind::CompoundStatement { statements }
        | StatementKind::Box {
            body: statements, ..
        }
        | StatementKind::WhileLoop {
            block: statements, ..
        }
        | StatementKind::ForInLoop {
            block: statements, ..
        } => vec![statements],
        StatementKind::BranchingStatement {
            if_block,
            else_block,
            ..
        } => vec![if_block, else_block],
        StatementKind::SwitchStatement { cases, default, .. } => {
            let blocks = cases.iter().map(|(_, block)| block).chain(default);
            blocks.map(|block| block.statements.as_slice()).collect()
        }
        _ => Vec::new(),
    }
}

fn get_not_at_top(span: Span, what: &str) -> Error {
    let message =
        format!("{what} belongs at the top of a program, outside every block and definition");
    get_error(ErrorKind::InvalidInput, span, &message)
}

/// The files that a program includes, and those that these do, as the parser read them.
pub(super) type Trees = BTreeMap<String, Result<Rc<Program>>>;

/// Parses the files that are included, before any of them is converted or read: the parser
/// then runs where little is on the stack, however deep the includes are. What is wrong with
/// a file is said where it is included.
pub(super) fn parse_includes(
    statements: &[Statement],
    includes: &BTreeMap<String, String>,
) -> Trees {
    let mut trees = Trees::new();
    let mut names = Vec::new();
    add_included_names(statements, &mut names);
    while let Some(name) = names.pop() {
        if trees.contains_key(&name) || GATE_LIBRARIES.contains(&name.as_str()) {
            continue;
        }
        let Some(text) = includes.get(&name) else {
            continue;
        };
        let tree = parse(text).map(Rc::new);
        if let Ok(tree) = &tree {
            add_included_names(&tree.statements, &mut names);
        }
        trees.insert(name, tree);
    }
    trees
}

/// The names of the files that statements include, wherever in them.
fn add_included_names(statements: &[Statement], names: &mut Vec<String>) {
    for statement in statements {
        match &statement.kind {
            StatementKind::Include { filename } => names.push(filename.clone()),
            StatementKind::CompoundStatement { statements: body }
            | StatementKind::Box { body, .. }
            | StatementKind::SubroutineDefinition { body, .. }
            | StatementKind::CalibrationDefinition { body, .. }
            | StatementKind::CalibrationStatement { body }
            | StatementKind::WhileLoop { block: body, .. }
            | StatementKind::ForInLoop { block: body, .. } => add_included_names(body, names),
            StatementKind::BranchingStatement {
                if_block,
                else_block,
                ..
            } => {
                add_included_names(if_block, names);
                add_included_names(else_block, names);
            }
            StatementKind::SwitchStatement { cases, default, .. } => {
                for (_, case) in cases {
                    add_included_names(&case.statements, names);
                }
                if let Some(default) = default {
                    add_included_names(&default.statements, names);
                }
            }
            _ => {}
        }
    }
}

/// The tree of a file that is given and included.
pub(super) fn get_tree(trees: &Trees, filename: &str) -> Result<Rc<Program>> {
    let tree = trees.get(filename);
    tree.expect("every file that is included is parsed before the program is read")
        .clone()
}

/// The error of a program that includes files too many times.
pub(super) fn get_too_many_includes(span: Span) -> Error {
    let message = format!("files that are included more than {MAX_INCLUDES} times together");
    get_error(ErrorKind::Unsupported, span, &message)
}

/// What is around what is given a duration.
pub(super) struct Untimed {
    schedule: Schedule,
    tracks: Tracks,
    id: u64,
}

impl Converter<'_> {
    /// Declares `input <type> <identifier>;`, which is a constant of the value that was
    /// given, or `output <type> <identifier>;`, which for bits is a declaration of them.
    pub(super) fn add_io(
        &mut self,
        span: Span,
        keyword: IOKeyword,
        classical_type: &ClassicalType,
        identifier: &Identifier,
    ) -> Result<()> {
        let what = match keyword {
            IOKeyword::Input => "an 'input' declaration",
            IOKeyword::Output => "an 'output' declaration",
        };
        self.check_is_at_top(span, what)?;
        self.check_is_new(identifier)?;
        if keyword == IOKeyword::Output {
            return self.add_output(classical_type, identifier);
        }
        self.add_input(classical_type, identifier)
    }

    /// Declares an input as a constant of the value that was given for it.
    fn add_input(&mut self, classical_type: &ClassicalType, identifier: &Identifier) -> Result<()> {
        let name = &identifier.name;
        let Some(input) = self.options.inputs.get(name) else {
            let message = format!("the input '{name}' is given no value");
            let detail = Detail::MissingInput { name: name.clone() };
            return Err(
                get_error(ErrorKind::InvalidInput, identifier.span, &message).with_detail(detail),
            );
        };
        self.used_inputs.insert(name.clone());
        if let ClassicalTypeKind::ArrayType {
            base_type,
            dimensions,
        } = &classical_type.kind
        {
            return self
                .variables
                .add_input_array(base_type, dimensions, identifier, input);
        }
        self.variables.add_input(classical_type, identifier, input)
    }

    /// Does the statements of a file the program includes, where it includes it.
    pub(super) fn add_include(&mut self, span: Span, filename: &str) -> Result<()> {
        self.check_is_at_top(span, "'include'")?;
        self.check_can_include(span, filename)?;
        // The error of a file is at the place that includes it, and says where in the file.
        let wrap = |error: Error| get_error_in_file(error, Some(filename), span);
        let tree = get_tree(&self.trees, filename).map_err(wrap)?;
        check_are_at_top(&tree.statements).map_err(wrap)?;
        self.included.push(filename.to_owned());
        self.include_count += 1;
        let outer = self.file.replace(Rc::from(filename));
        let result = self.add_body(&tree.statements);
        self.file = outer;
        self.included.pop();
        result.map_err(wrap)
    }

    /// Refuses a file that was not given, that is being included already, or that is too many
    /// files deep.
    fn check_can_include(&self, span: Span, filename: &str) -> Result<()> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        if !self.options.includes.contains_key(filename) {
            let message = format!(
                "the file '{filename}' is included and was not given: the files of a program \
                 are given with it, by name"
            );
            let file = filename.to_owned();
            return Err(invalid(&message).with_detail(Detail::MissingInclude { file }));
        }
        if self.included.iter().any(|open| open == filename) {
            let message = format!("the file '{filename}' is included from inside itself");
            return Err(invalid(&message));
        }
        if self.included.len() >= MAX_DEPTH {
            let message = format!("files that include one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        if self.include_count >= MAX_INCLUDES {
            return Err(get_too_many_includes(span));
        }
        Ok(())
    }

    /// Makes what is converted next be of `file`, where a subroutine or a calibration is
    /// written, and gives back the file it was of, for [`Converter::leave_file`].
    pub(super) fn enter_file(&mut self, file: Option<&Rc<str>>) -> Option<Rc<str>> {
        std::mem::replace(&mut self.file, file.cloned())
    }

    /// Comes back to the file `outer`. An error in `result` of a body that is in another file
    /// than what uses it is then at `span`, where it is used, and says where in the file.
    pub(super) fn leave_file(
        &mut self,
        span: Span,
        outer: Option<Rc<str>>,
        result: Result<()>,
    ) -> Result<()> {
        let inner = std::mem::replace(&mut self.file, outer);
        if inner == self.file {
            return result;
        }
        result.map_err(|error| get_error_in_file(error, inner.as_deref(), span))
    }

    /// Refuses a statement of the top of a program that is in a block. The parser refuses it
    /// in a branch, a loop and a definition; a block on its own it reads as the reference
    /// parser does.
    fn check_is_at_top(&self, span: Span, what: &str) -> Result<()> {
        if !self.registers.is_in_block() {
            return Ok(());
        }
        Err(get_not_at_top(span, what))
    }

    /// Declares an input that is after the `end` of a program: what a program is given does
    /// not depend on where it ends.
    pub(super) fn add_input_after_end(&mut self, statement: &Statement) -> Result<()> {
        match &statement.kind {
            StatementKind::IODeclaration {
                io_identifier: IOKeyword::Input,
                classical_type,
                identifier,
            } => self.add_io(statement.span, IOKeyword::Input, classical_type, identifier),
            // The inputs of a file that is included after the end are inputs too.
            StatementKind::Include { filename } if !GATE_LIBRARIES.contains(&&**filename) => {
                self.add_include(statement.span, filename)
            }
            _ => Ok(()),
        }
    }

    /// Refuses a time step that is not a length of time.
    pub(super) fn check_time_step(&self) -> Result<()> {
        match self.options.time_step {
            Some(time_step) if !time_step.is_finite() || time_step <= 0.0 => Err(Error::new(
                ErrorKind::InvalidInput,
                "the time step is a number of seconds above 0",
            )),
            _ => Ok(()),
        }
    }

    /// Adds the statements of a box that lasts `seconds`, as a schedule of that length.
    pub(super) fn add_timed_block(
        &mut self,
        span: Span,
        seconds: f64,
        body: &[Statement],
    ) -> Result<()> {
        // A body that has a box in it comes back here, so what there is to do before and
        // after it is in methods of its own, and the frame of this one small.
        let outer = self.open_timed(span, "box", seconds);
        let result = self.add_block(body);
        self.close_timed(outer, result)
    }

    /// Makes what is added go to a schedule of its own, of that length: it starts when every
    /// qubit it is on is free, and what follows on any of them waits for all of it. `what` is
    /// what it is called. [`Converter::close_timed`] puts it in the schedule around it.
    #[inline(never)]
    pub(super) fn open_timed(&mut self, span: Span, what: &str, seconds: f64) -> Box<Untimed> {
        let name = self.get_timed_name(span, what);
        let mut inner = Schedule::new(&name, 1);
        inner.duration = Some(seconds);
        let tracks = self.get_timed_tracks(&mut inner, seconds);
        self.boxed += self.schedule.operations.len();
        let schedule = std::mem::replace(&mut self.schedule, inner);
        let tracks = std::mem::replace(&mut self.tracks, tracks);
        self.timed_depth += 1;
        let id = self.enter_schedule();
        Box::new(Untimed {
            schedule,
            tracks,
            id,
        })
    }

    /// What the schedule of what is given a duration is called: where it is in the program.
    fn get_timed_name(&self, span: Span, what: &str) -> String {
        let name = format!(
            "{what} at line {}, column {}",
            span.start_line,
            span.start_column + 1
        );
        match &self.file {
            Some(file) => format!("{name} of {file}"),
            None => name,
        }
    }

    /// What is busy in the schedule of something that lasts `seconds`, with what holds that
    /// length added to the schedule.
    fn get_timed_tracks(&self, inner: &mut Schedule, seconds: f64) -> Tracks {
        let mut tracks = Tracks::default();
        // What a calibration does in it is of the calibration too.
        if self.tracks.is_in_unit() {
            tracks.open_unit(0);
        }
        // What holds the length: every operation of the body that starts it starts with this.
        if seconds > 0.0 {
            let idle = PulseOperation::IdlePulse { duration: seconds };
            tracks.add(inner, Some(&[]), idle);
        }
        tracks
    }

    /// Puts the schedule of its own, to which `result` was added, in the one around it.
    #[inline(never)]
    pub(super) fn close_timed(&mut self, outer: Box<Untimed>, result: Result<()>) -> Result<()> {
        let outer = *outer;
        let inner_id = std::mem::replace(&mut self.schedule_id, outer.id);
        self.timed_depth -= 1;
        let mut inner = std::mem::replace(&mut self.schedule, outer.schedule);
        let tracks = std::mem::replace(&mut self.tracks, outer.tracks);
        self.boxed -= self.schedule.operations.len();
        result?;
        self.schedule.clocks.append(&mut inner.clocks);
        let touched = tracks.get_touched();
        // One that is on no qubit holds nothing up.
        let is_on_none = touched.as_ref().is_some_and(Vec::is_empty);
        if is_on_none || inner.operations.is_empty() {
            return Ok(());
        }
        self.boxed += inner.operations.len();
        self.tracks
            .add(&mut self.schedule, touched.as_deref(), inner);
        // What is measured in it is played on after it, from where it is.
        let place = Place {
            schedule_id: outer.id,
            position: self.schedule.operations.len().saturating_sub(1),
            inner: None,
        };
        self.parents.insert(inner_id, place);
        Ok(())
    }

    /// Refuses a value that was given for an input the program does not have.
    pub(super) fn check_inputs(&self) -> Result<()> {
        let mut unused = self.options.inputs.keys();
        match unused.find(|name| !self.used_inputs.contains(*name)) {
            Some(name) => {
                let message = format!("the program has no input '{name}'");
                Err(Error::new(ErrorKind::InvalidInput, message))
            }
            None => Ok(()),
        }
    }
}
