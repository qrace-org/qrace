// This code is part of alqontrol.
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

//! The mark of each symbol of a circuit: how wide it is, and how it is drawn on its wires.

use crate::svg::picture::{Anchor, Lettering, Picture, Stroke, get_text_width, write_number};
use crate::symbols::Symbol;
use crate::wires::Clbit;

pub(crate) const FONT_SIZE: f64 = 14.0;
pub(crate) const SMALL_FONT_SIZE: f64 = 11.0;
/// How thick the wires are, and the edges of what is drawn on them.
pub(crate) const LINE_WIDTH: f64 = 1.0;
/// How far apart the two lines of a double line are.
pub(crate) const DOUBLE_LINE_GAP: f64 = 3.0;
/// The lines that tie the wires of a gate are thicker than the wires they cross.
const TIE_WIDTH: f64 = 1.5;
/// A box is as high as this, and no narrower.
const BOX_HEIGHT: f64 = 28.0;
const BOX_RADIUS: f64 = 3.0;
/// The space between a label and each side of its box.
const BOX_PADDING: f64 = 8.0;
const CONTROL_RADIUS: f64 = 4.0;
const TARGET_RADIUS: f64 = 9.0;
/// How far each arm of the cross of a swap reaches from its middle.
const CROSS_REACH: f64 = 5.0;
const METER_RADIUS: f64 = 8.0;
/// How far below the middle of its box the dial of a meter starts.
const METER_DROP: f64 = 5.0;
/// How far above the foot of the dial its needle ends.
const NEEDLE_RISE: f64 = 1.5 * METER_RADIUS;
const ARROW_WIDTH: f64 = 8.0;
const ARROW_HEIGHT: f64 = 7.0;
/// How far below the wire of its register the place of a bit is written.
const PLACE_DROP: f64 = 13.0;
const BARRIER_WIDTH: f64 = 12.0;
/// How far a barrier reaches above its topmost qubit and below its lowest.
const BARRIER_REACH: f64 = 18.0;
const RESET_TEXT: &str = "|0⟩";
/// The label of the gate that, controlled, is drawn as ⊕.
const X_LABEL: &str = "X";

/// How wide the mark of a symbol is.
pub(crate) fn get_width(symbol: &Symbol) -> f64 {
    match symbol {
        Symbol::Gate { label, .. } if !is_target_mark(symbol) => get_box_width(label),
        Symbol::Branch { label, .. } => get_box_width(label),
        Symbol::Reset { .. } => get_box_width(RESET_TEXT),
        Symbol::Barrier { .. } => BARRIER_WIDTH,
        Symbol::Gate { .. } | Symbol::Swap { .. } | Symbol::Measure { .. } => BOX_HEIGHT,
    }
}

/// Draws a symbol with its middle at `x`. `ys` has the height of each wire.
pub(crate) fn paint_symbol(picture: &mut Picture, symbol: &Symbol, x: f64, ys: &[f64]) {
    match symbol {
        Symbol::Gate {
            label,
            controls,
            open_controls,
            target,
        } => {
            let tied = [controls.as_slice(), open_controls, &[*target]].concat();
            paint_tie(picture, x, &tied, ys);
            paint_controls(picture, x, controls, open_controls, ys);
            if is_target_mark(symbol) {
                paint_target(picture, x, ys[*target]);
            } else {
                paint_gate_box(picture, x, ys[*target], label);
            }
        }
        Symbol::Swap {
            controls,
            open_controls,
            targets,
        } => {
            let tied = [controls.as_slice(), open_controls, targets].concat();
            paint_tie(picture, x, &tied, ys);
            paint_controls(picture, x, controls, open_controls, ys);
            for target in targets {
                paint_cross(picture, x, ys[*target]);
            }
        }
        Symbol::Measure { qubit, clbit } => {
            if let Some(clbit) = clbit {
                paint_readout(picture, x, ys[*qubit], ys[clbit.wire], *clbit);
            }
            paint_meter(picture, x, ys[*qubit]);
        }
        Symbol::Reset { qubit } => paint_reset(picture, x, ys[*qubit]),
        Symbol::Barrier { qubits } => paint_barrier(picture, x, qubits, ys),
        Symbol::Branch {
            label,
            top,
            bottom,
            registers,
        } => {
            paint_reading(picture, x, ys[*bottom], registers, ys);
            paint_branch_box(picture, x, (ys[*top], ys[*bottom]), label);
        }
    }
}

/// A controlled X has ⊕ on its target, as a textbook draws it, and not a box.
fn is_target_mark(symbol: &Symbol) -> bool {
    match symbol {
        Symbol::Gate {
            label,
            controls,
            open_controls,
            ..
        } => label == X_LABEL && !(controls.is_empty() && open_controls.is_empty()),
        _ => false,
    }
}

fn get_box_width(label: &str) -> f64 {
    let width = get_text_width(label, FONT_SIZE) + 2.0 * BOX_PADDING;
    width.max(BOX_HEIGHT)
}

/// Draws the line that ties the wires of one symbol, from its topmost to its lowest. What is
/// drawn on each of them afterwards covers it there.
fn paint_tie(picture: &mut Picture, x: f64, wires: &[usize], ys: &[f64]) {
    let mut top = f64::INFINITY;
    let mut bottom = f64::NEG_INFINITY;
    for wire in wires {
        top = top.min(ys[*wire]);
        bottom = bottom.max(ys[*wire]);
    }
    if top < bottom {
        picture.add_line(x, top, x, bottom, get_tie_stroke(picture));
    }
}

/// Draws a dot on each control, and a ring on each open control.
fn paint_controls(
    picture: &mut Picture,
    x: f64,
    controls: &[usize],
    open_controls: &[usize],
    ys: &[f64],
) {
    let stroke = get_tie_stroke(picture);
    let surface = picture.palette.surface;
    for control in controls {
        picture.add_circle(x, ys[*control], CONTROL_RADIUS, stroke.colour, stroke);
    }
    for control in open_controls {
        picture.add_circle(x, ys[*control], CONTROL_RADIUS, surface, stroke);
    }
}

/// Draws ⊕: a ring with the wire across it and the tie down it.
fn paint_target(picture: &mut Picture, x: f64, y: f64) {
    let stroke = get_tie_stroke(picture);
    picture.add_circle(x, y, TARGET_RADIUS, picture.palette.surface, stroke);
    picture.add_line(x - TARGET_RADIUS, y, x + TARGET_RADIUS, y, stroke);
    picture.add_line(x, y - TARGET_RADIUS, x, y + TARGET_RADIUS, stroke);
}

fn paint_gate_box(picture: &mut Picture, x: f64, y: f64, label: &str) {
    let edge = Stroke {
        colour: picture.palette.accent,
        width: LINE_WIDTH,
    };
    paint_box(
        picture,
        x,
        y,
        get_box_width(label),
        picture.palette.gate_fill,
        edge,
    );
    paint_label(picture, x, y, label);
}

fn paint_reset(picture: &mut Picture, x: f64, y: f64) {
    paint_plain_box(picture, x, y, get_box_width(RESET_TEXT));
    paint_label(picture, x, y, RESET_TEXT);
}

/// Draws the two strokes of the cross of a swap.
fn paint_cross(picture: &mut Picture, x: f64, y: f64) {
    let stroke = get_tie_stroke(picture);
    let reach = CROSS_REACH;
    picture.add_line(x - reach, y - reach, x + reach, y + reach, stroke);
    picture.add_line(x - reach, y + reach, x + reach, y - reach, stroke);
}

/// Draws the double line from a measurement down to the register of its bit, an arrow where it
/// ends, and the place of the bit in the register below it.
fn paint_readout(picture: &mut Picture, x: f64, qubit_y: f64, register_y: f64, clbit: Clbit) {
    let quiet_ink = picture.palette.quiet_ink;
    let arrow_top = register_y - ARROW_HEIGHT;
    paint_double_line(picture, x, qubit_y, arrow_top);
    picture.add_shape(&get_arrow_path(x, arrow_top, register_y), quiet_ink);
    let lettering = Lettering {
        size: SMALL_FONT_SIZE,
        colour: quiet_ink,
        anchor: Anchor::Middle,
    };
    picture.add_text(
        x,
        register_y + PLACE_DROP,
        &clbit.place.to_string(),
        lettering,
    );
}

/// Draws the double line from an `if` down to the lowest register it reads, with a dot on each.
fn paint_reading(picture: &mut Picture, x: f64, qubit_y: f64, registers: &[usize], ys: &[f64]) {
    let Some(lowest) = registers.last() else {
        return;
    };
    paint_double_line(picture, x, qubit_y, ys[*lowest]);
    let stroke = get_quiet_stroke(picture);
    for register in registers {
        picture.add_circle(x, ys[*register], CONTROL_RADIUS, stroke.colour, stroke);
    }
}

/// Draws a double line down from one height to another.
fn paint_double_line(picture: &mut Picture, x: f64, top: f64, bottom: f64) {
    let stroke = get_quiet_stroke(picture);
    for side in [-1.0, 1.0] {
        let line_x = x + side * DOUBLE_LINE_GAP / 2.0;
        picture.add_line(line_x, top, line_x, bottom, stroke);
    }
}

/// Draws a box from one wire down to another, with its label in the middle.
fn paint_branch_box(picture: &mut Picture, x: f64, (top, bottom): (f64, f64), label: &str) {
    let size = (get_box_width(label), bottom - top + BOX_HEIGHT);
    let corner = (x - size.0 / 2.0, top - BOX_HEIGHT / 2.0);
    let edge = get_quiet_stroke(picture);
    picture.add_box(corner, size, BOX_RADIUS, picture.palette.plain_fill, edge);
    paint_label(picture, x, f64::midpoint(top, bottom), label);
}

/// A triangle that points down, from the middle of its top side to its tip.
fn get_arrow_path(x: f64, top: f64, tip: f64) -> String {
    let left = write_number(x - ARROW_WIDTH / 2.0);
    let right = write_number(x + ARROW_WIDTH / 2.0);
    let top = write_number(top);
    let x = write_number(x);
    let tip = write_number(tip);
    format!("M {left} {top} L {right} {top} L {x} {tip} Z")
}

/// Draws the box of a measurement: a dial with its needle, as on a meter.
fn paint_meter(picture: &mut Picture, x: f64, y: f64) {
    paint_plain_box(picture, x, y, BOX_HEIGHT);
    let stroke = Stroke {
        colour: picture.palette.ink,
        width: TIE_WIDTH,
    };
    let dial_y = y + METER_DROP;
    picture.add_curve(&get_dial_path(x, dial_y), stroke);
    picture.add_line(x, dial_y, x + METER_RADIUS, dial_y - NEEDLE_RISE, stroke);
}

/// Half a circle above the height of `y`, from its left end round to its right.
fn get_dial_path(x: f64, y: f64) -> String {
    let left = write_number(x - METER_RADIUS);
    let right = write_number(x + METER_RADIUS);
    let y = write_number(y);
    let radius = write_number(METER_RADIUS);
    format!("M {left} {y} A {radius} {radius} 0 0 1 {right} {y}")
}

/// Draws a dashed line down each run of neighbouring qubits, so that the qubits between two
/// runs are left free.
fn paint_barrier(picture: &mut Picture, x: f64, qubits: &[usize], ys: &[f64]) {
    let stroke = Stroke {
        colour: picture.palette.quiet_ink,
        width: TIE_WIDTH,
    };
    for (first, last) in get_runs(qubits) {
        let top = ys[first] - BARRIER_REACH;
        let bottom = ys[last] + BARRIER_REACH;
        picture.add_dashed_line(x, top, x, bottom, stroke);
    }
}

/// The first and the last of each run of numbers that follow one another: `[0, 1, 3]` is the
/// runs `(0, 1)` and `(3, 3)`.
fn get_runs(numbers: &[usize]) -> Vec<(usize, usize)> {
    let mut sorted = numbers.to_vec();
    sorted.sort_unstable();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for number in sorted {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 >= number => *last = number,
            _ => runs.push((number, number)),
        }
    }
    runs
}

fn paint_plain_box(picture: &mut Picture, x: f64, y: f64, width: f64) {
    let edge = get_quiet_stroke(picture);
    paint_box(picture, x, y, width, picture.palette.plain_fill, edge);
}

/// Draws a box with its middle on a wire.
fn paint_box(picture: &mut Picture, x: f64, y: f64, width: f64, fill: &str, edge: Stroke) {
    let corner = (x - width / 2.0, y - BOX_HEIGHT / 2.0);
    picture.add_box(corner, (width, BOX_HEIGHT), BOX_RADIUS, fill, edge);
}

fn paint_label(picture: &mut Picture, x: f64, y: f64, label: &str) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.ink,
        anchor: Anchor::Middle,
    };
    picture.add_text(x, y, label, lettering);
}

/// The stroke of what has to do with bits, and of the boxes that are no gates.
fn get_quiet_stroke(picture: &Picture) -> Stroke {
    Stroke {
        colour: picture.palette.quiet_ink,
        width: LINE_WIDTH,
    }
}

fn get_tie_stroke(picture: &Picture) -> Stroke {
    Stroke {
        colour: picture.palette.accent,
        width: TIE_WIDTH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_that_follow_one_another_are_one_run() {
        assert_eq!(get_runs(&[3, 0, 1]), [(0, 1), (3, 3)]);
        assert_eq!(get_runs(&[2, 2, 3, 4]), [(2, 4)]);
        assert_eq!(get_runs(&[]), []);
    }
}
