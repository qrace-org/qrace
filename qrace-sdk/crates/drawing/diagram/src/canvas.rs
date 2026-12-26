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

//! A grid of characters that lines are drawn on. Where two lines meet, the grid writes the
//! character that joins them.

/// The sides of a cell that a line reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sides {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

pub(crate) const NONE: Sides = Sides::new(false, false, false, false);
pub(crate) const UP: Sides = Sides::new(true, false, false, false);
pub(crate) const DOWN: Sides = Sides::new(false, true, false, false);
pub(crate) const ACROSS: Sides = Sides::new(false, false, true, true);
pub(crate) const UP_AND_DOWN: Sides = Sides::new(true, true, false, false);
pub(crate) const TOP_LEFT_CORNER: Sides = Sides::new(false, true, false, true);
pub(crate) const TOP_RIGHT_CORNER: Sides = Sides::new(false, true, true, false);
pub(crate) const BOTTOM_LEFT_CORNER: Sides = Sides::new(true, false, false, true);
pub(crate) const BOTTOM_RIGHT_CORNER: Sides = Sides::new(true, false, true, false);

/// The character of each way lines meet in a cell.
const LINES: [(char, Sides); 12] = [
    (' ', NONE),
    ('─', ACROSS),
    ('│', UP_AND_DOWN),
    ('┌', TOP_LEFT_CORNER),
    ('┐', TOP_RIGHT_CORNER),
    ('└', BOTTOM_LEFT_CORNER),
    ('┘', BOTTOM_RIGHT_CORNER),
    ('├', Sides::new(true, true, false, true)),
    ('┤', Sides::new(true, true, true, false)),
    ('┬', Sides::new(false, true, true, true)),
    ('┴', Sides::new(true, false, true, true)),
    ('┼', Sides::new(true, true, true, true)),
];

pub(crate) struct Canvas {
    rows: Vec<Vec<char>>,
}

impl Sides {
    const fn new(up: bool, down: bool, left: bool, right: bool) -> Self {
        Self {
            up,
            down,
            left,
            right,
        }
    }
}

impl Canvas {
    pub(crate) fn new(row_count: usize) -> Self {
        Self {
            rows: vec![Vec::new(); row_count],
        }
    }

    pub(crate) fn get_row_count(&self) -> usize {
        self.rows.len()
    }

    pub(crate) fn get_width(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }

    /// Adds blank columns on the right.
    pub(crate) fn widen(&mut self, column_count: usize) {
        let width = self.get_width() + column_count;
        for row in &mut self.rows {
            row.resize(width, ' ');
        }
    }

    pub(crate) fn get(&self, row: usize, column: usize) -> char {
        self.rows[row][column]
    }

    /// Writes a character over what is there.
    pub(crate) fn put(&mut self, row: usize, column: usize, character: char) {
        self.rows[row][column] = character;
    }

    /// Writes text over what is there, from a column rightwards.
    pub(crate) fn put_text(&mut self, row: usize, column: usize, text: &str) {
        for (offset, character) in text.chars().enumerate() {
            self.put(row, column + offset, character);
        }
    }

    /// Draws a line to some sides of a cell, joined to the lines the cell has.
    pub(crate) fn join(&mut self, row: usize, column: usize, sides: Sides) {
        let there = get_sides(self.get(row, column));
        let joined = Sides {
            up: there.up || sides.up,
            down: there.down || sides.down,
            left: there.left || sides.left,
            right: there.right || sides.right,
        };
        self.put(row, column, get_character(joined));
    }

    /// The characters of a row from one column up to another.
    pub(crate) fn get_text(&self, row: usize, from: usize, to: usize) -> String {
        self.rows[row][from..to].iter().collect()
    }
}

/// The sides a character's lines reach. A character that is no line reaches none.
fn get_sides(character: char) -> Sides {
    for (line, sides) in LINES {
        if line == character {
            return sides;
        }
    }
    NONE
}

fn get_character(sides: Sides) -> char {
    for (line, its_sides) in LINES {
        if its_sides == sides {
            return line;
        }
    }
    // A line to one side alone has no character of its own: it is drawn right through.
    if sides.up || sides.down { '│' } else { '─' }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_that_meet_are_joined() {
        let mut canvas = Canvas::new(1);
        canvas.widen(3);
        canvas.join(0, 0, BOTTOM_LEFT_CORNER);
        canvas.join(0, 0, TOP_LEFT_CORNER);
        canvas.join(0, 1, ACROSS);
        canvas.join(0, 1, UP);
        canvas.join(0, 2, ACROSS);
        canvas.join(0, 2, UP_AND_DOWN);

        assert_eq!(canvas.get_text(0, 0, 3), "├┴┼");
    }

    #[test]
    fn text_is_written_over_what_is_there() {
        let mut canvas = Canvas::new(1);
        canvas.widen(4);
        canvas.join(0, 1, ACROSS);
        canvas.put_text(0, 1, "Rz");

        assert_eq!(canvas.get_text(0, 0, 4), " Rz ");
    }
}
