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

//! The small turn that each gate of a program does more as one of its inputs grows.

use std::f64::consts::PI;

use num_complex::Complex64;
use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_gates::one_qubit::{X, Z, get_inverse, multiply, scale};
use qrace_control_qasm::ast::Program;
use qrace_sdk_evaluator::{
    Evaluation, Gate, Instruction, Matrix, Operation, Roundings, bind_inputs, evaluate_moved,
    get_input_names,
};

/// The largest size of an input. Next to a larger one a step that is not lost in rounding is so
/// wide that a gate may turn whole circles in it.
const MAX_INPUT: f64 = 1e6;
/// The step up that first shows how fast the gates turn, for an input of size 1 or less. It is
/// so short that a gate turns less than half a circle in it, up to a speed of 10^9.
const ROUGH_STEP: f64 = 1e-9;
/// The rough step is taken a second time this much shorter. A gate that turned whole circles
/// in the one has not in the other, as the two do not fit into each other.
const ROUGH_STEP_RATIO: f64 = 0.381_966;
/// The step to each side that the speeds are taken from, for an input of size 1 or less.
const STEP: f64 = 1e-6;
/// The most that a gate turns in a step: a step is shorter for a gate that turns fast.
const MAX_TURN: f64 = 0.01;
/// How far two steps may differ in what speeds they give, as a part of the largest speed.
const SPEED_TOLERANCE: f64 = 0.01;
/// A speed below this part of the largest one of a gate is rounding, and no turn.
const SMALLEST_SPEED: f64 = 1e-9;

/// How fast a gate turns about each of [`Axis::ALL`], in radians for 1 of an input.
type Speeds = [f64; 4];

const NO_SPEEDS: Speeds = [0.0; 4];

/// What a gate may do more of. Every matrix on a qubit is a phase and a turn about the three
/// axes X, Y and Z, as every turn of a ball is. The phase counts only for a gate with controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Phase,
    X,
    Y,
    Z,
}

impl Axis {
    pub(crate) const ALL: [Self; 4] = [Self::Phase, Self::X, Self::Y, Self::Z];
}

/// How fast a gate turns as one input grows.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParameterChange {
    /// The place of the input among those of the program.
    pub(crate) parameter: usize,
    speeds: Speeds,
}

impl ParameterChange {
    pub(crate) fn get_speed(&self, axis: Axis) -> f64 {
        self.speeds[axis as usize]
    }
}

fn has_controls(gate: &Gate) -> bool {
    !gate.controls.is_empty() || !gate.open_controls.is_empty()
}

/// The matrix `P` of an axis: that of the gate `x`, `y` or `z`, and 1 for the phase. A turn by
/// `angle` about the axis is `cos(angle)·1 - i·sin(angle)·P`.
pub(crate) fn get_axis_matrix(axis: Axis) -> Matrix {
    let (zero, one, i) = (Complex64::ZERO, Complex64::ONE, Complex64::I);
    match axis {
        Axis::Phase => [[one, zero], [zero, one]],
        Axis::X => X,
        Axis::Y => [[zero, -i], [i, zero]],
        Axis::Z => Z,
    }
}

/// For each instruction of a program, the inputs its gate turns with. `evaluation` is what the
/// program comes to with `values`, and `roundings` how it rounded its angles.
pub(crate) fn list_changes(
    program: &Program,
    values: &[(&str, f64)],
    evaluation: &Evaluation,
    roundings: &Roundings,
) -> Result<Vec<Vec<ParameterChange>>> {
    let instructions = &evaluation.instructions;
    let mut changes = vec![Vec::new(); instructions.len()];
    for (parameter, name) in get_input_names(program).iter().enumerate() {
        let input = Input {
            program,
            values,
            roundings,
            name,
            value: get_input_value(values, name),
        };
        let speeds = list_speeds(&input, instructions)?;
        for (place, speeds) in speeds.into_iter().enumerate() {
            if speeds != NO_SPEEDS {
                changes[place].push(ParameterChange { parameter, speeds });
            }
        }
    }
    Ok(changes)
}

/// The input that is moved, and the program it is of. Its texts and lists are the caller's, only
/// borrowed: `'a` says that they outlive it.
struct Input<'a> {
    program: &'a Program,
    values: &'a [(&'a str, f64)],
    roundings: &'a Roundings,
    name: &'a str,
    value: f64,
}

/// The value of an input. Each has one, or the program would not have been evaluated.
fn get_input_value(values: &[(&str, f64)], name: &str) -> f64 {
    for (input, value) in values {
        if *input == name {
            return *value;
        }
    }
    0.0
}

/// How fast the gate of each instruction turns as an input grows.
fn list_speeds(input: &Input, instructions: &[Instruction]) -> Result<Vec<Speeds>> {
    if input.value.abs() > MAX_INPUT {
        return Err(get_refusal(input, "it may be 1000000 at most, or -1000000"));
    }
    let rough_speeds = list_rough_speeds(input, instructions)?;
    let size = input.value.abs().max(1.0);
    let step = (STEP * size.sqrt()).min(MAX_TURN / get_largest(&rough_speeds.concat()));
    let below = evaluate_at(input, input.value - step, instructions)?;
    let above = evaluate_at(input, input.value + step, instructions)?;
    let speeds = compare(&below, &above);
    check_agree(&speeds, &rough_speeds, input, instructions)?;
    Ok(speeds)
}

/// The speeds from one short step up. They tell how long a step may be, and are rounded too
/// much for more.
fn list_rough_speeds(input: &Input, instructions: &[Instruction]) -> Result<Vec<Speeds>> {
    let here = MovedProgram {
        value: input.value,
        instructions: instructions.to_vec(),
    };
    let step = ROUGH_STEP * input.value.abs().max(1.0);
    let above = evaluate_at(input, input.value + step, instructions)?;
    let nearer = evaluate_at(input, input.value + step * ROUGH_STEP_RATIO, instructions)?;
    let speeds = compare(&here, &above);
    check_agree(&compare(&here, &nearer), &speeds, input, instructions)?;
    Ok(speeds)
}

/// What a program comes to with one input at a value near its own.
struct MovedProgram {
    value: f64,
    instructions: Vec<Instruction>,
}

/// The program with the input at another value. Refused if its gates are no longer on the qubits
/// that those of `instructions` are on.
fn evaluate_at(input: &Input, value: f64, instructions: &[Instruction]) -> Result<MovedProgram> {
    let mut moved = input.values.to_vec();
    for (name, moved_value) in &mut moved {
        if *name == input.name {
            *moved_value = value;
        }
    }
    let evaluation = bind_inputs(input.program, &moved)
        .and_then(|bound| evaluate_moved(&bound, input.roundings));
    let evaluation = evaluation.map_err(|error| {
        let reason = format!("with a value close to it, {}", error.message);
        get_refusal(input, &reason)
    })?;
    if !have_same_gates(&evaluation.instructions, instructions) {
        let reason = "a gate comes, goes or moves to other qubits as it changes";
        return Err(get_refusal(input, reason));
    }
    Ok(MovedProgram {
        value,
        instructions: evaluation.instructions,
    })
}

fn have_same_gates(instructions: &[Instruction], others: &[Instruction]) -> bool {
    let mut pairs = instructions.iter().zip(others);
    instructions.len() == others.len() && pairs.all(|(one, other)| have_same_qubits(one, other))
}

/// Whether two instructions are gates on the same qubits, or are both no gate.
fn have_same_qubits(one: &Instruction, other: &Instruction) -> bool {
    match (one, other) {
        (Instruction::Gate(one), Instruction::Gate(other)) => {
            one.controls == other.controls
                && one.open_controls == other.open_controls
                && one.targets == other.targets
        }
        (Instruction::Gate(_), _) | (_, Instruction::Gate(_)) => false,
        _ => true,
    }
}

/// How fast each gate turns from one value of the input to a higher one.
fn compare(below: &MovedProgram, above: &MovedProgram) -> Vec<Speeds> {
    let distance = above.value - below.value;
    let mut speeds = Vec::with_capacity(below.instructions.len());
    for (one, other) in below.instructions.iter().zip(&above.instructions) {
        let turn = get_turn_between(one, other);
        speeds.push(turn.map_or(NO_SPEEDS, |angles| get_speeds(angles, distance)));
    }
    speeds
}

/// What a gate does more than another: the angle about each axis. None if it does the same.
fn get_turn_between(one: &Instruction, other: &Instruction) -> Option<[f64; 4]> {
    let (Instruction::Gate(one), Instruction::Gate(other)) = (one, other) else {
        return None;
    };
    let (Operation::Unitary(before), Operation::Unitary(after)) = (one.operation, other.operation)
    else {
        return None;
    };
    if before == after {
        return None;
    }
    let mut angles = get_turn_angles(&multiply(&after, &get_inverse(&before)));
    if !has_controls(one) {
        angles[Axis::Phase as usize] = 0.0;
    }
    Some(angles)
}

fn get_speeds(angles: [f64; 4], distance: f64) -> Speeds {
    let largest = get_largest(&angles);
    angles.map(|angle| {
        if angle.abs() > SMALLEST_SPEED * largest {
            angle / distance
        } else {
            0.0
        }
    })
}

/// The angles about [`Axis::ALL`] that a matrix turns a qubit by, as [`get_axis_matrix`] has them.
/// The turn is a quarter of a circle at most: a longer one is a shorter one and half a circle of
/// phase.
fn get_turn_angles(matrix: &Matrix) -> [f64; 4] {
    // A phase multiplies the determinant by its square, and a turn leaves it at 1.
    let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
    let mut phase = determinant.arg() / 2.0;
    let trace = matrix[0][0] + matrix[1][1];
    if (trace * Complex64::cis(-phase)).re < 0.0 {
        phase += PI;
    }
    // What is left is `cos(angle)·1 - i·sin(angle)·(x·X + y·Y + z·Z)`, where (x, y, z) is the
    // axis, of length 1. The sines are that `sin(angle)` times x, y and z.
    let [[a, b], [c, d]] = scale(matrix, -phase);
    let cos = (a + d).re / 2.0;
    let sines = [-(b + c).im / 2.0, (c - b).re / 2.0, (d - a).im / 2.0];
    let sin = sines[0].hypot(sines[1]).hypot(sines[2]);
    let angle_per_sine = if sin == 0.0 {
        1.0
    } else {
        sin.atan2(cos) / sin
    };
    let [x, y, z] = sines.map(|sine| sine * angle_per_sine);
    [-phase, x, y, z]
}

/// Refuses speeds that differ from those of another step: a gate jumps in one of them, or turns
/// whole circles.
fn check_agree(
    speeds: &[Speeds],
    others: &[Speeds],
    input: &Input,
    instructions: &[Instruction],
) -> Result<()> {
    for (place, instruction) in instructions.iter().enumerate() {
        let Instruction::Gate(gate) = instruction else {
            continue;
        };
        let allowed = SPEED_TOLERANCE * get_largest(&speeds[place]).max(1.0);
        for (speed, other) in speeds[place].iter().zip(&others[place]) {
            if (speed - other).abs() > allowed {
                let reason = format!("the gate '{}' jumps or turns too fast there", gate.name);
                return Err(get_refusal(input, &reason));
            }
        }
    }
    Ok(())
}

/// The largest of some numbers, whatever their signs.
fn get_largest(numbers: &[f64]) -> f64 {
    let mut largest: f64 = 0.0;
    for number in numbers {
        largest = largest.max(number.abs());
    }
    largest
}

fn get_refusal(input: &Input, reason: &str) -> Error {
    let message = format!(
        "there is no gradient where the input '{}' is {}: {reason}",
        input.name, input.value
    );
    Error::new(ErrorKind::InvalidInput, message)
}
