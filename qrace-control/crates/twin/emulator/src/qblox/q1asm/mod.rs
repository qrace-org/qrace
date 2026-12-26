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

//! The assembler of an emulated cluster: the text of a Q1 program, to the instructions a
//! sequencer runs.
//!
//! It takes and refuses what the assembler of qblox-instruments does, in its four passes: every
//! line is read, then matched to an instruction, then every label is given its address, then
//! every value is held to its range. A pass that finds errors reports all of them, and ends the
//! assembly.

mod parse;
mod table;

use std::collections::BTreeMap;
use std::fmt::Write;

use parse::{Argument, ArgumentValue, Call, Statement, get_lines, parse_line};
use table::DEFINITIONS;

/// How many instructions a sequencer holds.
pub const MAX_INSTRUCTION_COUNT: usize = 16384;
/// How many instructions a sequencer of a module that reads out holds.
pub const MAX_READOUT_INSTRUCTION_COUNT: usize = 12288;
/// The name the log gives the program, as that of the file a cluster assembles.
const SOURCE_NAME: &str = "program.q1asm";
const STOP: &str = "stop";
const DUPLICATE_LABEL: &str = "Duplicate address label";
/// How many spaces a tab is written as in a log.
const TAB_WIDTH: usize = 4;

/// An assembled program: its instructions, each at the address that is its index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

/// One instruction as a sequencer runs it. An instruction of a program may be assembled to
/// another, or to several: a `loop` is a `sub` and a `jnz`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub mnemonic: &'static str,
    pub operands: Vec<Operand>,
    /// The line of the program it was assembled from, 1 for the first.
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Register(u8),
    /// A negative value is its two's complement in the bits of its field: 16 for a gain.
    Immediate(u32),
}

/// What an assembly was refused for, and where: a line counted from 1 and a column from 0.
///
/// A label given twice is two errors, one after the other: where it was first given, and where
/// it was given again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssemblyError {
    /// None for an error of the whole program.
    pub line: Option<usize>,
    /// None for an error of the whole program, and for one of the address of a label.
    pub column: Option<usize>,
    /// How many characters from the column on are in error.
    pub width: usize,
    /// Its first line is the error; a second one says what would have been taken.
    pub message: String,
}

/// One instruction of Q1ASM, in each form it is written in.
pub(crate) struct Definition {
    pub(crate) mnemonic: &'static str,
    pub(crate) forms: &'static [Form],
}

/// One way to write an instruction: the arguments it takes, and what it is assembled to.
pub(crate) struct Form {
    pub(crate) parameters: &'static [Parameter],
    pub(crate) emits: &'static [Emit],
}

/// One argument of a form. An error of its range names the instruction it is assembled to,
/// `owner`, and its place among that one's arguments, `position`, counted from 1.
pub(crate) struct Parameter {
    pub(crate) kind: Kind,
    pub(crate) owner: &'static str,
    pub(crate) position: usize,
    pub(crate) field: &'static str,
    pub(crate) min: i64,
    pub(crate) max: i64,
    /// The bits a value is kept in: a negative one is its two's complement in as many.
    pub(crate) mask: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Register,
    /// A number, or the address of a label.
    Immediate,
}

pub(crate) struct Emit {
    pub(crate) mnemonic: &'static str,
    pub(crate) values: &'static [Value],
}

/// Where an operand of an assembled instruction comes from.
pub(crate) enum Value {
    /// The argument of that index, as it is.
    Argument(usize),
    Constant(u32),
    /// Several arguments in one value: `base`, plus each `(argument, shift)` shifted left.
    Packed {
        base: u32,
        parts: &'static [(usize, u32)],
    },
}

/// A call of a program with the form it matched, and the address of what it is assembled to.
///
/// The `'a` says it borrows the call from the lines that were read.
struct Matched<'a> {
    line: usize,
    call: &'a Call,
    form: &'static Form,
    address: usize,
}

/// Where a label is given, and the address it stands for.
struct Place {
    line: usize,
    column: usize,
    address: usize,
}

/// Errors that are reported together, with the line they are sorted by.
type ErrorGroup = (usize, Vec<AssemblyError>);

/// Assembles a program for a sequencer that holds `max_instruction_count` instructions.
pub fn assemble(source: &str, max_instruction_count: usize) -> Result<Program, Vec<AssemblyError>> {
    // `?` returns the errors of a pass at once, so that the passes after it do not run.
    let statements = read_statements(source)?;
    check_instructions(&statements)?;
    let calls = get_matched_calls(&statements);
    let labels = get_label_addresses(&statements, &calls)?;
    get_program(&calls, &labels, max_instruction_count)
}

/// A program as the assembler of qblox-instruments dumps it: `3: jnz 0x1`.
pub fn get_listing(program: &Program) -> Vec<String> {
    program
        .instructions
        .iter()
        .enumerate()
        .map(|(address, instruction)| get_listing_line(address, instruction))
        .collect()
}

/// The log of a refused assembly, as the assembler of qblox-instruments writes it: each error
/// with its line of the program, and a mark under what is in error.
pub fn get_log(source: &str, errors: &[AssemblyError]) -> String {
    let lines = get_lines(source);
    // A label given twice is one error of two places.
    let pair_count = errors.iter().filter(|error| is_duplicate(error)).count() / 2;
    let mut log = format!(
        "assembler failed with {} errors:\n",
        errors.len() - pair_count
    );
    let mut is_first_of_pair = false;
    for error in errors {
        is_first_of_pair = is_duplicate(error) && !is_first_of_pair;
        let text = match error.line {
            Some(line) => lines.get(line - 1).copied().unwrap_or_default(),
            None => "",
        };
        add_log_entry(&mut log, error, text, is_first_of_pair);
    }
    log
}

/// Whether an error is one of the two of a label given twice.
fn is_duplicate(error: &AssemblyError) -> bool {
    error.message.starts_with(DUPLICATE_LABEL)
}

/// Writes one error into a log, with `text` its line of the program.
fn add_log_entry(log: &mut String, error: &AssemblyError, text: &str, is_first_of_pair: bool) {
    let message = &error.message;
    // The result is dropped: writing into a `String` cannot fail.
    let _ = match (error.line, error.column) {
        (Some(line), Some(column)) => {
            let marked = get_marked_text(text, column, error.width);
            // The error of a label ends in a full stop, and is set apart from the colon.
            let space = if message.ends_with('.') { " " } else { "" };
            let end = if is_first_of_pair { "" } else { "\n" };
            writeln!(
                log,
                "{SOURCE_NAME}:{line}:{column}: {message}{space}: \n{marked}{end}"
            )
        }
        (Some(line), None) => writeln!(log, "{SOURCE_NAME}:{line}: {message}: {text}"),
        _ => writeln!(log, "{message}"),
    };
}

/// A line of the program, and under it a mark of `width` characters from `column` on.
fn get_marked_text(text: &str, column: usize, width: usize) -> String {
    // A tab is written as four spaces, and the mark is moved to match.
    let before = text.as_bytes().get(..column).unwrap_or(text.as_bytes());
    let tab_count = before.iter().filter(|byte| **byte == b'\t').count();
    let indent = column + tab_count * (TAB_WIDTH - 1);
    let mark = "-".repeat(indent) + &"^".repeat(width.max(1));
    let text = text.replace('\t', &" ".repeat(TAB_WIDTH));
    format!("{text}\n{mark}")
}

/// Reads every line, and reports each one that cannot be read.
fn read_statements(source: &str) -> Result<Vec<Statement>, Vec<AssemblyError>> {
    let mut statements = Vec::new();
    let mut errors = Vec::new();
    for (index, text) in get_lines(source).into_iter().enumerate() {
        match parse_line(index + 1, text) {
            Ok(statement) => statements.push(statement),
            Err(error) => errors.push(error),
        }
    }
    if errors.is_empty() {
        Ok(statements)
    } else {
        Err(errors)
    }
}

/// Reports each line that is no instruction.
fn check_instructions(statements: &[Statement]) -> Result<(), Vec<AssemblyError>> {
    let errors: Vec<AssemblyError> = statements.iter().filter_map(get_unknown_error).collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The error of a call that no instruction has the name of, or none in the form it is written in.
fn get_unknown_error(statement: &Statement) -> Option<AssemblyError> {
    // `?` gives `None`, no error, for a line without an instruction.
    let call = statement.call.as_ref()?;
    let Some(definition) = get_definition(&call.mnemonic) else {
        return Some(AssemblyError {
            line: Some(statement.line),
            column: Some(call.column),
            width: call.mnemonic.len(),
            message: format!("Syntax error: instruction '{}' not found", call.mnemonic),
        });
    };
    if get_form(definition, &call.arguments).is_some() {
        return None;
    }
    let supported: Vec<String> = definition.forms.iter().map(get_signature).collect();
    let written: Vec<String> = call.arguments.iter().map(get_argument_text).collect();
    Some(AssemblyError {
        line: Some(statement.line),
        column: Some(call.arguments_column),
        width: call.arguments_width,
        message: format!(
            "Syntax error: Instruction \"{}\" does not support argument signature \"{}\"\n\
             Supported signatures: {}",
            call.mnemonic,
            written.join(","),
            supported.join(" ")
        ),
    })
}

/// A form as the assembler writes it: the kinds of its arguments, in quotes.
fn get_signature(form: &Form) -> String {
    let kinds: Vec<&str> = form
        .parameters
        .iter()
        .map(|parameter| get_kind_text(parameter.kind))
        .collect();
    format!("\"{}\"", kinds.join(","))
}

/// Gives every call the address of the first instruction it is assembled to.
fn get_matched_calls(statements: &[Statement]) -> Vec<Matched<'_>> {
    let mut calls = Vec::new();
    let mut address = 0;
    for statement in statements {
        let Some(call) = &statement.call else {
            continue;
        };
        // Every call has a definition and a form: `check_instructions` saw to it.
        let Some(definition) = get_definition(&call.mnemonic) else {
            continue;
        };
        let Some(form) = get_form(definition, &call.arguments) else {
            continue;
        };
        calls.push(Matched {
            line: statement.line,
            call,
            form,
            address,
        });
        address += form.emits.len();
    }
    calls
}

/// The address of every label: that of the next instruction after it, or of the end of the
/// program.
fn get_label_addresses(
    statements: &[Statement],
    calls: &[Matched<'_>],
) -> Result<BTreeMap<String, usize>, Vec<AssemblyError>> {
    let places = get_label_places(statements, calls);
    let mut groups = get_duplicate_errors(&places);
    groups.extend(get_unresolved_errors(calls, &places));
    if !groups.is_empty() {
        groups.sort_by_key(|(line, _)| *line);
        let mut errors = Vec::new();
        for (_, group) in groups {
            errors.extend(group);
        }
        return Err(errors);
    }
    let mut addresses = BTreeMap::new();
    for (name, places) in places {
        addresses.insert(name.to_owned(), places[0].address);
    }
    Ok(addresses)
}

/// Where each label is given, in the order of the lines.
fn get_label_places<'a>(
    statements: &'a [Statement],
    calls: &[Matched<'_>],
) -> BTreeMap<&'a str, Vec<Place>> {
    let end = match calls.last() {
        Some(last) => last.address + last.form.emits.len(),
        None => 0,
    };
    let mut places: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
    for statement in statements {
        let Some(label) = &statement.label else {
            continue;
        };
        let next_call = calls.iter().find(|call| call.line >= statement.line);
        let address = next_call.map_or(end, |call| call.address);
        places.entry(&label.name).or_default().push(Place {
            line: statement.line,
            column: label.column,
            address,
        });
    }
    places
}

/// The errors of the labels that are given again: each is where the label was first given and
/// where it is given again, sorted by the first.
fn get_duplicate_errors(places: &BTreeMap<&str, Vec<Place>>) -> Vec<ErrorGroup> {
    let mut groups = Vec::new();
    for (name, places) in places {
        let get_error = |place: &Place| AssemblyError {
            line: Some(place.line),
            column: Some(place.column),
            width: name.len(),
            message: format!("{DUPLICATE_LABEL}: {name}."),
        };
        let first = &places[0];
        for later in &places[1..] {
            groups.push((first.line, vec![get_error(first), get_error(later)]));
        }
    }
    groups
}

/// The errors of the arguments that name a label that is not given.
fn get_unresolved_errors(
    calls: &[Matched<'_>],
    places: &BTreeMap<&str, Vec<Place>>,
) -> Vec<ErrorGroup> {
    let mut groups = Vec::new();
    for matched in calls {
        for argument in &matched.call.arguments {
            if let ArgumentValue::Label { name, column } = &argument.value
                && !places.contains_key(name.as_str())
            {
                // The name is marked, not the `@` before it.
                let error = AssemblyError {
                    line: Some(matched.line),
                    column: Some(*column),
                    width: name.len(),
                    message: format!("Unresolved address label: {name}."),
                };
                groups.push((matched.line, vec![error]));
            }
        }
    }
    groups
}

/// Holds every value to its range, and makes the instructions.
fn get_program(
    calls: &[Matched<'_>],
    labels: &BTreeMap<String, usize>,
    max_instruction_count: usize,
) -> Result<Program, Vec<AssemblyError>> {
    let count: usize = calls.iter().map(|matched| matched.form.emits.len()).sum();
    let mut instructions = Vec::with_capacity(count);
    let mut errors = Vec::new();
    for matched in calls {
        let values: Vec<i128> = matched
            .call
            .arguments
            .iter()
            .map(|argument| get_argument_value(argument, labels))
            .collect();
        errors.extend(get_range_errors(matched, &values, max_instruction_count));
        instructions.extend(matched.form.emits.iter().map(|emit| Instruction {
            mnemonic: emit.mnemonic,
            operands: get_operands(emit, matched.form, &values),
            line: matched.line,
        }));
    }
    // A program that is too long is said last, after every value out of its range.
    if count > max_instruction_count {
        errors.push(AssemblyError {
            line: None,
            column: None,
            width: 0,
            message: format!(
                "Program too long ({count}). Maximum {max_instruction_count} instructions"
            ),
        });
    }
    if errors.is_empty() {
        Ok(Program { instructions })
    } else {
        Err(errors)
    }
}

/// The values of a call that are out of their range: the first of each instruction it is
/// assembled to. An instruction after the first one too many is not checked.
fn get_range_errors(
    matched: &Matched<'_>,
    values: &[i128],
    max_instruction_count: usize,
) -> Vec<AssemblyError> {
    let mut errors = Vec::new();
    for index in 0..matched.form.emits.len() {
        if matched.address + index > max_instruction_count {
            break;
        }
        if let Some(error) = get_range_error(matched, values, index) {
            errors.push(error);
        }
    }
    errors
}

/// The first value out of its range among those of one instruction a call is assembled to.
fn get_range_error(
    matched: &Matched<'_>,
    values: &[i128],
    emit_index: usize,
) -> Option<AssemblyError> {
    let arguments = matched.call.arguments.iter().zip(values);
    for ((argument, value), parameter) in arguments.zip(matched.form.parameters) {
        if get_emit_index(matched.form.emits, parameter) != emit_index {
            continue;
        }
        if *value < i128::from(parameter.min) || *value > i128::from(parameter.max) {
            // The address of a label is in no column of the program.
            let column = match argument.value {
                ArgumentValue::Label { .. } => None,
                _ => Some(argument.column),
            };
            return Some(AssemblyError {
                line: Some(matched.line),
                column,
                width: argument.width,
                message: format!(
                    "Syntax error: Instruction {} argument {} ({}) value: {value} out of range \
                     ({},{})",
                    parameter.owner,
                    parameter.position,
                    parameter.field,
                    parameter.min,
                    parameter.max
                ),
            });
        }
    }
    None
}

/// Which of the instructions of a form a value is of: the one it is named after, or the only one.
fn get_emit_index(emits: &[Emit], parameter: &Parameter) -> usize {
    let index = emits
        .iter()
        .position(|emit| emit.mnemonic == parameter.owner);
    index.unwrap_or_default()
}

/// The operands of one assembled instruction.
fn get_operands(emit: &Emit, form: &Form, values: &[i128]) -> Vec<Operand> {
    emit.values
        .iter()
        .map(|value| get_operand(value, form, values))
        .collect()
}

/// One operand, made of the values of the arguments of a call.
fn get_operand(value: &Value, form: &Form, values: &[i128]) -> Operand {
    match value {
        Value::Argument(index) => match form.parameters[*index].kind {
            Kind::Register => Operand::Register(values[*index] as u8),
            Kind::Immediate => {
                Operand::Immediate(values[*index] as u32 & form.parameters[*index].mask)
            }
        },
        Value::Constant(constant) => Operand::Immediate(*constant),
        Value::Packed { base, parts } => {
            let mut packed = *base;
            for (index, shift) in *parts {
                packed = packed.wrapping_add((values[*index] as u32) << shift);
            }
            Operand::Immediate(packed)
        }
    }
}

/// The instruction of a name.
fn get_definition(mnemonic: &str) -> Option<&'static Definition> {
    DEFINITIONS
        .iter()
        .find(|definition| definition.mnemonic == mnemonic)
}

/// The form of an instruction that takes these arguments.
fn get_form(definition: &'static Definition, arguments: &[Argument]) -> Option<&'static Form> {
    definition
        .forms
        .iter()
        .find(|form| is_written_as(form, arguments))
}

/// Whether arguments are of the number and the kinds a form takes.
fn is_written_as(form: &Form, arguments: &[Argument]) -> bool {
    if form.parameters.len() != arguments.len() {
        return false;
    }
    let mut pairs = form.parameters.iter().zip(arguments);
    pairs.all(|(parameter, argument)| Some(parameter.kind) == get_kind(argument))
}

/// The kind of an argument; none for a register of another letter than `R`.
fn get_kind(argument: &Argument) -> Option<Kind> {
    match argument.value {
        ArgumentValue::Register(_) => Some(Kind::Register),
        ArgumentValue::Immediate(_) | ArgumentValue::Label { .. } => Some(Kind::Immediate),
        ArgumentValue::Other(_) => None,
    }
}

/// A kind as the assembler writes it in a form: `R#` for a register and `#` for a number.
fn get_kind_text(kind: Kind) -> &'static str {
    match kind {
        Kind::Register => "R#",
        Kind::Immediate => "#",
    }
}

/// The kind of an argument as it is written, whether an instruction takes it or not.
fn get_argument_text(argument: &Argument) -> String {
    match (&argument.value, get_kind(argument)) {
        (_, Some(kind)) => get_kind_text(kind).to_owned(),
        (ArgumentValue::Other(letter), None) => format!("{letter}#"),
        _ => String::new(),
    }
}

/// The number an argument stands for: of a label, its address.
fn get_argument_value(argument: &Argument, labels: &BTreeMap<String, usize>) -> i128 {
    match &argument.value {
        ArgumentValue::Register(value) | ArgumentValue::Immediate(value) => *value,
        ArgumentValue::Label { name, .. } => labels.get(name).map_or(0, |address| *address as i128),
        ArgumentValue::Other(_) => 0,
    }
}

/// The dump leaves out the status a `stop` ends with if it is 0.
fn is_left_out(instruction: &Instruction, operand: &Operand) -> bool {
    instruction.mnemonic == STOP && *operand == Operand::Immediate(0)
}

/// One instruction as the dump writes it.
fn get_listing_line(address: usize, instruction: &Instruction) -> String {
    let mut operands = Vec::new();
    for operand in &instruction.operands {
        if !is_left_out(instruction, operand) {
            operands.push(get_operand_text(operand));
        }
    }
    let separator = if operands.is_empty() { "" } else { " " };
    format!(
        "{address}: {}{separator}{}",
        instruction.mnemonic,
        operands.join(", ")
    )
}

/// An operand as the dump writes it.
fn get_operand_text(operand: &Operand) -> String {
    match operand {
        Operand::Register(register) => format!("R{register}"),
        Operand::Immediate(value) => format!("{value:#x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_messages(source: &str) -> Vec<(Option<usize>, Option<usize>, String)> {
        let errors = assemble(source, MAX_INSTRUCTION_COUNT).unwrap_err();
        errors
            .into_iter()
            .map(|error| (error.line, error.column, error.message))
            .collect()
    }

    #[test]
    fn a_loop_is_assembled_to_a_sub_and_a_jump_to_the_address_of_its_label() {
        let source =
            "      move 10, R0  # shots\nstart: play 0,1,4\n      loop R0, @start\n      stop\n";

        let program = assemble(source, MAX_INSTRUCTION_COUNT).unwrap();

        assert_eq!(
            get_listing(&program),
            [
                "0: move 0xa, R0",
                "1: play 0x0, 0x1, 0x4",
                "2: sub R0, 0x1, R0",
                "3: jnz 0x1",
                "4: stop"
            ]
        );
        assert_eq!(program.instructions[3].line, 3);
    }

    #[test]
    fn a_label_after_the_last_instruction_is_the_address_of_the_end() {
        let program = assemble("nop\njmp @end\nstop\nend:\n", MAX_INSTRUCTION_COUNT).unwrap();

        assert_eq!(get_listing(&program)[1], "1: jmp 0x3");
    }

    #[test]
    fn several_arguments_are_packed_into_one_value() {
        let program = assemble(
            "fb_acq_tb_cfg 1,2,3,4\nupd_thres 3,7,4\n",
            MAX_INSTRUCTION_COUNT,
        );

        assert_eq!(
            get_listing(&program.unwrap()),
            ["0: fb_cmd 0x42, 0x20301, 0x4", "1: fb_cmd 0x13, 0x7, 0x4"]
        );
    }

    #[test]
    fn a_negative_number_is_its_twos_complement() {
        let program = assemble("move -1,R3\nset_awg_gain -32768,5\n", MAX_INSTRUCTION_COUNT);

        assert_eq!(
            get_listing(&program.unwrap()),
            ["0: move 0xffffffff, R3", "1: set_awg_gain 0x8000, 0x5"]
        );
    }

    #[test]
    fn an_unknown_instruction_and_a_wrong_form_are_both_reported() {
        let messages = get_messages("nop\nfly 3\nplay 0,1\n");

        assert_eq!(
            messages,
            [
                (
                    Some(2),
                    Some(0),
                    "Syntax error: instruction 'fly' not found".to_owned()
                ),
                (
                    Some(3),
                    Some(5),
                    "Syntax error: Instruction \"play\" does not support argument signature \
                     \"#,#\"\nSupported signatures: \"R#,R#,#\" \"#,#,#\""
                        .to_owned()
                ),
            ]
        );
    }

    #[test]
    fn labels_are_checked_before_ranges() {
        let messages = get_messages("a: wait 99999999\na: jmp @nowhere\n");

        assert_eq!(
            messages,
            [
                (Some(1), Some(0), "Duplicate address label: a.".to_owned()),
                (Some(2), Some(0), "Duplicate address label: a.".to_owned()),
                (
                    Some(2),
                    Some(8),
                    "Unresolved address label: nowhere.".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_value_out_of_range_names_the_instruction_it_is_assembled_to() {
        let messages = get_messages("wait 65536\njge R0,0,R99\n");

        assert_eq!(
            messages,
            [
                (
                    Some(1),
                    Some(5),
                    "Syntax error: Instruction wait argument 1 (seq_cnt_imm) value: 65536 out of \
                     range (0,65535)"
                        .to_owned()
                ),
                (
                    Some(2),
                    Some(9),
                    "Syntax error: Instruction jae argument 1 (ins_adr_reg) value: 99 out of \
                     range (0,63)"
                        .to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_program_is_as_long_as_what_it_is_assembled_to() {
        let source = "move 2,R0\na: loop R0,@a\nb: loop R0,@b\nc: loop R0,@c\nd: loop R0,@d\n";

        assert!(assemble(source, 9).is_ok());
        let errors = assemble(source, 8).unwrap_err();

        assert_eq!(
            errors[0].message,
            "Program too long (9). Maximum 8 instructions"
        );
        assert_eq!((errors[0].line, errors[0].column), (None, None));
    }

    #[test]
    fn a_program_too_long_is_said_after_the_values_out_of_range() {
        let errors = assemble("wait 70000\nnop\nwait 70001\nwait 70002\n", 2).unwrap_err();

        assert_eq!(errors.len(), 3);
        assert_eq!(errors[1].line, Some(3));
        assert_eq!(errors[0].line, Some(1));
        assert_eq!(
            errors[2].message,
            "Program too long (4). Maximum 2 instructions"
        );
    }

    #[test]
    fn the_log_takes_the_definitions_of_one_label_as_one_error() {
        let source = "jmp @y\nb:\nb: nop\n";
        let errors = assemble(source, MAX_INSTRUCTION_COUNT).unwrap_err();

        let log = get_log(source, &errors);

        assert_eq!(
            log,
            "assembler failed with 2 errors:\n\
             program.q1asm:1:5: Unresolved address label: y. : \njmp @y\n-----^\n\n\
             program.q1asm:2:0: Duplicate address label: b. : \nb:\n^\n\
             program.q1asm:3:0: Duplicate address label: b. : \nb: nop\n^\n\n"
        );
    }

    #[test]
    fn the_log_has_the_line_of_a_label_too_far_and_no_mark() {
        let source = "nop\n".repeat(MAX_INSTRUCTION_COUNT) + " jmp @end # far\nend:\n";
        let errors = assemble(&source, MAX_INSTRUCTION_COUNT).unwrap_err();

        let log = get_log(&source, &errors);

        assert_eq!(
            log,
            "assembler failed with 2 errors:\n\
             program.q1asm:16385: Syntax error: Instruction jmp argument 1 (ins_adr_imm) value: \
             16385 out of range (0,16383):  jmp @end # far\n\
             Program too long (16385). Maximum 16384 instructions\n"
        );
    }

    #[test]
    fn the_log_marks_what_is_in_error() {
        let source = "nop\n  wait 65536\n";
        let errors = assemble(source, MAX_INSTRUCTION_COUNT).unwrap_err();

        let log = get_log(source, &errors);

        assert_eq!(
            log,
            "assembler failed with 1 errors:\n\
             program.q1asm:2:7: Syntax error: Instruction wait argument 1 (seq_cnt_imm) value: \
             65536 out of range (0,65535): \n  wait 65536\n-------^^^^^\n\n"
        );
    }
}
