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

//! What steps from one pass of a loop of the program to the next: a gain, a frequency, a
//! phase shift or a wait, each in a register that the end of a pass adds to.

use qrace_control_error::{Error, ErrorKind, Result};

use super::program::{IMMEDIATE_MAX_WAIT_TIME, MIN_TIME_BETWEEN_OPERATIONS, Program};

/// The most passes of a loop that steps a gain or a phase: a register has the value of each
/// pass to within a step of the instruction over this many.
pub(crate) const MAX_STEPPED_PASSES: u32 = 1 << 16;
/// Turns of 1e-9, the steps of a phase.
const TURN: u32 = 1_000_000_000;
/// Fraction bits of a gain in a register, of which an instruction takes the upper 16.
const GAIN_SHIFT: u32 = 16;
/// The most a wait in a register can be without being split.
const SPLIT_CHUNK: u32 = 32768;

/// A parameter that steps in a loop, as the schedule has it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// The amplitude of a pulse: `first` in pass 0 and `step` more in each pass after. The
    /// waveforms are those of the amplitude `full`, the largest of them.
    Gain { first: f64, step: f64, full: f64 },
    /// The frequency of a clock, in hertz.
    Frequency { first: f64, step: f64 },
    /// A shift of the phase of a clock, in degrees.
    Phase { first: f64, step: f64 },
    /// Nanoseconds a delay grows by in each pass.
    Wait { step: i64 },
}

/// The registers of one parameter that steps, and what is added to each at the end of a pass.
#[derive(Debug)]
pub(crate) enum Registers {
    Gain {
        path_i: (u32, i64),
        path_q: (u32, i64),
    },
    Frequency {
        register: u32,
        step: i64,
    },
    Phase {
        register: u32,
        step: u32,
    },
    Wait {
        register: u32,
        step: i64,
        /// The line that sets the register before the loop, once the wait of the first pass
        /// is known.
        line: usize,
    },
}

impl Registers {
    /// Gives registers the values of the first pass of a gain: `values` are its value on each
    /// path in the first pass and what it grows by, in steps of the instruction.
    pub(crate) fn gain(
        program: &mut Program,
        values: [(f64, f64); 2],
        passes: u32,
    ) -> Result<Self> {
        let mut paths = [(0, 0); 2];
        for (path, (first, step)) in paths.iter_mut().zip(values) {
            let (start, increment) = fit_gain(first, step, passes);
            let register = program.allocate_register()?;
            emit_move(program, i64::from(start), register);
            *path = (register, increment);
        }
        Ok(Self::Gain {
            path_i: paths[0],
            path_q: paths[1],
        })
    }

    pub(crate) fn frequency(program: &mut Program, first: i64, step: i64) -> Result<Self> {
        let register = program.allocate_register()?;
        emit_move(program, first, register);
        Ok(Self::Frequency { register, step })
    }

    /// A phase shift, in steps of 1e-9 turns, each less than a turn.
    pub(crate) fn phase(program: &mut Program, first: u32, step: u32) -> Result<Self> {
        let register = program.allocate_register()?;
        emit_move(program, i64::from(first), register);
        Ok(Self::Phase { register, step })
    }

    /// A wait, which is set once its first is known: see [`Registers::emit_wait`].
    pub(crate) fn wait(program: &mut Program, step: i64) -> Result<Self> {
        let register = program.allocate_register()?;
        let line = emit_move(program, 0, register);
        Ok(Self::Wait {
            register,
            step,
            line,
        })
    }

    /// Sets the gains of the pulse that plays next.
    pub(crate) fn emit_gain(&self, program: &mut Program, name: &str) -> Result<()> {
        self.emit_upper(program, "set_awg_gain", &format!("setting gain for {name}"))
    }

    /// Sets the offsets to the values the gain has.
    pub(crate) fn emit_offset(&self, program: &mut Program) -> Result<()> {
        self.emit_upper(program, "set_awg_offs", "setting offset for VoltageOffset")
    }

    fn emit_upper(&self, program: &mut Program, instruction: &str, comment: &str) -> Result<()> {
        let Self::Gain { path_i, path_q } = self else {
            return Err(get_mismatch());
        };
        let mut upper = Vec::with_capacity(2);
        for (register, _) in [path_i, path_q] {
            let target = program.allocate_register()?;
            let args = [
                format!("R{register}"),
                GAIN_SHIFT.to_string(),
                format!("R{target}"),
            ];
            program.emit("asr", &args, "");
            upper.push(target);
        }
        let args: Vec<String> = upper
            .iter()
            .map(|register| format!("R{register}"))
            .collect();
        program.emit(instruction, &args, comment);
        for register in upper.into_iter().rev() {
            program.free_register(register);
        }
        Ok(())
    }

    /// Sets the frequency to what the register has.
    pub(crate) fn emit_frequency(&self, program: &mut Program) -> Result<()> {
        let Self::Frequency { register, .. } = self else {
            return Err(get_mismatch());
        };
        program.emit(
            "set_freq",
            &[format!("R{register}")],
            "Update NCO frequency",
        );
        Ok(())
    }

    /// Shifts the phase by what the register has and `extra` more, in steps of 1e-9 turns.
    pub(crate) fn emit_phase(&self, program: &mut Program, extra: u32) -> Result<()> {
        let Self::Phase { register, .. } = self else {
            return Err(get_mismatch());
        };
        let comment = "increment nco phase";
        if extra == 0 {
            program.emit("set_ph_delta", &[format!("R{register}")], comment);
            return Ok(());
        }
        let total = program.allocate_register()?;
        let args = [
            format!("R{register}"),
            extra.to_string(),
            format!("R{total}"),
        ];
        program.emit("add", &args, "");
        emit_wrap(program, total);
        program.emit("set_ph_delta", &[format!("R{total}")], comment);
        program.free_register(total);
        Ok(())
    }

    /// Waits for what the register has, `first` in the first pass, in parts if in some pass it
    /// is more than one instruction waits. Returns the shortest wait of all the passes.
    pub(crate) fn emit_wait(&self, program: &mut Program, first: i64, passes: u32) -> Result<i64> {
        let Self::Wait {
            register,
            step,
            line,
        } = self
        else {
            return Err(get_mismatch());
        };
        let (shortest, longest) = get_wait_range(first, *step, passes)?;
        program.set_argument(*line, 0, first.to_string());
        if longest <= IMMEDIATE_MAX_WAIT_TIME {
            program.emit("wait", &[format!("R{register}")], "delay that steps");
        } else {
            emit_split_wait(program, *register)?;
        }
        Ok(shortest)
    }

    /// Adds what each grows by, as a pass ends.
    pub(crate) fn emit_step(&self, program: &mut Program) {
        match self {
            Self::Gain { path_i, path_q } => {
                for (register, step) in [path_i, path_q] {
                    emit_add(program, *register, *step);
                }
            }
            Self::Frequency { register, step } | Self::Wait { register, step, .. } => {
                emit_add(program, *register, *step);
            }
            Self::Phase { register, step } => {
                if *step != 0 {
                    emit_add(program, *register, i64::from(*step));
                    emit_wrap(program, *register);
                }
            }
        }
    }

    /// Nanoseconds all the passes last more than as many of the first do.
    pub(crate) fn get_extra_time(&self, passes: u32) -> i64 {
        match self {
            Self::Wait { step, .. } => {
                let passes = i64::from(passes);
                step * (passes * (passes - 1) / 2)
            }
            _ => 0,
        }
    }

    pub(crate) fn free(&self, program: &mut Program) {
        match self {
            Self::Gain { path_i, path_q } => {
                program.free_register(path_q.0);
                program.free_register(path_i.0);
            }
            Self::Frequency { register, .. }
            | Self::Phase { register, .. }
            | Self::Wait { register, .. } => program.free_register(*register),
        }
    }
}

fn get_mismatch() -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        "a parameter that steps is used as another",
    )
}

/// The shortest and the longest of the waits of a delay that steps, having checked that every
/// pass can wait its time.
fn get_wait_range(first: i64, step: i64, passes: u32) -> Result<(i64, i64)> {
    // `None` if the wait of the last pass is more than 64 bits hold.
    let last = step
        .checked_mul(i64::from(passes) - 1)
        .and_then(|grown| grown.checked_add(first));
    let (least, most) = match last {
        Some(last) => (first.min(last), first.max(last)),
        None => (0, i64::MAX),
    };
    if least < MIN_TIME_BETWEEN_OPERATIONS || most > i64::from(u32::MAX) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a delay that steps waits {first} ns in the first pass and {step} ns more \
                 in each of {passes}, after what else takes its time; every pass waits \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns to {} ns",
                u32::MAX
            ),
        ));
    }
    Ok((least, most))
}

/// Waits for what a register has, where that may be more than one instruction waits.
fn emit_split_wait(program: &mut Program, register: u32) -> Result<()> {
    // Waits of half the longest are taken off until what is left is one instruction's.
    let left = program.allocate_register()?;
    let left_name = format!("R{left}");
    program.emit("move", &[format!("R{register}"), left_name.clone()], "");
    let label = program.get_new_label();
    let (part, rest) = (format!("part{label}"), format!("rest{label}"));
    let limit = (IMMEDIATE_MAX_WAIT_TIME + 1).to_string();
    let jump = [left_name.clone(), limit.clone(), format!("@{rest}")];
    program.emit("jlt", &jump, "");
    program.emit_label(&part);
    program.emit("wait", &[SPLIT_CHUNK.to_string()], "part of a long delay");
    let subtract = [
        left_name.clone(),
        SPLIT_CHUNK.to_string(),
        left_name.clone(),
    ];
    program.emit("sub", &subtract, "");
    program.emit("jge", &[left_name.clone(), limit, format!("@{part}")], "");
    program.emit_label(&rest);
    program.emit("wait", &[left_name], "delay that steps");
    program.free_register(left);
    Ok(())
}

/// Moves a value into a register, which holds a negative one in two's complement. Returns the
/// line that does so.
fn emit_move(program: &mut Program, value: i64, register: u32) -> usize {
    let value = value.rem_euclid(1_i64 << 32);
    let args = [value.to_string(), format!("R{register}")];
    program.emit("move", &args, "first pass of what steps")
}

fn emit_add(program: &mut Program, register: u32, amount: i64) {
    if amount == 0 {
        return;
    }
    let name = format!("R{register}");
    let instruction = if amount > 0 { "add" } else { "sub" };
    let args = [name.clone(), amount.unsigned_abs().to_string(), name];
    program.emit(instruction, &args, "");
}

/// Takes a turn off a phase that has passed one.
fn emit_wrap(program: &mut Program, register: u32) {
    let name = format!("R{register}");
    let label = format!("turn{}", program.get_new_label());
    let jump = [name.clone(), TURN.to_string(), format!("@{label}")];
    program.emit("jlt", &jump, "");
    program.emit("sub", &[name.clone(), TURN.to_string(), name], "");
    program.emit_label(&label);
}

/// The value of a register in the first pass and what is added to it in each, so that its
/// upper 16 bits are the gain of each pass, rounded to the nearest step, halves to even, as a
/// written-out pulse has it. Where no register has that for every pass, as at exact halves it
/// may not, each is within a step.
fn fit_gain(first: f64, step: f64, passes: u32) -> (i32, i64) {
    let scale = f64::from(1_u32 << GAIN_SHIFT);
    #[allow(clippy::cast_possible_truncation)] // A gain spans less than 2^32 of these.
    let increments = [
        (step * scale).round() as i64,
        (step * scale).floor() as i64,
        (step * scale).ceil() as i64,
    ];
    for increment in increments {
        if let Some(start) = find_exact_start(first, step, passes, increment) {
            return (start, if passes > 1 { increment } else { 0 });
        }
    }
    let increment = increments[0];
    (get_nearest_start(first, step, passes, increment), increment)
}

/// A value to start a register at, so that adding `increment` in each pass gives every pass
/// its gain; `None` if no value does.
fn find_exact_start(first: f64, step: f64, passes: u32, increment: i64) -> Option<i32> {
    let half = 1_i64 << (GAIN_SHIFT - 1);
    // The values that give every pass so far its gain.
    let (mut low, mut high) = (i64::from(i32::MIN), i64::from(i32::MAX));
    for pass in 0..passes {
        let least = get_gain(first, step, pass) << GAIN_SHIFT;
        let offset = increment * i64::from(pass);
        low = low.max(least - offset);
        high = high.min(least + 2 * half - 1 - offset);
        if low > high {
            return None;
        }
    }
    #[allow(clippy::cast_possible_truncation)] // Between two numbers of 32 bits.
    let start = ((low + high) / 2) as i32;
    Some(start)
}

/// The value to start a register at where none is exact: in the middle of the first pass's
/// gain, moved as far as keeps every pass within the register.
fn get_nearest_start(first: f64, step: f64, passes: u32, increment: i64) -> i32 {
    let half = 1_i64 << (GAIN_SHIFT - 1);
    let grown = increment * i64::from(passes.saturating_sub(1));
    let start = (get_gain(first, step, 0) << GAIN_SHIFT) + half;
    let start = start.clamp(
        i64::from(i32::MIN) - grown.min(0),
        i64::from(i32::MAX) - grown.max(0),
    );
    #[allow(clippy::cast_possible_truncation)] // Clamped to 32 bits.
    let start = start as i32;
    start
}

/// The gain of a pass as an instruction takes it.
fn get_gain(first: f64, step: f64, pass: u32) -> i64 {
    let value = (first + step * f64::from(pass)).clamp(-32768.0, 32767.0);
    #[allow(clippy::cast_possible_truncation)] // Clamped to 16 bits.
    let gain = value.round_ties_even() as i64;
    gain
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gains the upper bits of a register have over the passes.
    fn get_gains(first: f64, step: f64, passes: u32) -> Vec<i32> {
        let (start, increment) = fit_gain(first, step, passes);
        (0..passes)
            .map(|pass| ((i64::from(start) + increment * i64::from(pass)) >> GAIN_SHIFT) as i32)
            .collect()
    }

    #[test]
    fn a_register_has_the_gain_of_each_pass_as_it_is_rounded_when_written_out() {
        for (first, step) in [
            (0.0, 327.67),
            (-32768.0, 655.33),
            (32767.0, -327.0),
            (100.4, 0.001),
        ] {
            let written: Vec<i32> = (0..101)
                .map(|pass| {
                    (first + step * f64::from(pass))
                        .clamp(-32768.0, 32767.0)
                        .round_ties_even() as i32
                })
                .collect();
            assert_eq!(get_gains(first, step, 101), written, "{first} {step}");
        }
    }

    #[test]
    fn a_register_is_within_a_step_where_none_rounds_halves_to_even() {
        // 0.5, 1.5, 2.5: 0, 2, 2 rounded to even.
        for (pass, gain) in get_gains(0.5, 1.0, 9).into_iter().enumerate() {
            let value = 0.5 + pass as f64;
            assert!((f64::from(gain) - value).abs() <= 1.0, "{pass}: {gain}");
        }
    }
}
