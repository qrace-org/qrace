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

//! Moves qubits next to one another, by swaps, for each `cx` between them.

use crate::evaluator::Instruction;

use crate::transpiler::controls::add_cx;
use crate::transpiler::couplings::Couplings;
use crate::transpiler::step::Step;

/// How many of the next `cx` a swap is chosen for, and how much each counts against the one
/// before it: of the weights from 0.6 to 1 that were tried, the one that needs the fewest gates.
const LOOKAHEAD: usize = 20;
const NEXT_WEIGHT: f64 = 0.6;

/// Where the qubits of a circuit are on a device.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Placement {
    /// The qubit of the device that each qubit of the circuit is on.
    pub(crate) places: Vec<usize>,
    /// The qubit of the circuit on each qubit of the device, by its number, if there is one.
    occupants: Vec<Option<usize>>,
}

/// Steps on the qubits of a device, and where the circuit's qubits are after them.
pub(crate) struct Routing {
    pub(crate) steps: Vec<Step>,
    pub(crate) places: Vec<usize>,
}

impl Placement {
    pub(crate) fn new(places: &[usize], couplings: &Couplings) -> Self {
        let mut occupants = vec![None; couplings.neighbors.len()];
        for (qubit, place) in places.iter().enumerate() {
            occupants[*place] = Some(qubit);
        }
        Self {
            places: places.to_vec(),
            occupants,
        }
    }

    /// Lets what is on two qubits of the device change places.
    fn swap(&mut self, place1: usize, place2: usize) {
        self.occupants.swap(place1, place2);
        for place in [place1, place2] {
            if let Some(qubit) = self.occupants[place] {
                self.places[qubit] = place;
            }
        }
    }
}

/// The steps of a circuit on the qubits of a device, from where each qubit starts. Every pair
/// of qubits that a `cx` is on must be joined by couplings.
pub(crate) fn route(
    steps: &[Step],
    pairs: &[(usize, usize)],
    places: &[usize],
    couplings: &Couplings,
) -> Routing {
    let mut router = Router {
        couplings,
        placement: Placement::new(places, couplings),
        pairs_left: pairs,
        swaps: Vec::new(),
    };
    let steps = router.route_steps(steps);
    Routing {
        steps,
        places: router.placement.places,
    }
}

/// `'circuit` is a lifetime: the router borrows the couplings and the pairs, and is not kept
/// longer than they are.
struct Router<'circuit> {
    couplings: &'circuit Couplings,
    placement: Placement,
    /// The pairs of the `cx` that are yet to come.
    pairs_left: &'circuit [(usize, usize)],
    /// The qubits of the device that were swapped so far.
    swaps: Vec<(usize, usize)>,
}

impl Router<'_> {
    fn route_steps(&mut self, steps: &[Step]) -> Vec<Step> {
        let mut routed = Vec::with_capacity(steps.len());
        for step in steps {
            match step {
                Step::Turn { qubit, matrix } => routed.push(Step::Turn {
                    qubit: self.placement.places[*qubit],
                    matrix: *matrix,
                }),
                Step::Flip { control, target } => self.route_flip(*control, *target, &mut routed),
                Step::Other(instruction) => {
                    let moved = move_instruction(instruction, &self.placement.places);
                    routed.push(Step::Other(moved));
                }
                Step::Branch {
                    condition,
                    if_steps,
                    else_steps,
                } => routed.push(Step::Branch {
                    condition: condition.clone(),
                    if_steps: self.route_side(if_steps),
                    else_steps: self.route_side(else_steps),
                }),
            }
        }
        routed
    }

    /// Adds a `cx`, after the swaps that bring its qubits together.
    fn route_flip(&mut self, control: usize, target: usize, routed: &mut Vec<Step>) {
        let swaps = bring_together(self.pairs_left, &mut self.placement, self.couplings);
        for (place1, place2) in &swaps {
            add_swap(*place1, *place2, routed);
        }
        self.swaps.extend(swaps);
        let places = &self.placement.places;
        add_cx(places[control], places[target], routed);
        self.pairs_left = &self.pairs_left[1..];
    }

    /// Routes one side of a branch, and swaps its qubits back to where they were before it:
    /// what comes after has them in one place, whichever side was done.
    fn route_side(&mut self, steps: &[Step]) -> Vec<Step> {
        let swaps_before = self.swaps.len();
        let mut routed = self.route_steps(steps);
        for (place1, place2) in self.swaps.split_off(swaps_before).into_iter().rev() {
            self.placement.swap(place1, place2);
            add_swap(place1, place2, &mut routed);
        }
        routed
    }
}

fn add_swap(place1: usize, place2: usize, steps: &mut Vec<Step>) {
    add_cx(place1, place2, steps);
    add_cx(place2, place1, steps);
    add_cx(place1, place2, steps);
}

/// How many swaps it takes to do `cx` on pairs of qubits in order, and where the qubits then
/// are.
pub(crate) fn count_swaps(
    pairs: &[(usize, usize)],
    places: &[usize],
    couplings: &Couplings,
) -> (usize, Vec<usize>) {
    let mut placement = Placement::new(places, couplings);
    let mut swap_count = 0;
    for next in 0..pairs.len() {
        swap_count += bring_together(&pairs[next..], &mut placement, couplings).len();
    }
    (swap_count, placement.places)
}

/// Swaps the two qubits of the first pair next to one another, and gives the swaps.
fn bring_together(
    pairs: &[(usize, usize)],
    placement: &mut Placement,
    couplings: &Couplings,
) -> Vec<(usize, usize)> {
    let mut swaps = Vec::new();
    // Each swap brings the two one coupling closer, so this ends.
    while let Some((place1, place2)) = choose_swap(pairs, placement, couplings) {
        placement.swap(place1, place2);
        swaps.push((place1, place2));
    }
    swaps
}

/// The swap that brings the first pair closer and leaves the pairs after it the closest. None
/// once the first pair is coupled.
fn choose_swap(
    pairs: &[(usize, usize)],
    placement: &mut Placement,
    couplings: &Couplings,
) -> Option<(usize, usize)> {
    let (qubit1, qubit2) = *pairs.first()?;
    let (place1, place2) = (placement.places[qubit1], placement.places[qubit2]);
    if couplings.are_coupled(place1, place2) {
        return None;
    }
    let mut best = None;
    let mut lowest_cost = f64::INFINITY;
    for (moved, other) in [(place1, place2), (place2, place1)] {
        for neighbor in &couplings.neighbors[moved] {
            if couplings.distances[*neighbor][other] >= couplings.distances[moved][other] {
                continue;
            }
            placement.swap(moved, *neighbor);
            let cost = get_cost(pairs, &placement.places, couplings);
            placement.swap(moved, *neighbor);
            if cost < lowest_cost {
                lowest_cost = cost;
                best = Some((moved, *neighbor));
            }
        }
    }
    best
}

/// How far apart the next pairs are, a pair counting less the later it comes.
fn get_cost(pairs: &[(usize, usize)], places: &[usize], couplings: &Couplings) -> f64 {
    let mut cost = 0.0;
    let mut weight = 1.0;
    for (qubit1, qubit2) in pairs.iter().take(LOOKAHEAD) {
        let distance = couplings.distances[places[*qubit1]][places[*qubit2]];
        cost += weight * distance as f64;
        weight *= NEXT_WEIGHT;
    }
    cost
}

/// An instruction that is no gate, on the qubits of the device that its qubits are on.
fn move_instruction(instruction: &Instruction, places: &[usize]) -> Instruction {
    let mut moved = instruction.clone();
    match &mut moved {
        Instruction::Measure { qubit, .. } | Instruction::Reset { qubit } => {
            *qubit = places[*qubit];
        }
        Instruction::Barrier { qubits } | Instruction::Delay { qubits, .. } => {
            for qubit in qubits {
                *qubit = places[*qubit];
            }
        }
        Instruction::Gate(_)
        | Instruction::GlobalPhase { .. }
        | Instruction::SetClbit { .. }
        | Instruction::Branch(_) => {}
    }
    moved
}
