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

//! Merges the gates that follow one another on the same qubit, or on the same two.

use num_complex::Complex64;
use qrace_control::gates::one_qubit::multiply;
use qrace_control::gates::two_qubits::{self, TwoQubitMatrix};

use crate::evaluator::Matrix;
use crate::transpiler::controls::get_step;
use crate::transpiler::step::{Step, get_qubits, get_qubits_of_steps};

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
const IDENTITY: Matrix = [[ONE, ZERO], [ZERO, ONE]];

/// Gates on the same two qubits, with nothing else on either between them.
struct Block {
    qubits: [usize; 2],
    steps: Vec<Step>,
    num_flips: usize,
}

/// What a qubit has waiting to be written: a matrix, or a block it is in, by its number.
#[derive(Clone, Copy)]
enum Waiting {
    Turn(Matrix),
    Block(usize),
}

/// Steps that do the same with as few `cx` as two qubits need for what they do in a row, three
/// at most.
pub(crate) fn merge_blocks(steps: Vec<Step>, num_qubits: usize) -> Vec<Step> {
    let mut merger = Merger {
        merged: Vec::with_capacity(steps.len()),
        waiting: vec![Waiting::Turn(IDENTITY); num_qubits],
        blocks: Vec::new(),
    };
    for step in steps {
        merger.add(step);
    }
    for qubit in 0..num_qubits {
        merger.write_waiting(qubit);
    }
    merger.merged
}

struct Merger {
    merged: Vec<Step>,
    /// By qubit.
    waiting: Vec<Waiting>,
    /// `None` for a block that is written.
    blocks: Vec<Option<Block>>,
}

impl Merger {
    /// Adds a step. One that is no gate is written after all its qubits have waiting.
    fn add(&mut self, step: Step) {
        match step {
            Step::Turn { qubit, matrix } => self.add_turn(qubit, &matrix),
            Step::Flip { control, target } => self.add_flip(control, target),
            Step::Other(instruction) => {
                for qubit in get_qubits(&instruction) {
                    self.write_waiting(qubit);
                }
                self.merged.push(Step::Other(instruction));
            }
            Step::Branch {
                condition,
                if_steps,
                else_steps,
            } => {
                let mut qubits = get_qubits_of_steps(&if_steps);
                qubits.extend(get_qubits_of_steps(&else_steps));
                for qubit in qubits {
                    self.write_waiting(qubit);
                }
                self.merged.push(Step::Branch {
                    condition,
                    if_steps: merge_blocks(if_steps, self.waiting.len()),
                    else_steps: merge_blocks(else_steps, self.waiting.len()),
                });
            }
        }
    }

    /// Adds a turn to what waits on its qubit.
    fn add_turn(&mut self, qubit: usize, matrix: &Matrix) {
        match &mut self.waiting[qubit] {
            Waiting::Turn(before) => *before = multiply(matrix, before),
            Waiting::Block(number) => {
                if let Some(block) = &mut self.blocks[*number] {
                    let matrix = *matrix;
                    block.steps.push(Step::Turn { qubit, matrix });
                }
            }
        }
    }

    /// Adds a flip to the block both its qubits are in, or to a new one.
    fn add_flip(&mut self, control: usize, target: usize) {
        let number = match (self.waiting[control], self.waiting[target]) {
            (Waiting::Block(first), Waiting::Block(second)) if first == second => first,
            _ => self.start_block(control, target),
        };
        if let Some(block) = &mut self.blocks[number] {
            block.steps.push(Step::Flip { control, target });
            block.num_flips += 1;
        }
    }

    /// Starts a block on two qubits with what each has waiting, once the blocks they are in are
    /// written, and gives its number.
    fn start_block(&mut self, qubit1: usize, qubit2: usize) -> usize {
        let number = self.blocks.len();
        let mut steps = Vec::new();
        for qubit in [qubit1, qubit2] {
            if let Waiting::Block(before) = self.waiting[qubit] {
                self.write_block(before);
            }
            if let Waiting::Turn(matrix) = self.waiting[qubit] {
                steps.push(Step::Turn { qubit, matrix });
            }
            self.waiting[qubit] = Waiting::Block(number);
        }
        self.blocks.push(Some(Block {
            qubits: [qubit1, qubit2],
            steps,
            num_flips: 0,
        }));
        number
    }

    /// Writes what a qubit has waiting, and leaves it with nothing.
    fn write_waiting(&mut self, qubit: usize) {
        match self.waiting[qubit] {
            Waiting::Turn(matrix) => {
                if matrix != IDENTITY {
                    self.merged.push(Step::Turn { qubit, matrix });
                }
                self.waiting[qubit] = Waiting::Turn(IDENTITY);
            }
            Waiting::Block(number) => self.write_block(number),
        }
    }

    /// Writes a block, which leaves its two qubits with nothing waiting.
    fn write_block(&mut self, number: usize) {
        // `take` gives what is there and leaves `None` in its place.
        let Some(block) = self.blocks[number].take() else {
            return;
        };
        for qubit in block.qubits {
            self.waiting[qubit] = Waiting::Turn(IDENTITY);
        }
        self.merged.extend(shorten(block));
    }
}

/// The steps of a block, or others that do the same if they have fewer `cx`.
fn shorten(block: Block) -> Vec<Step> {
    if block.num_flips < 2 {
        return block.steps;
    }
    let Some(found) = two_qubits::decompose(&get_block_matrix(&block)) else {
        return block.steps;
    };
    let steps: Vec<Step> = found
        .into_iter()
        .map(|step| get_step(step, block.qubits))
        .collect();
    let num_flips = steps
        .iter()
        .filter(|step| matches!(step, Step::Flip { .. }))
        .count();
    if num_flips < block.num_flips {
        steps
    } else {
        block.steps
    }
}

/// What the steps of a block do to its two qubits, the first of which is the lower bit of a
/// state.
fn get_block_matrix(block: &Block) -> TwoQubitMatrix {
    let mut product = TwoQubitMatrix::default();
    for (state, row) in product.iter_mut().enumerate() {
        row[state] = ONE;
    }
    let get_bit = |qubit: usize| usize::from(qubit == block.qubits[1]);
    for step in &block.steps {
        match step {
            Step::Turn { qubit, matrix } => product = turn(&product, matrix, get_bit(*qubit)),
            Step::Flip { control, .. } => product = flip(&product, get_bit(*control)),
            Step::Other(_) | Step::Branch { .. } => {}
        }
    }
    product
}

/// A matrix on both qubits, followed by one on the qubit that is bit `bit` of a state.
fn turn(product: &TwoQubitMatrix, matrix: &Matrix, bit: usize) -> TwoQubitMatrix {
    let mut turned = TwoQubitMatrix::default();
    for (state, row) in turned.iter_mut().enumerate() {
        let value = (state >> bit) & 1;
        let (at_zero, at_one) = (state & !(1 << bit), state | (1 << bit));
        for (column, entry) in row.iter_mut().enumerate() {
            *entry = matrix[value][0] * product[at_zero][column]
                + matrix[value][1] * product[at_one][column];
        }
    }
    turned
}

/// A matrix on both qubits, followed by a `cx` from the qubit that is bit `control_bit`.
fn flip(product: &TwoQubitMatrix, control_bit: usize) -> TwoQubitMatrix {
    let target_bit = 1 - control_bit;
    let mut flipped = *product;
    for (state, row) in flipped.iter_mut().enumerate() {
        if (state >> control_bit) & 1 == 1 {
            *row = product[state ^ (1 << target_bit)];
        }
    }
    flipped
}
