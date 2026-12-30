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
//
// Modified from tergite_twin/sequencer/q1.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The processor of a sequencer: runs an assembled program, and gives what its real-time
//! pipeline does and when.
//!
//! The numbers follow the Q1 instruction set of the Qblox documentation. An instruction of the
//! processor takes no time: only a wait, a play, an acquisition and an update of the
//! parameters move the time on.

use super::network::{ADDRESS_COUNT, Condition, Counters, Counting, Network};
use super::timeline::{
    Acquisition, PHASE_UNITS_PER_STEP, PHASE_UNITS_PER_TURN, Play, Timeline, TriggerSwitch, Update,
};
use crate::emulator::qblox::q1asm::{Instruction, Operand, Program};

const REGISTER_COUNT: usize = 64;
/// A gain and an offset are signed numbers of 16 bits over the full scale.
const FULL_SCALE_STEPS: f64 = 32768.0;
/// A real-time instruction lasts at least this long, in ns.
const MIN_DURATION: u32 = 4;
/// A run of more instructions than this is taken for a program that never stops.
const MAX_EXECUTED_COUNT: usize = 50_000_000;
const SIGN_BIT: u64 = 1 << 31;
const CARRY_BIT: u64 = 1 << 32;
const LOW_16_BITS: u32 = 0xFFFF;

pub(crate) const ILLEGAL_INSTRUCTION_FLAG: &str = "SEQUENCE_PROCESSOR_Q1_ILLEGAL_INSTRUCTION";
pub(crate) const ILLEGAL_REAL_TIME_FLAG: &str = "SEQUENCE_PROCESSOR_RT_EXEC_ILLEGAL_INSTRUCTION";
pub(crate) const FORCED_STOP_FLAG: &str = "FORCED_STOP";

/// Why a program stopped before its `stop`: the flag the sequencer raises, and what happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunError {
    pub(crate) flag: &'static str,
    pub(crate) message: String,
}

/// Where a run stopped: at its end, with an error if it had one; or at a condition that the
/// trigger network does not know yet, at the time it is played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Progress {
    Done(Option<RunError>),
    Blocked(i64),
}

/// Why an instruction did not run.
enum Interruption {
    Error(RunError),
    Blocked(i64),
}

/// Lets `?` pass a [`RunError`] on as an interruption.
impl From<RunError> for Interruption {
    fn from(error: RunError) -> Self {
        Self::Error(error)
    }
}

/// What a calculation leaves for the jumps after it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Flags {
    is_zero: bool,
    is_negative: bool,
    is_carry: bool,
    is_overflow: bool,
}

/// A parameter that is set and waits for the next real-time instruction to take effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pending {
    Markers(u32),
    Frequency(u32),
    PhaseReset,
    Phase(u32),
    PhaseDelta(u32),
    Gains(u32, u32),
    Offsets(u32, u32),
}

/// The processor of a sequencer, which runs its program as far as the trigger network allows.
///
/// The `'a` is for the assembled program, which it reads without copying it.
pub(crate) struct Core<'a> {
    program: &'a Program,
    /// The address of the next instruction.
    counter: usize,
    executed_count: usize,
    /// `None` until the run ends; then the error it ended with, if it had one.
    done: Option<Option<RunError>>,
    /// `None` while every instruction is played.
    condition: Option<Condition>,
    counters: Counters,
    counting: [Counting; ADDRESS_COUNT],
    registers: [u32; REGISTER_COUNT],
    flags: Flags,
    time: i64,
    pending: Vec<Pending>,
    gains: [f64; 2],
    offsets: [f64; 2],
    markers: u32,
    nco_frequency: i64,
    /// The phase the NCO had accumulated at `phase_time`, and what was set apart from it.
    accumulated_phase: i64,
    relative_phase: i64,
    phase_time: i64,
    pub(crate) timeline: Timeline,
}

/// The first instruction of a program that the emulator does not run: a program with one is not
/// played.
pub(crate) fn get_unplayed_mnemonic(program: &Program) -> Option<&'static str> {
    for instruction in &program.instructions {
        if !is_played(instruction.mnemonic) {
            return Some(instruction.mnemonic);
        }
    }
    None
}

/// Runs a program from its first instruction to its `stop`, with the frequency its NCO starts
/// at, in quarter hertz, and no trigger.
///
/// What it did before an error is kept: the timeline is of the instructions that ran.
#[cfg(test)]
pub(crate) fn run_program(program: &Program, nco_frequency: i64) -> (Timeline, Option<RunError>) {
    let mut core = Core::new(program, nco_frequency, [Counting::default(); ADDRESS_COUNT]);
    let Progress::Done(error) = core.run(&Network::get_complete(Vec::new())) else {
        unreachable!("a network that knows all of its triggers decides every condition");
    };
    (core.timeline, error)
}

impl<'a> Core<'a> {
    /// A processor before its run, with the frequency its NCO starts at, in quarter hertz, and
    /// how it counts the triggers of each address.
    pub(crate) fn new(
        program: &'a Program,
        nco_frequency: i64,
        counting: [Counting; ADDRESS_COUNT],
    ) -> Self {
        Core {
            program,
            counter: 0,
            executed_count: 0,
            done: None,
            condition: None,
            counters: Counters::default(),
            counting,
            registers: [0; REGISTER_COUNT],
            flags: Flags::default(),
            time: 0,
            pending: Vec::new(),
            gains: [1.0, 1.0],
            offsets: [0.0, 0.0],
            markers: 0,
            nco_frequency,
            accumulated_phase: 0,
            relative_phase: 0,
            phase_time: 0,
            timeline: Timeline::default(),
        }
    }

    /// Runs on to the `stop`, or to a condition that the network does not know yet. The
    /// timeline is of the instructions that ran, and lasts until the time reached.
    pub(crate) fn run(&mut self, network: &Network) -> Progress {
        if let Some(error) = &self.done {
            return Progress::Done(error.clone());
        }
        let error = match self.execute_until_stop(network) {
            Ok(()) => None,
            Err(Interruption::Blocked(time)) => {
                // What it played is known as far as it ran.
                self.timeline.duration = self.time;
                return Progress::Blocked(time);
            }
            Err(Interruption::Error(error)) => Some(error),
        };
        self.timeline.duration = self.time;
        self.done = Some(error.clone());
        Progress::Done(error)
    }

    /// Executes one instruction after another until the `stop`.
    fn execute_until_stop(&mut self, network: &Network) -> Result<(), Interruption> {
        while self.executed_count < MAX_EXECUTED_COUNT {
            let Some(instruction) = self.program.instructions.get(self.counter) else {
                return Err(RunError {
                    flag: ILLEGAL_INSTRUCTION_FLAG,
                    message: "the program ran past its last instruction without a stop".to_owned(),
                }
                .into());
            };
            if instruction.mnemonic == "stop" {
                return Ok(());
            }
            let jump = self.execute(instruction, network)?;
            self.counter = jump.unwrap_or(self.counter + 1);
            self.executed_count += 1;
        }
        Err(RunError {
            flag: FORCED_STOP_FLAG,
            message: format!("the program ran {MAX_EXECUTED_COUNT} instructions without a stop"),
        }
        .into())
    }

    /// Executes one instruction, and gives where it jumps to if it does.
    fn execute(
        &mut self,
        instruction: &Instruction,
        network: &Network,
    ) -> Result<Option<usize>, Interruption> {
        let operands = instruction.operands.as_slice();
        if let Some(condition) = self.condition
            && is_conditional(instruction.mnemonic)
            && !self.check_condition(condition, network)?
        {
            self.skip(instruction, condition)?;
            return Ok(None);
        }
        match instruction.mnemonic {
            "nop" => {}
            "move" => self.write(operands[1], self.read(operands[0])),
            "not" => {
                let value = !self.read(operands[0]);
                self.flags = get_flags(u64::from(value), false, false);
                self.write(operands[1], value);
            }
            "cmp" | "test" => {
                let (left, right) = self.read_pair(operands);
                let calculation = if instruction.mnemonic == "cmp" {
                    "sub"
                } else {
                    "and"
                };
                let (_, flags) = calculate(calculation, left, right);
                self.flags = flags;
            }
            "jmp" => return Ok(Some(self.read(operands[0]) as usize)),
            "set_mrk" => self.pending.push(Pending::Markers(self.read(operands[0]))),
            "set_freq" => self
                .pending
                .push(Pending::Frequency(self.read(operands[0]))),
            "reset_ph" => self.pending.push(Pending::PhaseReset),
            "set_ph" => self.pending.push(Pending::Phase(self.read(operands[0]))),
            "set_ph_delta" => self
                .pending
                .push(Pending::PhaseDelta(self.read(operands[0]))),
            "set_awg_gain" => {
                let gains = Pending::Gains(self.read(operands[0]), self.read(operands[1]));
                self.pending.push(gains);
            }
            "set_awg_offs" => {
                let offsets = Pending::Offsets(self.read(operands[0]), self.read(operands[1]));
                self.pending.push(offsets);
            }
            "set_cond" => self.set_condition(operands),
            "upd_param" => {
                self.apply_pending();
                self.advance(operands[0], instruction)?;
            }
            "play" => self.play(instruction)?,
            "acquire" | "acquire_weighed" => self.acquire(instruction)?,
            "acquire_ttl" => self.switch_trigger_counting(instruction)?,
            "set_latch_en" => {
                let is_enabled = self.read(operands[0]) != 0;
                self.counters.enable(self.time, is_enabled);
                self.advance(operands[1], instruction)?;
            }
            "latch_rst" => {
                self.counters.reset(self.time);
                self.advance(operands[0], instruction)?;
            }
            "wait" | "wait_sync" => self.advance(operands[operands.len() - 1], instruction)?,
            "illegal" => {
                return Err(RunError {
                    flag: ILLEGAL_INSTRUCTION_FLAG,
                    message: format!("line {}: an illegal instruction", instruction.line),
                }
                .into());
            }
            name if is_jump_on_flags(name) => {
                if is_taken(name, self.flags) {
                    return Ok(Some(self.read(operands[0]) as usize));
                }
            }
            name if is_calculation(name) => {
                let (left, right) = self.read_pair(operands);
                let (value, flags) = calculate(name, left, right);
                self.flags = flags;
                self.write(operands[2], value as u32);
            }
            name => {
                return Err(RunError {
                    flag: ILLEGAL_REAL_TIME_FLAG,
                    message: format!(
                        "line {}: the emulator does not run {name}",
                        instruction.line
                    ),
                }
                .into());
            }
        }
        Ok(None)
    }

    /// Whether the condition that is set holds now. The run is blocked while the network does
    /// not know.
    fn check_condition(
        &mut self,
        condition: Condition,
        network: &Network,
    ) -> Result<bool, Interruption> {
        let is_met = self
            .counters
            .is_met(network, self.time, condition, &self.counting);
        match is_met {
            Some(is_met) => Ok(is_met),
            None => Err(Interruption::Blocked(self.time)),
        }
    }

    /// What is left of a real-time instruction whose condition does not hold: a wait of the
    /// condition's length, or nothing if the instruction takes no time.
    fn skip(&mut self, instruction: &Instruction, condition: Condition) -> Result<(), RunError> {
        if is_timed(instruction.mnemonic) {
            let duration = Operand::Immediate(condition.else_duration);
            self.advance(duration, instruction)?;
        }
        Ok(())
    }

    /// Executes `set_cond`: whether to play on a condition, and on which.
    fn set_condition(&mut self, operands: &[Operand]) {
        let is_enabled = self.read(operands[0]) != 0;
        self.condition = if is_enabled {
            Some(Condition {
                mask: self.read(operands[1]),
                operator: self.read(operands[2]),
                else_duration: self.read(operands[3]),
            })
        } else {
            None
        };
    }

    /// Executes `play`: starts a pair of waveforms.
    fn play(&mut self, instruction: &Instruction) -> Result<(), RunError> {
        let operands = instruction.operands.as_slice();
        self.apply_pending();
        let waveforms = [self.read(operands[0]), self.read(operands[1])];
        self.timeline.plays.push(Play {
            time: self.time,
            waveforms,
        });
        self.advance(operands[2], instruction)
    }

    /// Executes `acquire` or `acquire_weighed`: starts an acquisition into a bin.
    fn acquire(&mut self, instruction: &Instruction) -> Result<(), RunError> {
        let operands = instruction.operands.as_slice();
        self.apply_pending();
        let weights = if instruction.mnemonic == "acquire_weighed" {
            Some([self.read(operands[2]), self.read(operands[3])])
        } else {
            None
        };
        self.timeline.acquisitions.push(Acquisition {
            time: self.time,
            acquisition: self.read(operands[0]),
            bin: self.read(operands[1]),
            weights,
        });
        self.advance(operands[operands.len() - 1], instruction)
    }

    /// Executes `acquire_ttl`: switches the counting of triggers on an input on or off.
    fn switch_trigger_counting(&mut self, instruction: &Instruction) -> Result<(), RunError> {
        let operands = instruction.operands.as_slice();
        self.apply_pending();
        self.timeline.trigger_switches.push(TriggerSwitch {
            time: self.time,
            acquisition: self.read(operands[0]),
            bin: self.read(operands[1]),
            is_enabled: self.read(operands[2]) != 0,
        });
        self.advance(operands[3], instruction)
    }

    /// The number an operand stands for: what its register holds, or the number itself.
    fn read(&self, operand: Operand) -> u32 {
        match operand {
            Operand::Register(register) => self.registers[usize::from(register)],
            Operand::Immediate(value) => value,
        }
    }

    /// Writes into the register an operand names.
    fn write(&mut self, operand: Operand, value: u32) {
        if let Operand::Register(register) = operand {
            self.registers[usize::from(register)] = value;
        }
    }

    /// The two numbers of a calculation: the register is the left one wherever it stands.
    fn read_pair(&self, operands: &[Operand]) -> (u32, u32) {
        match (operands[0], operands[1]) {
            (Operand::Immediate(right), left @ Operand::Register(_)) => (self.read(left), right),
            (left, right) => (self.read(left), self.read(right)),
        }
    }

    /// Moves the time on by the duration of a real-time instruction.
    fn advance(&mut self, duration: Operand, instruction: &Instruction) -> Result<(), RunError> {
        let duration = self.read(duration);
        if duration < MIN_DURATION {
            return Err(RunError {
                flag: ILLEGAL_REAL_TIME_FLAG,
                message: format!(
                    "line {}: {} lasts {duration} ns, and a real-time instruction lasts at \
                     least {MIN_DURATION} ns",
                    instruction.line, instruction.mnemonic
                ),
            });
        }
        self.time += i64::from(duration);
        Ok(())
    }

    /// Applies the parameters set since the last real-time instruction, from now on.
    fn apply_pending(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        // The phase up to now turned at the frequency that applied until now.
        self.accumulated_phase = self.get_accumulated_phase();
        self.phase_time = self.time;
        // Taken out of `self`, so that `self` can be changed while the list is walked.
        for pending in std::mem::take(&mut self.pending) {
            self.apply(pending);
        }
        self.timeline.updates.push(Update {
            time: self.time,
            gains: self.gains,
            offsets: self.offsets,
            nco_frequency: self.nco_frequency,
            nco_phase: self.accumulated_phase,
            nco_offset: self.relative_phase,
            markers: self.markers,
        });
    }

    /// What the NCO has accumulated by now, in phase units within a turn.
    fn get_accumulated_phase(&self) -> i64 {
        // In 128 bits: a frequency times the time of a long run overflows 64.
        let turned = i128::from(self.nco_frequency) * i128::from(self.time - self.phase_time);
        let phase = i128::from(self.accumulated_phase) + turned;
        phase.rem_euclid(i128::from(PHASE_UNITS_PER_TURN)) as i64
    }

    /// Takes one parameter into those that apply.
    fn apply(&mut self, pending: Pending) {
        match pending {
            Pending::Markers(markers) => self.markers = markers,
            Pending::Frequency(frequency) => self.nco_frequency = i64::from(frequency as i32),
            Pending::PhaseReset => {
                self.accumulated_phase = 0;
                self.relative_phase = 0;
            }
            Pending::Phase(steps) => self.relative_phase = get_phase_units(i64::from(steps)),
            Pending::PhaseDelta(steps) => {
                let phase = self.relative_phase + i64::from(steps) * PHASE_UNITS_PER_STEP;
                self.relative_phase = phase.rem_euclid(PHASE_UNITS_PER_TURN);
            }
            Pending::Gains(first, second) => {
                self.gains = [get_full_scale(first), get_full_scale(second)];
            }
            Pending::Offsets(first, second) => {
                self.offsets = [get_full_scale(first), get_full_scale(second)];
            }
        }
    }
}

/// Whether an instruction is among those the emulator runs: a program with any other is not
/// played.
fn is_played(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "nop"
            | "stop"
            | "illegal"
            | "move"
            | "not"
            | "cmp"
            | "test"
            | "jmp"
            | "set_mrk"
            | "set_freq"
            | "reset_ph"
            | "set_ph"
            | "set_ph_delta"
            | "set_awg_gain"
            | "set_awg_offs"
            | "set_cond"
            | "upd_param"
            | "play"
            | "acquire"
            | "acquire_weighed"
            | "acquire_ttl"
            | "wait"
            | "wait_sync"
            | "set_latch_en"
            | "latch_rst"
    ) || is_jump_on_flags(mnemonic)
        || is_calculation(mnemonic)
}

/// Whether an instruction is played only if the condition that is set holds: the real-time
/// ones, but for `set_cond` and `wait_sync`.
fn is_conditional(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "set_mrk"
            | "set_freq"
            | "reset_ph"
            | "set_ph"
            | "set_ph_delta"
            | "set_awg_gain"
            | "set_awg_offs"
            | "upd_param"
            | "play"
            | "acquire"
            | "acquire_weighed"
            | "acquire_ttl"
            | "wait"
            | "set_latch_en"
            | "latch_rst"
    )
}

/// Whether a real-time instruction takes time; the others set what the next one applies.
fn is_timed(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "upd_param"
            | "play"
            | "acquire"
            | "acquire_weighed"
            | "acquire_ttl"
            | "wait"
            | "set_latch_en"
            | "latch_rst"
    )
}

/// Whether an instruction jumps on what the last calculation left.
fn is_jump_on_flags(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "jz" | "jnz"
            | "jo"
            | "jno"
            | "js"
            | "jns"
            | "jg"
            | "jge"
            | "jl"
            | "jle"
            | "ja"
            | "jae"
            | "jb"
            | "jbe"
    )
}

/// Whether an instruction writes a calculation on two numbers into a register.
fn is_calculation(mnemonic: &str) -> bool {
    matches!(
        mnemonic,
        "add"
            | "sub"
            | "and"
            | "or"
            | "xor"
            | "asl"
            | "asr"
            | "lsr"
            | "mulu16"
            | "muls16"
            | "mulu32l"
            | "muls32l"
            | "mulu32h"
            | "muls32h"
    )
}

/// Whether a jump is taken: what it tells of the two numbers the last calculation compared.
fn is_taken(mnemonic: &str, flags: Flags) -> bool {
    let is_less = flags.is_negative != flags.is_overflow;
    match mnemonic {
        "jz" => flags.is_zero,
        "jnz" => !flags.is_zero,
        "jo" => flags.is_overflow,
        "jno" => !flags.is_overflow,
        "js" => flags.is_negative,
        "jns" => !flags.is_negative,
        "jg" => !flags.is_zero && !is_less,
        "jge" => !is_less,
        "jl" => is_less,
        "jle" => flags.is_zero || is_less,
        "ja" => !flags.is_zero && !flags.is_carry,
        "jae" => !flags.is_carry,
        "jb" => flags.is_carry,
        _ => flags.is_zero || flags.is_carry,
    }
}

/// A calculation on two numbers of 32 bits: what it gives, of which a register keeps the low
/// 32 bits, and its flags.
fn calculate(name: &str, left: u32, right: u32) -> (u64, Flags) {
    let value = get_result(name, left, right);
    let (is_carry, is_overflow) = get_carry_and_overflow(name, left, right, value);
    (value, get_flags(value, is_carry, is_overflow))
}

/// What a calculation gives, in 64 bits.
fn get_result(name: &str, left: u32, right: u32) -> u64 {
    let (wide_left, wide_right) = (u64::from(left), u64::from(right));
    let (signed_left, signed_right) = (i64::from(left as i32), i64::from(right as i32));
    match name {
        "add" => wide_left + wide_right,
        "sub" => wide_left.wrapping_sub(wide_right),
        "and" => wide_left & wide_right,
        "or" => wide_left | wide_right,
        "xor" => wide_left ^ wide_right,
        "asl" if right < u64::BITS => wide_left << right,
        "asl" => 0,
        "asr" => (signed_left >> right.min(i64::BITS - 1)) as u64,
        "lsr" => wide_left.checked_shr(right).unwrap_or(0),
        "mulu16" => (wide_left & u64::from(LOW_16_BITS)) * (wide_right & u64::from(LOW_16_BITS)),
        "muls16" => (i64::from(left as i16) * i64::from(right as i16)) as u64,
        "muls32l" => (signed_left * signed_right) as u64,
        "muls32h" => ((signed_left * signed_right) >> u32::BITS) as u64,
        "mulu32h" => (wide_left * wide_right) >> u32::BITS,
        _ => wide_left * wide_right,
    }
}

/// The carry and the overflow flag of a calculation that gave `value`.
fn get_carry_and_overflow(name: &str, left: u32, right: u32, value: u64) -> (bool, bool) {
    let (signed_left, signed_right) = (i64::from(left as i32), i64::from(right as i32));
    let kept = i64::from(value as u32 as i32);
    match name {
        "add" => (value & CARRY_BIT != 0, signed_left + signed_right != kept),
        "sub" => (left < right, signed_left - signed_right != kept),
        "asl" => {
            let is_carry = value & CARRY_BIT != 0;
            (is_carry, right > 0 && is_carry != (value & SIGN_BIT != 0))
        }
        // The carry of a shift right is the last bit shifted out.
        "asr" if right > 0 => {
            let last_out = signed_left >> (right - 1).min(i64::BITS - 1);
            (last_out & 1 != 0, false)
        }
        "lsr" if right > 0 => {
            let last_out = u64::from(left).checked_shr(right - 1).unwrap_or(0);
            (last_out & 1 != 0, false)
        }
        _ => (false, false),
    }
}

/// The flags of a result, of which the low 32 bits count.
fn get_flags(value: u64, is_carry: bool, is_overflow: bool) -> Flags {
    Flags {
        is_zero: value as u32 == 0,
        is_negative: value & SIGN_BIT != 0,
        is_carry,
        is_overflow,
    }
}

/// A phase a program sets, in phase units within a turn.
fn get_phase_units(steps: i64) -> i64 {
    (steps * PHASE_UNITS_PER_STEP).rem_euclid(PHASE_UNITS_PER_TURN)
}

/// A gain or an offset: the low 16 bits of its value, as a fraction of full scale.
fn get_full_scale(value: u32) -> f64 {
    f64::from((value & LOW_16_BITS) as u16 as i16) / FULL_SCALE_STEPS
}

#[cfg(test)]
mod tests {
    use super::super::network::Trigger;
    use super::*;
    use crate::emulator::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble};

    fn run(source: &str) -> (Timeline, Option<RunError>) {
        let program = assemble(source, MAX_INSTRUCTION_COUNT).unwrap();
        run_program(&program, 0)
    }

    fn get_times(timeline: &Timeline) -> Vec<i64> {
        timeline.plays.iter().map(|play| play.time).collect()
    }

    #[test]
    fn a_loop_plays_once_for_each_count() {
        let (timeline, error) =
            run("move 3,R0\nstart: play 0,1,20\nwait 80\nloop R0,@start\nstop\n");

        assert_eq!(error, None);
        assert_eq!(get_times(&timeline), [0, 100, 200]);
        assert_eq!(timeline.duration, 300);
    }

    #[test]
    fn parameters_take_effect_at_the_next_real_time_instruction() {
        let source = "wait 100\nset_awg_gain 16384,-32768\nset_awg_offs 8192,0\nset_mrk 3\n\
                      wait 50\nupd_param 4\nstop\n";

        let (timeline, _) = run(source);

        assert_eq!(timeline.updates.len(), 1);
        let update = timeline.updates[0];
        assert_eq!(update.time, 150);
        assert_eq!(update.gains, [0.5, -1.0]);
        assert_eq!(update.offsets, [0.25, 0.0]);
        assert_eq!(update.markers, 3);
    }

    #[test]
    fn the_nco_accumulates_its_phase_and_keeps_what_is_set_apart() {
        // 250 MHz is a quarter of a turn each nanosecond.
        let source = "set_freq 1000000000\nupd_param 4\nset_ph_delta 250000000\nwait 5\n\
                      upd_param 4\nset_ph 500000000\nupd_param 4\nreset_ph\nupd_param 4\nstop\n";

        let (timeline, _) = run(source);

        let phases: Vec<(i64, i64)> = timeline
            .updates
            .iter()
            .map(|update| (update.nco_phase, update.nco_offset))
            .collect();
        let turn = PHASE_UNITS_PER_TURN;
        assert_eq!(
            phases,
            [(0, 0), (turn / 4, turn / 4), (turn / 4, turn / 2), (0, 0)]
        );
        assert_eq!(timeline.updates[0].nco_frequency, 1_000_000_000);
    }

    #[test]
    fn a_frequency_is_a_signed_number() {
        let (timeline, _) = run("set_freq -400\nupd_param 4\nstop\n");

        assert_eq!(timeline.updates[0].nco_frequency, -400);
    }

    #[test]
    fn an_acquisition_is_into_the_bin_a_register_counts() {
        let source = "move 0,R1\nmove 2,R0\nnext: acquire 1,R1,100\nadd R1,1,R1\n\
                      acquire_weighed 0,3,4,5,100\nloop R0,@next\nstop\n";

        let (timeline, _) = run(source);

        let bins: Vec<(u32, u32, Option<[u32; 2]>)> = timeline
            .acquisitions
            .iter()
            .map(|acquired| (acquired.acquisition, acquired.bin, acquired.weights))
            .collect();
        assert_eq!(
            bins,
            [
                (1, 0, None),
                (0, 3, Some([4, 5])),
                (1, 1, None),
                (0, 3, Some([4, 5]))
            ]
        );
    }

    #[test]
    fn jumps_compare_signed_and_unsigned_numbers() {
        // -1 is below 1 as a signed number, and above it as an unsigned one.
        let source = "move -1,R0\nnop\ncmp R0,1\njl @signed\nplay 9,9,4\n\
                      signed: cmp R0,1\nja @unsigned\nplay 8,8,4\nunsigned: jlt R0,5,@end\n\
                      play 0,0,4\nend: stop\n";

        let (timeline, error) = run(source);

        assert_eq!(error, None);
        assert_eq!(timeline.plays.len(), 1);
        assert_eq!(timeline.plays[0].waveforms, [0, 0]);
    }

    #[test]
    fn calculations_keep_the_low_32_bits() {
        let cases = [
            ("add", u32::MAX, 2, 1),
            ("sub", 1, 2, u32::MAX),
            ("asl", 0x8000_0001, 1, 2),
            ("asr", 0x8000_0000, 4, 0xF800_0000),
            ("lsr", 0x8000_0000, 4, 0x0800_0000),
            ("mulu16", 0x1_0003, 5, 15),
            ("muls16", 0xFFFF, 2, 0xFFFF_FFFE),
            ("muls32l", 0xFFFF_FFFF, 3, 0xFFFF_FFFD),
            ("xor", 0b1100, 0b1010, 0b0110),
        ];

        for (name, left, right, expected) in cases {
            assert_eq!(calculate(name, left, right).0 as u32, expected, "{name}");
        }
        assert_eq!(calculate("mulu32h", u32::MAX, 2).0 as u32, 1);
        assert_eq!(calculate("muls32h", u32::MAX, 2).0 as u32, u32::MAX);
    }

    #[test]
    fn a_wait_shorter_than_4_ns_stops_the_program_with_what_it_played() {
        let (timeline, error) = run("play 0,0,20\nmove 3,R0\nwait R0\nplay 1,1,20\nstop\n");

        assert_eq!(error.unwrap().flag, ILLEGAL_REAL_TIME_FLAG);
        assert_eq!(get_times(&timeline), [0]);
    }

    #[test]
    fn a_program_with_no_stop_is_an_error() {
        assert_eq!(run("wait 4\n").1.unwrap().flag, ILLEGAL_INSTRUCTION_FLAG);
        assert_eq!(run("a: jmp @a\n").1.unwrap().flag, FORCED_STOP_FLAG);
    }

    #[test]
    fn a_program_with_an_instruction_of_a_qtm_is_not_played() {
        let get_unplayed =
            |source: &str| get_unplayed_mnemonic(&assemble(source, MAX_INSTRUCTION_COUNT).unwrap());

        assert_eq!(get_unplayed("set_cond 0,0,0,4\nplay 0,0,4\nstop\n"), None);
        assert_eq!(get_unplayed("set_cond 1,1,0,4\nstop\n"), None);
        assert_eq!(get_unplayed("acquire_ttl 0,0,1,4\nstop\n"), None);
        assert_eq!(
            get_unplayed("set_digital 1,1,4\nstop\n"),
            Some("set_digital")
        );
        // Which register takes which half of the product is not known.
        assert_eq!(get_unplayed("mulu32 R0,R1,R2,R3\nstop\n"), Some("mulu32"));
    }

    /// The conditional of `qblox-scheduler`: a pulse if address 1 was counted, else a wait.
    const CONDITIONAL: &str = "set_latch_en 1,4\nlatch_rst 96\n\
        set_cond 1,1,0,4\nset_ph_delta 100\nplay 0,1,20\nset_cond 1,1,1,4\nupd_param 20\n\
        set_cond 0,0,0,0\nplay 0,1,4\nstop\n";

    fn run_on(source: &str, triggers: &[i64]) -> Core<'static> {
        let program = Box::leak(Box::new(assemble(source, MAX_INSTRUCTION_COUNT).unwrap()));
        let triggers = triggers.iter().map(|&time| Trigger { time, address: 1 });
        let network = Network::get_complete(triggers.collect());
        let mut core = Core::new(program, 0, [Counting::default(); ADDRESS_COUNT]);
        assert_eq!(core.run(&network), Progress::Done(None));
        core
    }

    #[test]
    fn a_conditional_plays_if_a_trigger_was_counted_and_lasts_as_long_if_not() {
        let played = run_on(CONDITIONAL, &[50]);
        let skipped = run_on(CONDITIONAL, &[]);

        assert_eq!(get_times(&played.timeline), [100, 124]);
        assert_eq!(get_times(&skipped.timeline), [124]);
        assert_eq!(played.timeline.duration, skipped.timeline.duration);
        // What a skipped instruction would have set is not set.
        let offsets: Vec<i64> = skipped
            .timeline
            .updates
            .iter()
            .map(|u| u.nco_offset)
            .collect();
        assert!(offsets.iter().all(|&offset| offset == 0));
        assert_ne!(played.timeline.updates[0].nco_offset, 0);
    }

    #[test]
    fn a_trigger_before_the_latch_is_reset_is_forgotten() {
        assert_eq!(get_times(&run_on(CONDITIONAL, &[2]).timeline), [124]);
        assert_eq!(get_times(&run_on(CONDITIONAL, &[4]).timeline), [124]);
        assert_eq!(get_times(&run_on(CONDITIONAL, &[5]).timeline), [100, 124]);
        // Each instruction plays on what is counted when it is played.
        assert_eq!(get_times(&run_on(CONDITIONAL, &[101]).timeline), [108]);
    }

    #[test]
    fn a_processor_waits_at_a_condition_the_network_does_not_know_and_goes_on_from_there() {
        let program = assemble(CONDITIONAL, MAX_INSTRUCTION_COUNT).unwrap();
        let mut core = Core::new(&program, 0, [Counting::default(); ADDRESS_COUNT]);
        let mut network = Network::default();

        assert_eq!(core.run(&network), Progress::Blocked(100));
        assert_eq!(core.run(&network), Progress::Blocked(100));
        network.add(
            vec![Trigger {
                time: 60,
                address: 1,
            }],
            200,
        );
        assert_eq!(core.run(&network), Progress::Done(None));
        assert_eq!(get_times(&core.timeline), [100, 124]);
    }
}

/// The processor against the one of tergite-twin it was ported from, on the programs of
/// `tests/reference/q1_timelines.py`.
#[cfg(test)]
mod reference_tests {
    use serde_json::Value;

    use super::*;
    use crate::emulator::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble};

    const FIXTURE: &str = include_str!("../../../../tests/fixtures/q1_timelines.json");
    const FIRST_JUMP_REGISTER: usize = 10;
    const QUARTER_HERTZ_PER_HERTZ: f64 = 4.0;
    /// tergite-twin keeps a phase as a float of radians.
    const PHASE_TOLERANCE: f64 = 1e-9;

    /// The program `get_calculation_program` of the reference script writes.
    fn get_calculation_program(name: &str, edges: &[i64], jumps: &[&str]) -> String {
        let mut lines: Vec<String> = Vec::new();
        for a in edges {
            for b in edges {
                let case = lines.len();
                lines.extend([format!("move {a},R0"), format!("move {b},R1")]);
                lines.extend(
                    (0..jumps.len())
                        .map(|index| format!("move 0,R{}", FIRST_JUMP_REGISTER + index)),
                );
                lines.push(format!("{name} R0,R1,R2"));
                for (index, jump) in jumps.iter().enumerate() {
                    lines.extend([
                        format!("{jump} @skip_{case}_{index}"),
                        format!("move 1,R{}", FIRST_JUMP_REGISTER + index),
                        format!("skip_{case}_{index}: nop"),
                    ]);
                }
                lines.push("move 0,R3".to_owned());
                for index in 0..jumps.len() {
                    let register = FIRST_JUMP_REGISTER + index;
                    lines.extend([
                        format!("asl R{register},{index},R4"),
                        "or R3,R4,R3".to_owned(),
                    ]);
                }
                lines.push("play R2,R3,4".to_owned());
            }
        }
        lines.push("stop\n".to_owned());
        lines.join("\n")
    }

    fn get_numbers(value: &Value) -> Vec<i64> {
        let numbers = value.as_array().unwrap().iter();
        numbers.map(|number| number.as_i64().unwrap()).collect()
    }

    fn get_pair(value: &Value) -> [f64; 2] {
        [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
    }

    /// How far two phases in turns are apart, the short way round.
    fn get_phase_distance(units: i64, turns: &Value) -> f64 {
        let difference = units as f64 / PHASE_UNITS_PER_TURN as f64 - turns.as_f64().unwrap();
        (difference - difference.round()).abs()
    }

    #[test]
    fn programs_run_as_tergite_twin_runs_them() {
        let fixtures: Vec<Value> = serde_json::from_str(FIXTURE).unwrap();
        assert!(fixtures.len() > 10);
        for fixture in &fixtures {
            let name = fixture["name"].as_str().unwrap();
            let jumps: Vec<&str> = fixture["jumps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|jump| jump.as_str().unwrap())
                .collect();
            let source = match fixture["program"].as_str() {
                Some(program) => program.to_owned(),
                None => get_calculation_program(name, &get_numbers(&fixture["edges"]), &jumps),
            };
            let program = assemble(&source, MAX_INSTRUCTION_COUNT).unwrap();
            let frequency = fixture["nco_frequency"].as_f64().unwrap() * QUARTER_HERTZ_PER_HERTZ;

            let (timeline, error) = run_program(&program, frequency as i64);

            assert_eq!(error, None, "{name}");
            assert_eq!(
                timeline.duration,
                fixture["duration"].as_i64().unwrap(),
                "{name}"
            );
            let plays: Vec<Vec<i64>> = timeline
                .plays
                .iter()
                .map(|play| {
                    let [first, second] = play.waveforms.map(i64::from);
                    vec![play.time, first, second]
                })
                .collect();
            let expected: Vec<Vec<i64>> = fixture["plays"]
                .as_array()
                .unwrap()
                .iter()
                .map(get_numbers)
                .collect();
            for (index, (played, expected)) in plays.iter().zip(&expected).enumerate() {
                assert_eq!(played, expected, "{name}: play {index}");
            }
            assert_eq!(plays.len(), expected.len(), "{name}");
            let acquisitions: Vec<Vec<i64>> = timeline
                .acquisitions
                .iter()
                .map(|acquired| {
                    let weights = acquired.weights.iter().flatten().copied();
                    let numbers = [acquired.acquisition, acquired.bin]
                        .into_iter()
                        .chain(weights);
                    [acquired.time]
                        .into_iter()
                        .chain(numbers.map(i64::from))
                        .collect()
                })
                .collect();
            let expected: Vec<Vec<i64>> = fixture["acquisitions"]
                .as_array()
                .unwrap()
                .iter()
                .map(get_numbers)
                .collect();
            assert_eq!(acquisitions, expected, "{name}");
            let expected = fixture["updates"].as_array().unwrap();
            assert_eq!(timeline.updates.len(), expected.len(), "{name}");
            for (index, (update, expected)) in timeline.updates.iter().zip(expected).enumerate() {
                let place = format!("{name}: update {index}");
                assert_eq!(update.time, expected["time"].as_i64().unwrap(), "{place}");
                assert_eq!(update.gains, get_pair(&expected["gains"]), "{place}");
                assert_eq!(update.offsets, get_pair(&expected["offsets"]), "{place}");
                assert_eq!(
                    i64::from(update.markers),
                    expected["markers"].as_i64().unwrap(),
                    "{place}"
                );
                assert_eq!(
                    update.nco_frequency as f64 / QUARTER_HERTZ_PER_HERTZ,
                    expected["nco_frequency"].as_f64().unwrap(),
                    "{place}"
                );
                let phase = get_phase_distance(update.nco_phase, &expected["nco_phase"]);
                let offset = get_phase_distance(update.nco_offset, &expected["nco_offset"]);
                assert!(
                    phase < PHASE_TOLERANCE && offset < PHASE_TOLERANCE,
                    "{place}"
                );
            }
        }
    }
}
