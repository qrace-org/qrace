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

//! A Q1ASM program as it is built: lines, the time they take, registers and loops.
//!
//! The text it gives is, character for character, what qblox-scheduler writes for the same
//! steps, so that the two can be compared.

use std::collections::{HashMap, VecDeque};

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::TriggerOperator;

use super::feedback::get_operator_code;
use super::operations::SCHEDULE_START;

/// The longest time, in nanoseconds, one instruction can wait.
pub(crate) const IMMEDIATE_MAX_WAIT_TIME: i64 = 65535;
/// The shortest time, in nanoseconds, between two instructions that take time.
pub(crate) const MIN_TIME_BETWEEN_OPERATIONS: i64 = 4;
const REGISTER_COUNT: u32 = 64;
/// A wait of more full chunks than this is written as a loop.
const MAX_REPEATED_WAITS: i64 = 4;
/// Instructions that take time; a wait that follows one is added to it.
const REAL_TIME_INSTRUCTIONS: &[&str] = &[
    "play",
    "acquire",
    "acquire_weighed",
    "acquire_ttl",
    "wait",
    "wait_sync",
    "wait_trigger",
    "upd_param",
    "set_latch_en",
    "latch_rst",
    "play_pulse",
    "acquire_timetags",
    "acquire_digital",
    "upd_thres",
    "play_netzero",
];
/// Instructions that write a register, which the next instruction cannot read yet.
const REGISTER_WRITING_INSTRUCTIONS: &[&str] = &[
    "move", "not", "add", "sub", "and", "or", "xor", "asl", "asr", "lsl", "lsr", "muls32h",
    "muls32l", "muls32",
];

/// One line of the program: a label, or an instruction with its arguments and a comment.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    label: String,
    instruction: String,
    args: Vec<String>,
    comment: String,
}

/// A register that counts the bins of one group of acquisitions.
struct BinRegister {
    register: u32,
    /// Whether every repetition gets bins of its own, rather than being averaged into the same.
    is_appended: bool,
    /// Bins counted in each open loop, innermost last.
    counts: Vec<i64>,
}

/// A loop that is written and not closed yet.
struct OpenLoop {
    label: String,
    counter: u32,
    sweep_variable: Option<u32>,
    repetitions: u32,
    kind: LoopKind,
    /// The time elapsed when it opened.
    start: i64,
    /// When the first acquisition in it starts, and how far from the one before it must be.
    first_acquisition: Option<(i64, i64)>,
    /// Nanoseconds that the delays so far in a pass are longer in the first pass than in the
    /// shortest.
    shrink: i64,
}

/// What a loop is for, which is what registers it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopKind {
    /// Repeats the schedule.
    Repetition,
    /// Repeats what is in it, and has a variable that counts its passes.
    Swept,
    /// Repeats what is in it.
    Counted,
}

/// A program as it is written, one line after the other.
pub(crate) struct Program {
    lines: Vec<Line>,
    /// Nanoseconds elapsed in each open loop, innermost last; the first is outside any loop.
    elapsed: Vec<i64>,
    free_registers: VecDeque<u32>,
    bin_registers: Vec<BinRegister>,
    open_loops: Vec<OpenLoop>,
    /// When the last pulse and the last acquisition started, if there was one.
    pub(crate) time_last_pulse: Option<i64>,
    pub(crate) time_last_acquisition: Option<i64>,
    /// The conditional that is open, if one is.
    conditional: Option<OpenConditional>,
    /// The register of each variable, by the variable's name.
    variables: HashMap<i64, u32>,
}

/// What opened a conditional, to close it with.
struct OpenConditional {
    mask: u32,
    operator: TriggerOperator,
    /// The position of the line that opens it, and the time elapsed by then.
    line: usize,
    start: i64,
}

impl Program {
    pub(crate) fn new() -> Self {
        Self {
            lines: Vec::new(),
            elapsed: vec![0],
            free_registers: (0..REGISTER_COUNT).collect(),
            bin_registers: Vec::new(),
            open_loops: Vec::new(),
            time_last_pulse: None,
            time_last_acquisition: None,
            conditional: None,
            variables: HashMap::new(),
        }
    }

    /// Gives a variable a register, which it keeps to the end of the program, and a value.
    pub(crate) fn assign(&mut self, variable: i64, value: u32) -> Result<()> {
        let register = match self.variables.get(&variable) {
            Some(register) => *register,
            None => {
                let register = self.allocate_register()?;
                self.variables.insert(variable, register);
                register
            }
        };
        self.emit(
            "move",
            &[value.to_string(), format!("R{register}")],
            "assign",
        );
        Ok(())
    }

    pub(crate) fn add_to_variable(&mut self, variable: i64, amount: u32) -> Result<()> {
        let register = self.get_variable(variable)?;
        self.emit_arithmetic("add", register, i64::from(amount));
        Ok(())
    }

    /// Sets the offset of path I to the upper 16 bits of a variable, and that of path Q to
    /// none.
    pub(crate) fn emit_variable_offset(&mut self, variable: i64, comment: &str) -> Result<()> {
        let register = self.get_variable(variable)?;
        let path_i = self.allocate_register()?;
        self.emit(
            "asr",
            &[
                format!("R{register}"),
                "16".to_owned(),
                format!("R{path_i}"),
            ],
            "",
        );
        let path_q = self.allocate_register()?;
        self.emit("move", &["0".to_owned(), format!("R{path_q}")], "");
        self.emit(
            "set_awg_offs",
            &[format!("R{path_i}"), format!("R{path_q}")],
            comment,
        );
        self.free_register(path_i);
        self.free_register(path_q);
        Ok(())
    }

    fn get_variable(&self, variable: i64) -> Result<u32> {
        self.variables.get(&variable).copied().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                "a variable is used before it has a value",
            )
        })
    }

    /// From here to [`Program::end_conditional`], instructions that take time are done only
    /// if the operator holds of the addresses of `mask`, each of which is 1 if a trigger was
    /// counted at it: with `Or`, if one was counted at any of them. If it does not hold, each
    /// takes [`MIN_TIME_BETWEEN_OPERATIONS`] instead.
    pub(crate) fn begin_conditional(&mut self, mask: u32, operator: TriggerOperator) -> Result<()> {
        if self.conditional.is_some() {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "a conditional starts before the one ahead of it is over",
            ));
        }
        self.emit_condition(mask, operator, "start conditional playback");
        self.conditional = Some(OpenConditional {
            mask,
            operator,
            line: self.lines.len(),
            start: self.get_elapsed_time(),
        });
        Ok(())
    }

    /// Ends a conditional, so that it lasts as long whether or not it was played: if it was
    /// not, an update waits out what its instructions did not take. Either way it takes
    /// [`MIN_TIME_BETWEEN_OPERATIONS`] more.
    pub(crate) fn end_conditional(&mut self) -> Result<()> {
        let Some(conditional) = self.conditional.take() else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "a conditional ends that did not start",
            ));
        };
        let wait = self.get_skipped_wait(&conditional)?;
        let complement = conditional.operator.get_complement();
        self.emit_condition(conditional.mask, complement, "else wait");
        self.emit("upd_param", &[wait.to_string()], "");
        let off = vec!["0".to_owned(); 4];
        self.emit("set_cond", &off, "stop conditional playback");
        self.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        Ok(())
    }

    /// Has the instructions that follow done only if the operator holds of the mask.
    fn emit_condition(&mut self, mask: u32, operator: TriggerOperator, comment: &str) {
        self.emit(
            "set_cond",
            &[
                "1".to_owned(),
                mask.to_string(),
                get_operator_code(operator).to_string(),
                MIN_TIME_BETWEEN_OPERATIONS.to_string(),
            ],
            comment,
        );
    }

    /// Nanoseconds to wait where a conditional was not played, so that it lasts as long.
    fn get_skipped_wait(&self, conditional: &OpenConditional) -> Result<i64> {
        let skipped = self.lines[conditional.line..]
            .iter()
            .filter(|line| REAL_TIME_INSTRUCTIONS.contains(&line.instruction.as_str()))
            .count() as i64;
        let duration = self.get_elapsed_time() - conditional.start;
        let wait = duration - MIN_TIME_BETWEEN_OPERATIONS * skipped + MIN_TIME_BETWEEN_OPERATIONS;
        if !(MIN_TIME_BETWEEN_OPERATIONS..=IMMEDIATE_MAX_WAIT_TIME).contains(&wait) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "a conditional of {duration} ns and {skipped} instructions would wait \
                     {wait} ns when it is not played; it waits {MIN_TIME_BETWEEN_OPERATIONS} ns \
                     to {IMMEDIATE_MAX_WAIT_TIME} ns"
                ),
            ));
        }
        Ok(wait)
    }

    /// Writes an instruction, and returns the position of its line.
    pub(crate) fn emit(&mut self, instruction: &str, args: &[String], comment: &str) -> usize {
        self.lines.push(Line {
            label: String::new(),
            instruction: instruction.to_owned(),
            args: args.to_vec(),
            comment: comment.to_owned(),
        });
        self.lines.len() - 1
    }

    /// Replaces an argument of the instruction of a line that is written.
    pub(crate) fn set_argument(&mut self, line: usize, index: usize, value: String) {
        if let Some(line) = self.lines.get_mut(line)
            && let Some(arg) = line.args.get_mut(index)
        {
            *arg = value;
        }
    }

    /// A number that no label has yet.
    pub(crate) fn get_new_label(&self) -> usize {
        self.lines.len()
    }

    pub(crate) fn emit_blank_line(&mut self) {
        self.emit("", &[], "");
    }

    /// Nanoseconds since the start of the innermost loop's current repetition.
    pub(crate) fn get_elapsed_time(&self) -> i64 {
        self.elapsed.iter().sum()
    }

    pub(crate) fn add_elapsed_time(&mut self, nanoseconds: i64) {
        if let Some(elapsed) = self.elapsed.last_mut() {
            *elapsed += nanoseconds;
        }
    }

    /// How many instructions the program is, with the `nop`s it gets.
    pub(crate) fn get_instruction_count(&self) -> usize {
        insert_missing_nops(&merge_arithmetic(&self.lines))
            .iter()
            .filter(|line| !line.instruction.is_empty())
            .count()
    }

    /// Takes the lowest free register, as `R<n>`'s `n`.
    pub(crate) fn allocate_register(&mut self) -> Result<u32> {
        self.free_registers.pop_front().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the program needs more than the {REGISTER_COUNT} registers a sequencer has"
                ),
            )
        })
    }

    pub(crate) fn free_register(&mut self, register: u32) {
        self.free_registers.push_front(register);
    }

    /// Takes a register to count the bins of a group of acquisitions.
    pub(crate) fn allocate_bin_register(&mut self, is_appended: bool) -> Result<u32> {
        let register = self.allocate_register()?;
        self.bin_registers.push(BinRegister {
            register,
            is_appended,
            counts: vec![0],
        });
        Ok(register)
    }

    /// Notes that an acquisition moved a bin register on by one.
    pub(crate) fn count_bin(&mut self, register: u32) {
        let found = self
            .bin_registers
            .iter_mut()
            .find(|bin_register| bin_register.register == register);
        if let Some(bin_register) = found
            && let Some(count) = bin_register.counts.last_mut()
        {
            *count += 1;
        }
    }

    /// Waits, by lengthening the last instruction if it is one that takes time, and with
    /// `wait` instructions for what is left.
    pub(crate) fn auto_wait(
        &mut self,
        wait_time: i64,
        counts_as_elapsed_time: bool,
        comment: Option<&str>,
    ) -> Result<()> {
        if wait_time < 0 {
            return Err(get_wait_error(wait_time, self.get_elapsed_time()));
        }
        let wait_time = self.lengthen_last_line(wait_time, counts_as_elapsed_time);
        if wait_time == 0 {
            return Ok(());
        }
        if wait_time < MIN_TIME_BETWEEN_OPERATIONS {
            return Err(get_wait_error(wait_time, self.get_elapsed_time()));
        }
        self.emit_waits(wait_time, comment)?;
        if counts_as_elapsed_time {
            self.add_elapsed_time(wait_time);
        }
        Ok(())
    }

    /// Adds as much of a wait to the last line as it takes, and returns what is left of it.
    fn lengthen_last_line(&mut self, wait_time: i64, counts_as_elapsed_time: bool) -> i64 {
        let Some(last_line) = self.lines.last_mut() else {
            return wait_time;
        };
        let remainder = lengthen(last_line, wait_time);
        if counts_as_elapsed_time {
            self.add_elapsed_time(wait_time - remainder);
        }
        remainder
    }

    /// Writes the `wait` instructions of a wait, as a loop if there are many.
    fn emit_waits(&mut self, wait_time: i64, comment: Option<&str>) -> Result<()> {
        let comment = match comment {
            Some(comment) => comment.to_owned(),
            None => format!("auto generated wait ({wait_time} ns)"),
        };
        let (repetitions, chunk, remainder) = split_wait(wait_time)?;
        if repetitions > MAX_REPEATED_WAITS {
            self.emit_wait_loop(repetitions, chunk, &comment)?;
        } else {
            for _ in 0..repetitions {
                self.emit("wait", &[chunk.to_string()], &comment);
            }
        }
        if remainder > 0 {
            self.emit("wait", &[remainder.to_string()], &comment);
        }
        Ok(())
    }

    /// Writes one wait in a loop that repeats it.
    fn emit_wait_loop(&mut self, repetitions: i64, chunk: i64, comment: &str) -> Result<()> {
        let label = format!("wait{}", self.lines.len());
        let register = self.allocate_register()?;
        self.emit(
            "move",
            &[repetitions.to_string(), format!("R{register}")],
            &format!("iterator for loop with label {label}"),
        );
        self.emit_label(&label);
        self.emit("wait", &[chunk.to_string()], comment);
        self.emit("loop", &[format!("R{register}"), format!("@{label}")], "");
        self.free_register(register);
        Ok(())
    }

    /// Opens a loop.
    pub(crate) fn begin_loop(&mut self, repetitions: u32, kind: LoopKind) -> Result<()> {
        // The label counts the lines so far, with the `nop`s they get.
        let label = format!("loop{}", insert_missing_nops(&self.lines).len());
        let counter = self.allocate_register()?;
        let sweep_variable = self.start_sweep_variable(kind)?;
        self.emit(
            "move",
            &[repetitions.to_string(), format!("R{counter}")],
            &format!("iterator for loop with label {label}"),
        );
        self.emit_label(&label);
        for bin_register in &mut self.bin_registers {
            bin_register.counts.push(0);
        }
        self.open_loops.push(OpenLoop {
            label,
            counter,
            sweep_variable,
            repetitions,
            kind,
            start: self.get_elapsed_time(),
            first_acquisition: None,
            shrink: 0,
        });
        self.elapsed.push(0);
        Ok(())
    }

    /// Gives a loop of this kind the variable that counts its passes, if it has one.
    fn start_sweep_variable(&mut self, kind: LoopKind) -> Result<Option<u32>> {
        // qblox-scheduler starts the sweep variable of the schedule's repetitions at 0 and
        // that of a loop in it at 1.
        let first = match kind {
            LoopKind::Repetition => 0,
            LoopKind::Swept => 1,
            LoopKind::Counted => return Ok(None),
        };
        let register = self.allocate_register()?;
        self.emit(
            "move",
            &[first.to_string(), format!("R{register}")],
            "Initialize sweep var",
        );
        Ok(Some(register))
    }

    /// Notes when an acquisition starts, after checking that it is far enough from the one
    /// before it.
    pub(crate) fn set_acquisition_time(&mut self, time: i64, min_distance: i64) -> Result<()> {
        if let Some(last) = self.time_last_acquisition
            && time - last < min_distance
        {
            return Err(get_acquisition_error(time, last, min_distance));
        }
        self.time_last_acquisition = Some(time);
        for open_loop in &mut self.open_loops {
            open_loop
                .first_acquisition
                .get_or_insert((time - open_loop.shrink, min_distance));
        }
        Ok(())
    }

    /// Notes that a delay is as much as `shrink` shorter in another pass than in the first:
    /// what is after it is then that much closer to what is before it.
    pub(crate) fn shorten(&mut self, shrink: i64) {
        for open_loop in &mut self.open_loops {
            open_loop.shrink += shrink;
        }
        let times = [&mut self.time_last_pulse, &mut self.time_last_acquisition];
        for time in times.into_iter().flatten() {
            *time += shrink;
        }
    }

    /// Closes the innermost loop.
    ///
    /// When the loop that repeats the schedule closes, bins that are averaged are counted
    /// back, so that every repetition writes the same ones. A loop in the schedule counts
    /// on: each of its passes has bins of its own.
    pub(crate) fn end_loop(&mut self) -> Result<()> {
        self.end_stretched_loop(0)
    }

    /// Closes the innermost loop, whose passes last `extra` nanoseconds more in all than as
    /// many of the first do.
    pub(crate) fn end_stretched_loop(&mut self, extra: i64) -> Result<()> {
        let Some(open_loop) = self.open_loops.pop() else {
            return Ok(());
        };
        let is_repetition = open_loop.kind == LoopKind::Repetition;
        let averaged = if is_repetition {
            self.get_averaged_counts()
        } else {
            Vec::new()
        };
        for (register, count) in &averaged {
            self.emit_arithmetic("sub", *register, *count);
        }
        self.emit_loop_end(&open_loop);
        self.add_counts_to_outer_loop(open_loop.repetitions, is_repetition);
        for (register, count) in &averaged {
            self.emit_arithmetic("add", *register, *count);
        }
        let body_time = self.elapsed.pop().unwrap_or_default();
        self.add_elapsed_time(body_time * i64::from(open_loop.repetitions) + extra);
        if !is_repetition {
            self.move_to_last_pass(&open_loop, body_time, extra)?;
        }
        Ok(())
    }

    /// The registers that count averaged bins, each with what one pass of the innermost loop
    /// counts, those that count none left out.
    fn get_averaged_counts(&self) -> Vec<(u32, i64)> {
        let mut averaged = Vec::new();
        for bin_register in &self.bin_registers {
            let count = bin_register.counts.last().copied().unwrap_or_default();
            if !bin_register.is_appended && count != 0 {
                averaged.push((bin_register.register, count));
            }
        }
        averaged
    }

    /// Writes the `loop` instruction of a loop, and frees its registers.
    fn emit_loop_end(&mut self, open_loop: &OpenLoop) {
        if let Some(sweep_variable) = open_loop.sweep_variable
            && open_loop.repetitions > 1
        {
            self.emit_arithmetic("add", sweep_variable, 1);
        }
        self.emit(
            "loop",
            &[
                format!("R{}", open_loop.counter),
                format!("@{}", open_loop.label),
            ],
            "",
        );
        self.free_register(open_loop.counter);
        if let Some(sweep_variable) = open_loop.sweep_variable {
            self.free_register(sweep_variable);
        }
    }

    /// Adds the bins the innermost loop counted to those of the loop around it.
    fn add_counts_to_outer_loop(&mut self, repetitions: u32, is_repetition: bool) {
        for bin_register in &mut self.bin_registers {
            let mut count = bin_register.counts.pop().unwrap_or_default();
            // The repetitions of the schedule write averaged bins again; every other pass has
            // bins of its own.
            if bin_register.is_appended || !is_repetition {
                count *= i64::from(repetitions);
            }
            if let Some(outer_count) = bin_register.counts.last_mut() {
                *outer_count += count;
            }
        }
    }

    /// Moves the times of the last pulse and acquisition from the first pass of a loop, which
    /// is what was written, to its last one, and checks that the passes are far enough apart.
    fn move_to_last_pass(
        &mut self,
        open_loop: &OpenLoop,
        body_time: i64,
        extra: i64,
    ) -> Result<()> {
        let later_passes = body_time * (i64::from(open_loop.repetitions) - 1) + extra;
        if let (Some(last), Some((first, min_distance))) =
            (self.time_last_acquisition, open_loop.first_acquisition)
        {
            if open_loop.repetitions > 1 && first + body_time - last < min_distance {
                return Err(get_acquisition_error(first + body_time, last, min_distance));
            }
            self.time_last_acquisition = Some(last + later_passes);
        }
        if let Some(last) = self.time_last_pulse
            && last >= open_loop.start
        {
            self.time_last_pulse = Some(last + later_passes);
        }
        Ok(())
    }

    /// The program's text, after merging runs of additions and adding the `nop`s that reading
    /// a register just written needs.
    pub(crate) fn get_text(&self) -> String {
        let lines = insert_missing_nops(&merge_arithmetic(&self.lines));
        let mut text = String::new();
        for line in &lines {
            push_line(&mut text, line);
        }
        text
    }

    pub(crate) fn emit_label(&mut self, label: &str) {
        self.lines.push(Line {
            label: format!("{label}:"),
            instruction: String::new(),
            args: Vec::new(),
            comment: String::new(),
        });
    }

    fn emit_arithmetic(&mut self, instruction: &str, register: u32, amount: i64) {
        let register = format!("R{register}");
        self.emit(
            instruction,
            &[register.clone(), amount.to_string(), register],
            "",
        );
    }
}

fn get_acquisition_error(time: i64, last: i64, min_distance: i64) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "an acquisition starts at {} ns and the one before it at {} ns; acquisitions start \
             {min_distance} ns apart or more. In a loop that the instrument runs, the first of \
             a pass follows the last of the pass before it",
            time - SCHEDULE_START,
            last - SCHEDULE_START
        ),
    )
}

/// Writes a line as text: its four parts with a space between each, also where one is empty.
fn push_line(text: &mut String, line: &Line) {
    let comment = if line.comment.is_empty() {
        String::new()
    } else {
        format!("# {}", line.comment)
    };
    text.push_str(
        &[
            line.label.as_str(),
            line.instruction.as_str(),
            line.args.join(",").as_str(),
            comment.as_str(),
        ]
        .join(" "),
    );
    text.push('\n');
}

/// Adds a wait to a line that takes time, and returns what of the wait is left.
fn lengthen(line: &mut Line, wait_time: i64) -> i64 {
    if !REAL_TIME_INSTRUCTIONS.contains(&line.instruction.as_str()) {
        return wait_time;
    }
    let Some(duration_arg) = line.args.last_mut() else {
        return wait_time;
    };
    let Ok(duration) = duration_arg.parse::<i64>() else {
        return wait_time;
    };
    let mut new_duration = IMMEDIATE_MAX_WAIT_TIME.min(duration + wait_time);
    let mut remainder = wait_time - new_duration + duration;
    // A wait shorter than the minimum cannot be written, so it borrows from the instruction.
    if remainder > 0 && remainder < MIN_TIME_BETWEEN_OPERATIONS {
        remainder += MIN_TIME_BETWEEN_OPERATIONS;
        new_duration -= MIN_TIME_BETWEEN_OPERATIONS;
    }
    *duration_arg = new_duration.to_string();
    remainder
}

/// Splits a wait into `(count, chunk, remainder)`: `count` waits of `chunk` and one of
/// `remainder`, none of them shorter than the minimum.
fn split_wait(wait_time: i64) -> Result<(i64, i64, i64)> {
    if wait_time <= IMMEDIATE_MAX_WAIT_TIME {
        return Ok((0, IMMEDIATE_MAX_WAIT_TIME, wait_time));
    }
    let mut chunk = IMMEDIATE_MAX_WAIT_TIME;
    let mut remainder = wait_time % chunk;
    while remainder > 0
        && remainder < MIN_TIME_BETWEEN_OPERATIONS
        && chunk >= MIN_TIME_BETWEEN_OPERATIONS
    {
        chunk -= 1;
        remainder = wait_time % chunk;
    }
    if (remainder > 0 && remainder < MIN_TIME_BETWEEN_OPERATIONS)
        || chunk < MIN_TIME_BETWEEN_OPERATIONS
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("a wait of {wait_time} ns cannot be written as wait instructions"),
        ));
    }
    Ok((wait_time / chunk, chunk, remainder))
}

fn get_wait_error(wait_time: i64, elapsed_time: i64) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "a wait of {wait_time} ns is needed {elapsed_time} ns into a repetition; operations \
             on one port and clock start at least {MIN_TIME_BETWEEN_OPERATIONS} ns apart"
        ),
    )
}

/// The register and amount of an `add` or `sub` of a number to a register, in place.
fn get_in_place_arithmetic(line: &Line) -> Option<(&str, i64)> {
    let sign = match line.instruction.as_str() {
        "add" => 1,
        "sub" => -1,
        _ => return None,
    };
    let [register, amount, target] = line.args.as_slice() else {
        return None;
    };
    if register != target || amount.is_empty() || !amount.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some((register, sign * amount.parse::<i64>().ok()?))
}

/// Replaces each run of in-place additions and subtractions by one per register.
fn merge_arithmetic(lines: &[Line]) -> Vec<Line> {
    let mut merged = Vec::with_capacity(lines.len());
    // The total so far of each register of the run.
    let mut run: Vec<(String, i64)> = Vec::new();
    for line in lines {
        if let Some((register, amount)) = get_in_place_arithmetic(line) {
            match run.iter_mut().find(|(seen, _)| seen == register) {
                Some((_, total)) => *total += amount,
                None => run.push((register.to_owned(), amount)),
            }
        } else {
            end_run(&mut run, &mut merged);
            merged.push(line.clone());
        }
    }
    end_run(&mut run, &mut merged);
    merged
}

/// Writes the additions a run comes to, and empties it.
fn end_run(run: &mut Vec<(String, i64)>, merged: &mut Vec<Line>) {
    for (register, amount) in run.drain(..) {
        if amount != 0 {
            merged.push(Line {
                label: String::new(),
                instruction: if amount > 0 { "add" } else { "sub" }.to_owned(),
                args: vec![register.clone(), amount.abs().to_string(), register],
                comment: String::new(),
            });
        }
    }
}

/// Adds a `nop` after each line that writes a register the next instruction reads.
fn insert_missing_nops(lines: &[Line]) -> Vec<Line> {
    let mut fixed = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        fixed.push(line.clone());
        if is_read_by_next(line, &lines[index + 1..]) {
            fixed.push(Line {
                label: String::new(),
                instruction: "nop".to_owned(),
                args: Vec::new(),
                comment: String::new(),
            });
        }
    }
    fixed
}

/// Whether a line writes a register that the next instruction after it reads.
fn is_read_by_next(line: &Line, after: &[Line]) -> bool {
    if !REGISTER_WRITING_INSTRUCTIONS.contains(&line.instruction.as_str()) {
        return false;
    }
    let Some(register) = line.args.last() else {
        return false;
    };
    let next_instruction = after
        .iter()
        .find(|next_line| !next_line.instruction.is_empty());
    // As qblox-scheduler does, a register is looked for as text: `R1` is found in `R10`.
    next_instruction.is_some_and(|next_line| next_line.args.join(",").contains(register.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn a_line_is_written_with_a_space_for_each_empty_field() {
        let mut program = Program::new();
        program.emit("set_mrk", &args(&["0"]), "set markers to 0 (init)");
        program.emit("wait_sync", &args(&["4"]), "");
        program.emit("stop", &[], "");
        program.emit_blank_line();

        assert_eq!(
            program.get_text(),
            " set_mrk 0 # set markers to 0 (init)\n wait_sync 4 \n stop  \n   \n"
        );
    }

    #[test]
    fn a_wait_lengthens_the_instruction_before_it() {
        let mut program = Program::new();
        program.emit("play", &args(&["0", "1", "4"]), "");

        program.auto_wait(96, true, None).unwrap();

        assert_eq!(program.get_text(), " play 0,1,100 \n");
        assert_eq!(program.get_elapsed_time(), 96);
    }

    #[test]
    fn a_wait_after_an_instruction_that_takes_no_time_is_its_own_line() {
        let mut program = Program::new();
        program.emit("set_awg_gain", &args(&["1", "2"]), "");

        program.auto_wait(192, true, None).unwrap();

        assert_eq!(
            program.get_text(),
            " set_awg_gain 1,2 \n wait 192 # auto generated wait (192 ns)\n"
        );
    }

    #[test]
    fn a_long_wait_is_split_and_what_does_not_fit_is_named_in_the_comment() {
        let mut program = Program::new();
        program.emit("upd_param", &args(&["4"]), "");

        program.auto_wait(200_000, true, None).unwrap();

        assert_eq!(
            program.get_text(),
            " upd_param 65535 \n wait 65535 # auto generated wait (134469 ns)\n wait 65535 # auto \
             generated wait (134469 ns)\n wait 3399 # auto generated wait (134469 ns)\n"
        );
        assert_eq!(program.get_elapsed_time(), 200_000);
    }

    #[test]
    fn a_remainder_too_short_to_wait_borrows_from_the_instruction() {
        let mut program = Program::new();
        program.emit("wait", &args(&["65533"]), "");

        program.auto_wait(4, true, None).unwrap();

        assert_eq!(
            program.get_text(),
            " wait 65531 \n wait 6 # auto generated wait (6 ns)\n"
        );
    }

    #[test]
    fn a_wait_shorter_than_the_minimum_is_invalid_input() {
        let mut program = Program::new();
        program.emit("set_awg_gain", &args(&["1", "2"]), "");

        assert_eq!(
            program.auto_wait(3, true, None).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            program.auto_wait(-4, true, None).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn a_wait_of_many_chunks_is_a_loop() {
        let mut program = Program::new();

        program
            .auto_wait(5 * IMMEDIATE_MAX_WAIT_TIME + 10, true, None)
            .unwrap();

        assert_eq!(
            program.get_text(),
            " move 5,R0 # iterator for loop with label wait0\nwait0:   \n wait 65535 # auto generated \
             wait (327685 ns)\n loop R0,@wait0 \n wait 10 # auto generated wait (327685 ns)\n"
        );
    }

    #[test]
    fn a_loop_counts_averaged_bins_back_and_appended_bins_on() {
        let mut program = Program::new();
        let averaged = program.allocate_bin_register(false).unwrap();
        let appended = program.allocate_bin_register(true).unwrap();

        program.begin_loop(8, LoopKind::Repetition).unwrap();
        program.count_bin(averaged);
        program.count_bin(averaged);
        program.count_bin(appended);
        program.auto_wait(100, true, None).unwrap();
        program.end_loop().unwrap();

        assert_eq!(
            program.get_text(),
            " move 0,R3 # Initialize sweep var\n move 8,R2 # iterator for loop with label loop0\n\
             loop0:   \n wait 100 # auto generated wait (100 ns)\n sub R0,2,R0 \n add R3,1,R3 \n loop \
             R2,@loop0 \n add R0,2,R0 \n"
        );
        assert_eq!(program.get_elapsed_time(), 800);
    }

    #[test]
    fn a_single_repetition_does_not_update_the_sweep_variable() {
        let mut program = Program::new();

        program.begin_loop(1, LoopKind::Repetition).unwrap();
        program.end_loop().unwrap();

        assert!(!program.get_text().contains("add"));
    }

    #[test]
    fn a_run_of_additions_becomes_one_per_register_without_comment() {
        let mut program = Program::new();
        program.emit("add", &args(&["R0", "1", "R0"]), "Increment bin_idx");
        program.emit("sub", &args(&["R0", "3", "R0"]), "");
        program.emit("add", &args(&["R2", "1", "R2"]), "");
        program.emit("add", &args(&["R1", "1", "R1"]), "");
        program.emit("sub", &args(&["R1", "1", "R1"]), "");
        program.emit("stop", &[], "");
        program.emit("add", &args(&["R0", "R1", "R0"]), "not a number");

        assert_eq!(
            program.get_text(),
            " sub R0,2,R0 \n add R2,1,R2 \n stop  \n add R0,R1,R0 # not a number\n"
        );
    }

    #[test]
    fn reading_a_register_right_after_writing_it_gets_a_nop() {
        let mut program = Program::new();
        program.emit("move", &args(&["0", "R3"]), "");
        program.emit("move", &args(&["1", "R4"]), "");
        program.emit_blank_line();
        program.emit("acquire_weighed", &args(&["0", "R0", "R3", "R4", "4"]), "");

        assert_eq!(
            program.get_text(),
            " move 0,R3 \n move 1,R4 \n nop  \n   \n acquire_weighed 0,R0,R3,R4,4 \n"
        );
    }

    #[test]
    fn instructions_are_counted_without_labels_and_with_their_nops() {
        let mut program = Program::new();
        program.emit("wait_sync", &args(&["4"]), "");
        program.assign(0, 5).unwrap();
        program.begin_loop(2, LoopKind::Swept).unwrap();
        program.emit_blank_line();
        program.emit_variable_offset(0, "").unwrap();
        program.end_loop().unwrap();

        // wait_sync, three moves, the loop's asr, move, nop and set_awg_offs, an add, the loop.
        assert_eq!(
            program.get_instruction_count(),
            10,
            "{}",
            program.get_text()
        );
    }

    #[test]
    fn registers_are_handed_out_lowest_first_and_reused_last_freed_first() {
        let mut program = Program::new();

        let first = program.allocate_register().unwrap();
        let second = program.allocate_register().unwrap();
        program.free_register(first);
        program.free_register(second);

        assert_eq!((first, second), (0, 1));
        assert_eq!(program.allocate_register().unwrap(), 1);
    }
}
