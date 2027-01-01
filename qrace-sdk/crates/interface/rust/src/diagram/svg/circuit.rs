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

//! Draws the columns of a circuit as SVG: rows of wires, with the marks of each column on them.

use crate::diagram::SvgOptions;
use crate::diagram::svg::marks::{
    DOUBLE_LINE_GAP, FONT_SIZE, LINE_WIDTH, SMALL_FONT_SIZE, get_width, paint_symbol,
};
use crate::diagram::svg::palette::get_palette;
use crate::diagram::svg::picture::{Anchor, Lettering, Picture, Stroke, get_text_width};
use crate::diagram::symbols::Symbol;
use crate::diagram::wires::Wires;

/// The space around the drawing.
const PADDING: f64 = 12.0;
/// From one wire down to the next.
const WIRE_GAP: f64 = 44.0;
/// Between the lowest wire of a row and the topmost of the row below, beyond a wire gap.
const ROW_GAP: f64 = 16.0;
const COLUMN_GAP: f64 = 12.0;
/// The wire before the first column, where the size of a register is written.
const WIRE_LEAD: f64 = 28.0;
/// Between the name of a wire and its start.
const NAME_GAP: f64 = 8.0;
/// The line of a phase of the whole circuit, above the first row.
const PHASE_HEIGHT: f64 = 20.0;
/// The room at each end of a row for the mark of a drawing that goes on.
const FOLD_MARK_ROOM: f64 = 14.0;
/// Ends each wire of a row that goes on below.
const CONTINUES_MARK: &str = "»";
/// Starts each wire of a row that goes on from above.
const CONTINUED_MARK: &str = "«";
/// Where the slash that says a wire is many bits crosses it, from the start of the wire.
const SLASH_OFFSET: f64 = 12.0;
/// How far the slash reaches to each side, and twice as far up and down.
const SLASH_REACH: f64 = 3.0;
/// How far beyond a width a row can reach, as the width that a drawing says is rounded.
const ROUNDING: f64 = 0.01;
/// How far above its wire the size of a register is written.
const SIZE_RISE: f64 = 12.0;

/// One row of the drawing: some columns of the circuit, on wires of their own.
struct Row {
    columns: Vec<Vec<Symbol>>,
    /// The middle of each column, from the start of the wires.
    centres: Vec<f64>,
    /// How long its columns are together, from the start of the wires.
    length: f64,
    /// Whether the row goes on from the row above.
    is_continued: bool,
    /// Whether the row goes on in the row below.
    is_continuing: bool,
}

/// The columns of a circuit as the text of an SVG file. `phase_line` is what is said above the
/// drawing of a phase of the whole circuit, or nothing.
pub(crate) fn get_svg(
    columns: &[Vec<Symbol>],
    wires: &Wires,
    phase_line: &str,
    options: &SvgOptions,
) -> String {
    let rows = fold_columns(columns, wires, options);
    let is_folded = rows.len() > 1;
    let wire_left = get_wire_left(wires, is_folded);
    let wire_right = wire_left + get_longest_length(&rows);
    let mut picture = Picture::new(get_palette(options.theme));
    let mut top = PADDING;
    if !phase_line.is_empty() {
        paint_phase_line(&mut picture, phase_line);
        top += PHASE_HEIGHT;
    }
    for row in &rows {
        let ys = get_wire_ys(top, wires.get_count());
        paint_wires(&mut picture, wires, wire_left, wire_right, &ys);
        paint_fold_marks(&mut picture, row, wire_right, &ys);
        paint_columns(&mut picture, row, wire_left, &ys);
        top += wires.get_count() as f64 * WIRE_GAP + ROW_GAP;
    }
    let width = get_picture_width(wire_right, is_folded, phase_line);
    let height = top - ROW_GAP + PADDING;
    picture.finish(width, height, options.scale)
}

impl Row {
    fn new(columns: &[Vec<Symbol>], is_continued: bool, is_continuing: bool) -> Self {
        let mut centres = Vec::with_capacity(columns.len());
        let mut length = WIRE_LEAD;
        for symbols in columns {
            let width = get_column_width(symbols);
            centres.push(length + width / 2.0);
            length += width + COLUMN_GAP;
        }
        Self {
            columns: columns.to_vec(),
            centres,
            length,
            is_continued,
            is_continuing,
        }
    }
}

/// The columns in one row if they fit, or else in rows that leave room for the marks of a drawing that goes on.
fn fold_columns(columns: &[Vec<Symbol>], wires: &Wires, options: &SvgOptions) -> Vec<Row> {
    let get_rows_with = |is_folded: bool| {
        let room = options.width.map(|width| get_room(width, wires, is_folded));
        get_rows(columns, options.fold, room)
    };
    let rows = get_rows_with(false);
    if rows.len() == 1 {
        rows
    } else {
        get_rows_with(true)
    }
}

/// The columns cut into rows, each of `fold` columns and as long as `room` at most, and of one
/// column at least. A circuit with no column is one row of bare wires.
fn get_rows(columns: &[Vec<Symbol>], fold: Option<usize>, room: Option<f64>) -> Vec<Row> {
    let columns_a_row = fold.unwrap_or(usize::MAX);
    let room = room.unwrap_or(f64::INFINITY);
    let mut starts = Vec::new();
    let mut start = 0;
    let mut length = WIRE_LEAD;
    for (place, symbols) in columns.iter().enumerate() {
        let width = get_column_width(symbols) + COLUMN_GAP;
        let is_full = place - start >= columns_a_row || length + width > room;
        if is_full && place > start {
            starts.push(start);
            start = place;
            length = WIRE_LEAD;
        }
        length += width;
    }
    starts.push(start);

    let mut rows = Vec::with_capacity(starts.len());
    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied();
        let row_columns = &columns[*start..end.unwrap_or(columns.len())];
        rows.push(Row::new(row_columns, index > 0, end.is_some()));
    }
    rows
}

/// How long the columns of a row can be in a drawing of a width.
fn get_room(width: f64, wires: &Wires, is_folded: bool) -> f64 {
    width + ROUNDING - get_wire_left(wires, is_folded) - get_fold_mark_room(is_folded) - PADDING
}

/// A column is as wide as its widest mark.
fn get_column_width(symbols: &[Symbol]) -> f64 {
    let mut width: f64 = 0.0;
    for symbol in symbols {
        width = width.max(get_width(symbol));
    }
    width
}

/// Where the wires start: after the names, and after the mark of a row that goes on from above
/// if the drawing has such rows.
fn get_wire_left(wires: &Wires, is_folded: bool) -> f64 {
    let mut name_width: f64 = 0.0;
    for name in &wires.names {
        name_width = name_width.max(get_text_width(name, FONT_SIZE));
    }
    PADDING + get_fold_mark_room(is_folded) + name_width + NAME_GAP
}

/// The wires of every row are as long as the columns of the longest row.
fn get_longest_length(rows: &[Row]) -> f64 {
    let mut length: f64 = 0.0;
    for row in rows {
        length = length.max(row.length);
    }
    length
}

fn get_fold_mark_room(is_folded: bool) -> f64 {
    if is_folded { FOLD_MARK_ROOM } else { 0.0 }
}

fn paint_phase_line(picture: &mut Picture, phase_line: &str) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.quiet_ink,
        anchor: Anchor::Start,
    };
    picture.add_text(PADDING, PADDING + FONT_SIZE / 2.0, phase_line, lettering);
}

/// The height of each wire of a row that starts at `top`. Half a wire gap is left above the
/// first wire and below the last, for what is drawn on them.
fn get_wire_ys(top: f64, wire_count: usize) -> Vec<f64> {
    let mut ys = Vec::with_capacity(wire_count);
    for wire in 0..wire_count {
        ys.push(top + WIRE_GAP / 2.0 + wire as f64 * WIRE_GAP);
    }
    ys
}

/// Draws each wire of a row with its name before it: a line for a qubit, and a double line
/// for a register of bits.
fn paint_wires(picture: &mut Picture, wires: &Wires, left: f64, right: f64, ys: &[f64]) {
    for (wire, y) in ys.iter().enumerate() {
        paint_name(picture, &wires.names[wire], left - NAME_GAP, *y);
        if wires.is_qubit(wire) {
            let stroke = Stroke {
                colour: picture.palette.ink,
                width: LINE_WIDTH,
            };
            picture.add_line(left, *y, right, *y, stroke);
        } else {
            paint_register_wire(picture, left, right, *y, wires.get_register_size(wire));
        }
    }
}

fn paint_name(picture: &mut Picture, name: &str, right: f64, y: f64) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.ink,
        anchor: Anchor::End,
    };
    picture.add_text(right, y, name, lettering);
}

/// Draws a double line, with a slash across its start and how many bits it stands for above
/// the slash.
fn paint_register_wire(picture: &mut Picture, left: f64, right: f64, y: f64, size: usize) {
    let stroke = Stroke {
        colour: picture.palette.quiet_ink,
        width: LINE_WIDTH,
    };
    for side in [-1.0, 1.0] {
        let line_y = y + side * DOUBLE_LINE_GAP / 2.0;
        picture.add_line(left, line_y, right, line_y, stroke);
    }
    let slash_x = left + SLASH_OFFSET;
    picture.add_line(
        slash_x - SLASH_REACH,
        y + 2.0 * SLASH_REACH,
        slash_x + SLASH_REACH,
        y - 2.0 * SLASH_REACH,
        stroke,
    );
    let lettering = Lettering {
        size: SMALL_FONT_SIZE,
        colour: picture.palette.quiet_ink,
        anchor: Anchor::Middle,
    };
    picture.add_text(slash_x, y - SIZE_RISE, &size.to_string(), lettering);
}

/// Marks each wire of a row that goes on in the row below after its end, and each wire of one
/// that goes on from the row above before its name.
fn paint_fold_marks(picture: &mut Picture, row: &Row, wire_right: f64, ys: &[f64]) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.quiet_ink,
        anchor: Anchor::Start,
    };
    let mark_gap = FOLD_MARK_ROOM - get_text_width(CONTINUES_MARK, FONT_SIZE);
    for y in ys {
        if row.is_continued {
            picture.add_text(PADDING, *y, CONTINUED_MARK, lettering);
        }
        if row.is_continuing {
            picture.add_text(wire_right + mark_gap, *y, CONTINUES_MARK, lettering);
        }
    }
}

fn paint_columns(picture: &mut Picture, row: &Row, left: f64, ys: &[f64]) {
    for (symbols, centre) in row.columns.iter().zip(&row.centres) {
        for symbol in symbols {
            paint_symbol(picture, symbol, left + centre, ys);
        }
    }
}

/// The drawing is as wide as its rows, or as the line of its phase if that is longer.
fn get_picture_width(wire_right: f64, is_folded: bool, phase_line: &str) -> f64 {
    let rows_width = wire_right + get_fold_mark_room(is_folded) + PADDING;
    let phase_width = get_text_width(phase_line, FONT_SIZE) + 2.0 * PADDING;
    rows_width.max(phase_width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_columns(count: usize) -> Vec<Vec<Symbol>> {
        vec![vec![Symbol::Reset { qubit: 0 }]; count]
    }

    #[test]
    fn a_row_has_the_columns_of_the_fold_at_most_and_one_at_least() {
        let columns = get_columns(5);

        let folded: Vec<usize> = get_rows(&columns, Some(2), None)
            .iter()
            .map(|row| row.columns.len())
            .collect();
        let narrow = get_rows(&columns, Some(0), None);
        let whole = get_rows(&columns, None, None);

        assert_eq!(folded, [2, 2, 1]);
        assert_eq!(narrow.len(), 5);
        assert_eq!(whole.len(), 1);
    }

    #[test]
    fn only_the_rows_between_the_first_and_the_last_go_on_both_ways() {
        let rows = get_rows(&get_columns(3), Some(1), None);

        let marks: Vec<(bool, bool)> = rows
            .iter()
            .map(|row| (row.is_continued, row.is_continuing))
            .collect();

        assert_eq!(marks, [(false, true), (true, true), (true, false)]);
    }

    #[test]
    fn a_circuit_with_no_column_is_one_row_of_bare_wires() {
        let rows = get_rows(&[], Some(25), Some(0.0));

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].length, WIRE_LEAD);
    }
}
