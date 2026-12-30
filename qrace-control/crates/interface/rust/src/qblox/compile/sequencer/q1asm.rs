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

//! The Q1ASM of a sequencer's program, written from its operations.

use crate::error::{Error, ErrorKind, Result};

use super::settings::get_default_markers;
use super::{
    Data, FULL_SCALE, Group, MAX_INSTRUCTIONS_QCM, MAX_INSTRUCTIONS_QRM,
    MIN_TIME_BETWEEN_ACQUISITIONS, NCO_FREQUENCY_STEPS_PER_HERTZ, NCO_PHASE_STEPS_PER_DEGREE,
    SequencerInput, add_port_clock, get_error, get_gains, get_marker,
};
use crate::qblox::compile::assign::{Sequencer, has_acquisitions};
use crate::qblox::compile::instructions::SequencerSettings;
use crate::qblox::compile::operations::{
    Acquisition, Operation, OperationKind, Pulse, SCHEDULE_START, is_parameter,
};
use crate::qblox::compile::program::{LoopKind, MIN_TIME_BETWEEN_OPERATIONS, Program};
use crate::qblox::compile::settings::MAX_NCO_FREQUENCY;
use crate::qblox::compile::stepped::{self, Step};
use crate::qblox::compile::{is_within, timetag};

/// The Q1ASM of a sequencer: what sets it up, then its operations, one after the other in
/// time. Each group of integrations is given the register that counts its bins.
pub(super) fn write_program(
    input: &SequencerInput,
    settings: &SequencerSettings,
    operations: &[Operation],
    data: &[Data],
    groups: &mut [Group],
) -> Result<String> {
    let mut program = Program::new();
    write_preamble(&mut program, input, settings, operations, groups)?;
    write_operations(&mut program, input, operations, data, groups)?;
    program.emit("stop", &[], "");
    check_instruction_count(&program, input.sequencer)?;
    Ok(program.get_text())
}

/// Writes what is done once, before the repetitions of the schedule.
fn write_preamble(
    program: &mut Program,
    input: &SequencerInput,
    settings: &SequencerSettings,
    operations: &[Operation],
    groups: &mut [Group],
) -> Result<()> {
    let sequencer = input.sequencer;
    if timetag::is_timetag(sequencer) {
        timetag::write_thresholds(program, settings);
    } else {
        let markers = get_default_markers(sequencer, input.rf_output_mode);
        program.emit(
            "set_mrk",
            &[markers.to_string()],
            &format!("set markers to {markers} (init)"),
        );
    }
    let has_conditional = operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::ConditionalBegin { .. }));
    if has_conditional {
        // Count the triggers of the trigger network.
        let args = ["1".to_owned(), MIN_TIME_BETWEEN_OPERATIONS.to_string()];
        program.emit("set_latch_en", &args, "");
    }
    program.emit("wait_sync", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
    program.emit("upd_param", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
    for group in groups {
        group.register = program.allocate_bin_register(group.is_appended)?;
        program.emit(
            "move",
            &[group.bin_offset.to_string(), format!("R{}", group.register)],
            "Initialize acquisition bin_idx for acq. group",
        );
    }
    let latency = input.latency;
    program.auto_wait(
        MIN_TIME_BETWEEN_OPERATIONS + latency,
        false,
        Some(&format!(
            "latency correction of {MIN_TIME_BETWEEN_OPERATIONS} + {latency} ns"
        )),
    )
}

/// Writes the waits and the instructions of the operations.
fn write_operations(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    data: &[Data],
    groups: &[Group],
) -> Result<()> {
    let sequencer = input.sequencer;
    // The registers of what steps in each loop that is open.
    let mut stepped: Vec<OpenSteps> = Vec::new();
    for (position, (operation, data)) in operations.iter().zip(data).enumerate() {
        wait_for(program, sequencer, operations, operation)?;
        let is_written = write_stepped(program, input, operations, position, data, &mut stepped)
            .map_err(|error| add_port_clock(sequencer, error))?;
        if !is_written {
            write_operation(program, input, operation, data, groups)
                .map_err(|error| add_port_clock(sequencer, error))?;
        }
    }
    Ok(())
}

/// Writes the wait up to the time of an operation, and refuses one that comes too soon.
fn wait_for(
    program: &mut Program,
    sequencer: &Sequencer,
    operations: &[Operation],
    operation: &Operation,
) -> Result<()> {
    let wait = operation.time - program.get_elapsed_time();
    if wait > 0 {
        return program
            .auto_wait(wait, true, None)
            .map_err(|error| get_error(sequencer, error.message));
    }
    // What idles, or is a wait itself, is where it is listed also if that is past.
    let is_wait = operation.kind == OperationKind::Idle
        || matches!(operation.kind, OperationKind::SteppedWait { .. });
    if wait == 0 || is_wait {
        return Ok(());
    }
    if let Some(message) = get_short_fault(operations, operation.time) {
        return Err(get_error(sequencer, message));
    }
    let what = if is_parameter(&operation.kind) {
        "a parameter is set"
    } else {
        "an operation starts"
    };
    Err(get_error(
        sequencer,
        format!(
            "{what} at {} ns, {} ns before what is ahead of it in the schedule is done; \
             operations on one port and clock start {MIN_TIME_BETWEEN_OPERATIONS} ns apart or \
             more, and a parameter is set before what plays at the same time",
            operation.time - SCHEDULE_START,
            -wait
        ),
    ))
}

/// Refuses a program that has more instructions than the sequencer holds.
fn check_instruction_count(program: &Program, sequencer: &Sequencer) -> Result<()> {
    let max_instructions = if timetag::is_timetag(sequencer) {
        timetag::MAX_INSTRUCTIONS_QTM
    } else if has_acquisitions(sequencer.module_type) {
        MAX_INSTRUCTIONS_QRM
    } else {
        MAX_INSTRUCTIONS_QCM
    };
    let instruction_count = program.get_instruction_count();
    if instruction_count > max_instructions {
        return Err(get_error(
            sequencer,
            format!(
                "its program is {instruction_count} instructions; a {} holds {max_instructions}",
                sequencer.module_type
            ),
        ));
    }
    Ok(())
}

/// The registers of the parameters that step in a loop that is open.
struct OpenSteps {
    passes: u32,
    registers: Vec<stepped::Registers>,
}

/// Writes what the operation at `position` does about parameters that step, and says whether
/// that is all it is.
fn write_stepped(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    position: usize,
    data: &Data,
    open: &mut Vec<OpenSteps>,
) -> Result<bool> {
    match &operations[position].kind {
        OperationKind::RepeatBegin {
            repetitions, steps, ..
        } => {
            let loop_steps = open_steps(program, input, operations, position, steps, *repetitions)?;
            open.push(loop_steps);
            // The loop itself is written as any other.
            Ok(false)
        }
        OperationKind::RepeatEnd => {
            let Some(closed) = open.pop() else {
                return Ok(false);
            };
            close_steps(program, &closed)?;
            Ok(true)
        }
        _ => write_step_use(program, &operations[position], data, open.last()),
    }
}

/// Gives the registers of each step of the loop that opens at `position` their first values.
fn open_steps(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    position: usize,
    steps: &[Step],
    passes: u32,
) -> Result<OpenSteps> {
    let mut registers = Vec::with_capacity(steps.len());
    for (slot, step) in steps.iter().enumerate() {
        let loop_step = write_step(program, input, operations, position, slot, step, passes)?;
        registers.push(loop_step);
    }
    Ok(OpenSteps { passes, registers })
}

/// Steps what steps in a loop, closes the loop, and frees the registers.
fn close_steps(program: &mut Program, closed: &OpenSteps) -> Result<()> {
    let mut extra = 0;
    for registers in &closed.registers {
        registers.emit_step(program);
        extra += registers.get_extra_time(closed.passes);
    }
    program.end_stretched_loop(extra)?;
    for registers in closed.registers.iter().rev() {
        registers.free(program);
    }
    Ok(())
}

/// Writes an operation that uses what steps in the innermost loop, `open`, and says whether
/// the operation is one.
fn write_step_use(
    program: &mut Program,
    operation: &Operation,
    data: &Data,
    open: Option<&OpenSteps>,
) -> Result<bool> {
    let slot = match operation.kind {
        OperationKind::Pulse(Pulse {
            step: Some(slot), ..
        })
        | OperationKind::SteppedOffset { slot }
        | OperationKind::SteppedShiftPhase { slot, .. }
        | OperationKind::SteppedFrequency { slot }
        | OperationKind::SteppedWait { slot, .. } => slot,
        _ => return Ok(false),
    };
    let in_no_loop = || Error::new(ErrorKind::InvalidInput, "a parameter steps in no loop");
    let open = open.ok_or_else(in_no_loop)?;
    let registers = open.registers.get(slot).ok_or_else(in_no_loop)?;
    match (&operation.kind, data) {
        (OperationKind::SteppedOffset { .. }, _) => registers.emit_offset(program)?,
        (OperationKind::SteppedShiftPhase { degrees, .. }, _) => {
            registers.emit_phase(program, get_phase_steps(*degrees))?;
        }
        (OperationKind::SteppedFrequency { .. }, _) => registers.emit_frequency(program)?,
        (OperationKind::SteppedWait { duration, .. }, _) => {
            let end = operation.time + duration;
            let first = end - program.get_elapsed_time();
            let least = registers.emit_wait(program, first, open.passes)?;
            program.add_elapsed_time(first);
            program.shorten(first - least);
        }
        (
            OperationKind::Pulse(pulse),
            Data::Pulse {
                index_i, index_q, ..
            },
        ) => {
            check_pulse_distance(program)?;
            let name = pulse.name;
            match get_waveform_indices(*index_i, *index_q) {
                Some((first, second)) => {
                    registers.emit_gain(program, name)?;
                    emit_play(program, first, second, pulse);
                }
                None => emit_silent(program, name),
            }
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Gives the registers of a step of the loop that opens at `position` their first values.
fn write_step(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    position: usize,
    slot: usize,
    step: &Step,
    passes: u32,
) -> Result<stepped::Registers> {
    match *step {
        Step::Gain { first, step, full } => {
            let largest = find_stepped_pulse(&operations[position + 1..], slot);
            // The gain of each path for an amplitude of 1, from that of the largest.
            let gains = match largest {
                Some(pulse) => get_gains(pulse)?,
                None => [0.0, 0.0],
            };
            let values = gains.map(|gain| {
                let per_amplitude = gain / full * FULL_SCALE;
                (first * per_amplitude, step * per_amplitude)
            });
            stepped::Registers::gain(program, values, passes)
        }
        Step::Frequency { first, step } => {
            let steps_of_step = step * NCO_FREQUENCY_STEPS_PER_HERTZ;
            if (steps_of_step - steps_of_step.round()).abs() > 1e-6 {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "a frequency steps by {step} Hz; it steps by whole quarters of a hertz"
                    ),
                ));
            }
            let last = first + step * f64::from(passes.saturating_sub(1));
            get_frequency_steps(input, Some(last))?;
            let start = get_frequency_steps(input, Some(first))?;
            stepped::Registers::frequency(program, start, to_integer(steps_of_step))
        }
        Step::Phase { first, step } => {
            stepped::Registers::phase(program, get_phase_steps(first), get_phase_steps(step))
        }
        Step::Wait { step } => stepped::Registers::wait(program, step),
    }
}

/// The pulse of a loop that plays with the gain of a step: `body` is what follows the opening
/// of the loop. A pulse of a loop inside it is not one of its own.
fn find_stepped_pulse(body: &[Operation], slot: usize) -> Option<&Pulse> {
    let mut depth = 0;
    for operation in body {
        match &operation.kind {
            OperationKind::RepeatBegin { .. } => depth += 1,
            OperationKind::RepeatEnd if depth == 0 => break,
            OperationKind::RepeatEnd => depth -= 1,
            OperationKind::Pulse(pulse) if depth == 0 && pulse.step == Some(slot) => {
                return Some(pulse);
            }
            _ => {}
        }
    }
    None
}

/// Degrees as steps of 1e-9 turns, less than a turn.
fn get_phase_steps(degrees: f64) -> u32 {
    let steps = to_integer(degrees.rem_euclid(360.0) * NCO_PHASE_STEPS_PER_DEGREE);
    u32::try_from(steps.rem_euclid(1_000_000_000)).unwrap_or_default()
}

/// What `set_freq` takes the clock of the sequencer to a frequency with, or back to its own.
fn get_frequency_steps(input: &SequencerInput, frequency: Option<f64>) -> Result<i64> {
    let clock = &input.sequencer.clock;
    let (Some(modulation_freq), Some(clock_frequency)) = (
        input.modulation.modulation_freq,
        input.schedule.clocks.get(clock),
    ) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the frequency of the clock '{clock}' is set, and it has none to start from"),
        ));
    };
    let new_frequency = match frequency {
        Some(new) => modulation_freq + new - clock_frequency,
        None => modulation_freq,
    };
    if !is_within(new_frequency, MAX_NCO_FREQUENCY) {
        let target = match frequency {
            Some(frequency) => format!("{frequency} Hz"),
            None => "its own frequency".to_owned(),
        };
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "setting the clock '{clock}' to {target} takes the sequencer to {new_frequency} \
                 Hz; it reaches -{MAX_NCO_FREQUENCY} Hz to {MAX_NCO_FREQUENCY} Hz"
            ),
        ));
    }
    Ok(to_integer(new_frequency * NCO_FREQUENCY_STEPS_PER_HERTZ))
}

/// Checks that a pulse starting now is far enough from the one before it, and notes it.
fn check_pulse_distance(program: &mut Program) -> Result<()> {
    let elapsed_time = program.get_elapsed_time();
    if let Some(last) = program.time_last_pulse
        && elapsed_time - last < MIN_TIME_BETWEEN_OPERATIONS
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a pulse starts at {} ns and the one before it at {} ns; pulses start \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns apart or more",
                elapsed_time - SCHEDULE_START,
                last - SCHEDULE_START
            ),
        ));
    }
    program.time_last_pulse = Some(elapsed_time);
    Ok(())
}

/// The waveforms that paths I and Q play: a path that has none plays that of the other, and
/// its gain keeps it silent. None if neither has one.
fn get_waveform_indices(index_i: Option<u32>, index_q: Option<u32>) -> Option<(u32, u32)> {
    match (index_i.or(index_q), index_q.or(index_i)) {
        (Some(first), Some(second)) => Some((first, second)),
        _ => None,
    }
}

fn emit_play(program: &mut Program, first: u32, second: u32, pulse: &Pulse) {
    program.emit(
        "play",
        &[
            first.to_string(),
            second.to_string(),
            MIN_TIME_BETWEEN_OPERATIONS.to_string(),
        ],
        &format!("play {} ({} ns)", pulse.name, pulse.duration),
    );
}

/// Writes what takes the place of a `play` of a pulse that is too weak to be played.
fn emit_silent(program: &mut Program, name: &str) {
    program.emit(
        "upd_param",
        &[MIN_TIME_BETWEEN_OPERATIONS.to_string()],
        &format!("{name} has too low amplitude to be played, updating parameters instead"),
    );
}

/// Writes the instructions of an operation in which nothing steps.
fn write_operation(
    program: &mut Program,
    input: &SequencerInput,
    operation: &Operation,
    data: &Data,
    groups: &[Group],
) -> Result<()> {
    match (&operation.kind, data) {
        (OperationKind::LoopBegin { repetitions }, _) => {
            program.begin_loop(*repetitions, LoopKind::Repetition)?;
        }
        (
            OperationKind::RepeatBegin {
                repetitions,
                is_swept,
                ..
            },
            _,
        ) => {
            let kind = if *is_swept {
                LoopKind::Swept
            } else {
                LoopKind::Counted
            };
            program.begin_loop(*repetitions, kind)?;
        }
        (OperationKind::LoopEnd | OperationKind::RepeatEnd, _) => program.end_loop()?,
        (OperationKind::Assign { variable, value }, _) => program.assign(*variable, *value)?,
        (OperationKind::AddToVariable { variable, amount }, _) => {
            program.add_to_variable(*variable, *amount)?;
        }
        (OperationKind::VariableOffset { variable }, _) => {
            program.emit_variable_offset(*variable, "setting offset for VoltageOffset")?;
        }
        (OperationKind::ClearOffset, _) => {
            let args = ["0".to_owned(), "0".to_owned()];
            program.emit("set_awg_offs", &args, "setting offset for VoltageOffset");
        }
        (OperationKind::Idle, _) => {}
        (OperationKind::ConditionalBegin { mask, operator }, _) => {
            program.begin_conditional(*mask, *operator)?;
        }
        (OperationKind::ConditionalEnd, _) => program.end_conditional()?,
        (OperationKind::LatchReset, _) => {
            program.emit(
                "latch_rst",
                &[MIN_TIME_BETWEEN_OPERATIONS.to_string()],
                "reset trigger count",
            );
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        // A QTM has no oscillator to set back.
        (OperationKind::ResetPhase, _) if timetag::is_timetag(input.sequencer) => {}
        (OperationKind::ResetPhase, _) => {
            program.emit("reset_ph", &[], "");
        }
        (OperationKind::Timestamp, _) => {
            program.emit("set_time_ref", &[], "count time tags from here");
        }
        (OperationKind::Markers { is_on, fine_delay }, _)
            if timetag::is_timetag(input.sequencer) =>
        {
            timetag::write_digital(program, *is_on, *fine_delay)?;
        }
        (OperationKind::ShiftPhase { degrees }, _) => {
            if *degrees != 0.0 {
                let steps = to_integer(degrees.rem_euclid(360.0) * NCO_PHASE_STEPS_PER_DEGREE);
                program.emit("set_ph_delta", &[steps.to_string()], "increment nco phase");
            }
        }
        (OperationKind::SetFrequency { frequency }, _) => {
            let steps = get_frequency_steps(input, *frequency)?;
            program.emit("set_freq", &[steps.to_string()], "Update NCO frequency");
        }
        (OperationKind::Offset { path_i, path_q }, _) => {
            let args = [get_steps(*path_i, "offset")?, get_steps(*path_q, "offset")?];
            program.emit("set_awg_offs", &args, "setting offset for VoltageOffset");
        }
        (OperationKind::Markers { is_on, .. }, _) => write_marker(program, input, *is_on),
        (OperationKind::UpdateParameters, _) => {
            program.emit("upd_param", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        (
            OperationKind::Pulse(pulse),
            Data::Pulse {
                gain_i,
                gain_q,
                index_i,
                index_q,
            },
        ) => {
            let indices = get_waveform_indices(*index_i, *index_q);
            write_pulse(program, pulse, [*gain_i, *gain_q], indices)?;
        }
        (
            OperationKind::Acquisition(acquisition),
            Data::Acquisition {
                weights,
                group,
                index,
            },
        ) => {
            let group = group.map(|group| &groups[group]);
            write_any_acquisition(program, input, acquisition, *weights, group, *index)?;
        }
        (
            OperationKind::SteppedOffset { .. }
            | OperationKind::SteppedShiftPhase { .. }
            | OperationKind::SteppedFrequency { .. }
            | OperationKind::SteppedWait { .. },
            _,
        ) => {
            debug_assert!(false, "{operation:?} is written as it steps");
        }
        (OperationKind::Pulse(_) | OperationKind::Acquisition(_), _) => {
            // Data is generated for every pulse and acquisition before the program is written.
            debug_assert!(false, "{operation:?} has no data");
        }
    }
    Ok(())
}

/// Sets the marker of a marker pulse, or sets it back.
fn write_marker(program: &mut Program, input: &SequencerInput, is_on: bool) {
    let default = get_default_markers(input.sequencer, input.rf_output_mode);
    let (markers, what) = if is_on {
        (default | get_marker(input.sequencer), "marker pulse")
    } else {
        (default, "default, marker pulse")
    };
    program.emit(
        "set_mrk",
        &[markers.to_string()],
        &format!("set markers to {markers} ({what})"),
    );
}

/// Sets the gains of a pulse and plays it: `gains` and `indices` are of paths I and Q.
fn write_pulse(
    program: &mut Program,
    pulse: &Pulse,
    gains: [f64; 2],
    indices: Option<(u32, u32)>,
) -> Result<()> {
    check_pulse_distance(program)?;
    let name = pulse.name;
    match indices {
        Some((first, second)) => {
            let [gain_i, gain_q] = gains;
            let steps = [get_steps(gain_i, "gain")?, get_steps(gain_q, "gain")?];
            program.emit("set_awg_gain", &steps, &format!("setting gain for {name}"));
            emit_play(program, first, second, pulse);
        }
        None => emit_silent(program, name),
    }
    program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
    Ok(())
}

/// Writes an acquisition: of a QTM, a count of triggers, or an integration or a trace.
fn write_any_acquisition(
    program: &mut Program,
    input: &SequencerInput,
    acquisition: &Acquisition,
    weights: Option<(u32, u32)>,
    group: Option<&Group>,
    index: u32,
) -> Result<()> {
    let start = program.get_elapsed_time();
    program.set_acquisition_time(start, MIN_TIME_BETWEEN_ACQUISITIONS)?;
    if timetag::is_timetag(input.sequencer) {
        let register = group.map(|group| group.register);
        timetag::write_acquisition(program, acquisition, register, index)?;
    } else if acquisition.is_count() {
        write_count(program, acquisition, group, index);
    } else {
        write_acquisition(program, acquisition, weights, group, index)?;
    }
    Ok(())
}

/// Writes an integration, weighted or not, or a trace, which has no group.
fn write_acquisition(
    program: &mut Program,
    acquisition: &Acquisition,
    weights: Option<(u32, u32)>,
    group: Option<&Group>,
    index: u32,
) -> Result<()> {
    let duration = MIN_TIME_BETWEEN_OPERATIONS.to_string();
    let index = index.to_string();
    let Some(group) = group else {
        // A trace has one bin.
        program.emit("acquire", &[index, "0".to_owned(), duration], "");
        program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        return Ok(());
    };
    match weights {
        Some(weights) => {
            write_weighed_acquisition(program, &acquisition.label, weights, group, index)?;
        }
        None => {
            program.emit_blank_line();
            let bin_register = format!("R{}", group.register);
            program.emit("acquire", &[index, bin_register, duration], "");
            emit_bin_increment(program, group.register, &acquisition.label);
            program.emit_blank_line();
        }
    }
    program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
    Ok(())
}

/// Writes a weighted integration, with the indices of its weights of paths I and Q.
fn write_weighed_acquisition(
    program: &mut Program,
    label: &str,
    (weights_a, weights_b): (u32, u32),
    group: &Group,
    index: String,
) -> Result<()> {
    let bin_register = format!("R{}", group.register);
    let register_a = program.allocate_register()?;
    let register_b = program.allocate_register()?;
    let (name_a, name_b) = (format!("R{register_a}"), format!("R{register_b}"));
    program.emit_blank_line();
    program.emit(
        "move",
        &[weights_a.to_string(), name_a.clone()],
        &format!("Store idx of acq I wave in {name_a}"),
    );
    program.emit(
        "move",
        &[weights_b.to_string(), name_b.clone()],
        &format!("Store idx of acq Q wave in {name_b}."),
    );
    let duration = MIN_TIME_BETWEEN_OPERATIONS.to_string();
    program.emit(
        "acquire_weighed",
        &[index, bin_register.clone(), name_a, name_b, duration],
        &format!("Store acq in acq_label:{label}, bin_idx:{bin_register}"),
    );
    emit_bin_increment(program, group.register, label);
    program.emit_blank_line();
    program.free_register(register_a);
    program.free_register(register_b);
    Ok(())
}

/// Moves a group on to its next bin.
fn emit_bin_increment(program: &mut Program, register: u32, label: &str) {
    let name = format!("R{register}");
    program.emit(
        "add",
        &[name.clone(), "1".to_owned(), name],
        &format!("Increment bin_idx for ch{label}"),
    );
    program.count_bin(register);
}

/// Counts the triggers on the input for as long as the acquisition lasts: its window is opened,
/// and closed over the last 4 ns. A distribution has no group: the sequencer steps the bin of
/// each count that is reached.
fn write_count(
    program: &mut Program,
    acquisition: &Acquisition,
    group: Option<&Group>,
    index: u32,
) {
    let label = &acquisition.label;
    let (bin, stored) = match group {
        Some(group) => {
            let register = format!("R{}", group.register);
            (register.clone(), format!("store in bin:{register}"))
        }
        None => ("0".to_owned(), "bin_mode:distribution".to_owned()),
    };
    let open_time = acquisition.duration - MIN_TIME_BETWEEN_OPERATIONS;
    for (what, is_open, duration) in [
        ("Enable", "1", open_time),
        ("Disable", "0", MIN_TIME_BETWEEN_OPERATIONS),
    ] {
        program.emit(
            "acquire_ttl",
            &[
                index.to_string(),
                bin.clone(),
                is_open.to_owned(),
                duration.to_string(),
            ],
            &format!("{what} TTL acquisition of acq_label:{label}, {stored}"),
        );
    }
    if let Some(group) = group {
        program.emit("add", &[bin.clone(), "1".to_owned(), bin], "");
        program.count_bin(group.register);
    }
    program.add_elapsed_time(acquisition.duration);
}

/// A gain or offset, a fraction of full scale, as the 16 bits an instruction takes.
fn get_steps(fraction: f64, what: &str) -> Result<String> {
    if !is_within(fraction, 1.0) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("a {what} of {fraction}; it is between -1 and 1"),
        ));
    }
    let steps = to_integer((fraction * FULL_SCALE).clamp(-FULL_SCALE, FULL_SCALE - 1.0));
    Ok(steps.to_string())
}

/// The nearest whole number, halves to the even one, as qblox-scheduler rounds.
fn to_integer(value: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)] // Callers pass values checked to be small.
    let integer = value.round_ties_even() as i64;
    integer
}

/// What is wrong if a pulse or an acquisition shorter than the least time between operations
/// is why something at `time` comes too soon. A name for what comes too soon says less: it
/// can be the end of the schedule.
fn get_short_fault(operations: &[Operation], time: i64) -> Option<String> {
    for operation in operations {
        let (what, duration) = match &operation.kind {
            OperationKind::Pulse(pulse) => ("a pulse", pulse.duration),
            OperationKind::Acquisition(acquisition) => ("an acquisition", acquisition.duration),
            _ => continue,
        };
        let is_cause = duration < MIN_TIME_BETWEEN_OPERATIONS
            && operation.time < time
            && time - operation.time < MIN_TIME_BETWEEN_OPERATIONS;
        if is_cause {
            return Some(format!(
                "{what} that starts at {} ns lasts {duration} ns, and what is after it starts \
                 {} ns after it does; operations on one port and clock start \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns apart or more, so {what} shorter than that has \
                 a delay after it",
                operation.time - SCHEDULE_START,
                time - operation.time
            ));
        }
    }
    None
}
