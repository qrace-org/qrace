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

//! Cuts a painted circuit into pages no wider than a terminal, and writes them as text.

use crate::diagram::canvas::Canvas;
use crate::diagram::paint::Painting;
use crate::diagram::wires::{Wires, get_wire};

/// Ends each line of a page that goes on below.
const CONTINUES_MARK: char = '»';
/// Starts each line of a page that goes on from above.
const CONTINUED_MARK: char = '«';

/// The columns of the canvas one page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Page {
    from: usize,
    to: usize,
}

/// A painting as lines of text, each with the label of its wire before it. A circuit wider
/// than `fold` characters goes on below, on a page of its own.
pub(crate) fn get_text(painting: &Painting, wires: &Wires, fold: Option<usize>) -> String {
    let labels = align_right(&wires.labels);
    let label_width = labels.first().map_or(0, |label| label.chars().count());
    let room = fold.map(|fold| get_room(fold, label_width));
    let pages = split(&painting.column_ends, room);
    let mut text = String::new();
    for (index, page) in pages.iter().enumerate() {
        let is_continued = index > 0;
        let is_continuing = index + 1 < pages.len();
        for row in get_rows_shown(&painting.canvas, *page) {
            let label = get_label(&labels, row, label_width);
            let drawing = painting.canvas.get_text(row, page.from, page.to);
            text.push_str(&get_line(&label, &drawing, is_continued, is_continuing));
            text.push('\n');
        }
    }
    text
}

/// The labels with spaces before them, so that all are as long as the longest.
fn align_right(labels: &[String]) -> Vec<String> {
    let width = labels
        .iter()
        .map(|label| label.chars().count())
        .max()
        .unwrap_or(0);
    labels
        .iter()
        .map(|label| format!("{label:>width$}"))
        .collect()
}

/// How many characters of the drawing fit a line, beside its label and the marks of a page
/// that goes on.
fn get_room(fold: usize, label_width: usize) -> usize {
    let marks = 2;
    fold.saturating_sub(label_width + marks)
}

/// Cuts the canvas into pages at the ends of columns, each page as wide as there is room for
/// and at least one column wide.
fn split(column_ends: &[usize], room: Option<usize>) -> Vec<Page> {
    let mut pages = Vec::new();
    let mut page = Page { from: 0, to: 0 };
    for end in column_ends {
        let is_empty = page.to == page.from;
        let is_past_room = room.is_some_and(|room| end - page.from > room);
        if is_past_room && !is_empty {
            pages.push(page);
            page = Page {
                from: page.to,
                to: page.to,
            };
        }
        page.to = *end;
    }
    pages.push(page);
    pages
}

/// The rows of a page that are written: all of them, but for a first and a last row with
/// nothing on them.
fn get_rows_shown(canvas: &Canvas, page: Page) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..canvas.get_row_count()).collect();
    let is_blank = |row: &usize| canvas.get_text(*row, page.from, page.to).trim().is_empty();
    if rows.last().is_some_and(is_blank) {
        rows.pop();
    }
    if rows.first().is_some_and(is_blank) {
        rows.remove(0);
    }
    rows
}

/// What is written before a row: the label of its wire, or as many spaces between two wires.
fn get_label(labels: &[String], row: usize, label_width: usize) -> String {
    match get_wire(row) {
        Some(wire) => labels[wire].clone(),
        None => " ".repeat(label_width),
    }
}

fn get_line(label: &str, drawing: &str, is_continued: bool, is_continuing: bool) -> String {
    let mut line = String::new();
    if is_continued {
        line.push(CONTINUED_MARK);
    }
    line.push_str(label);
    line.push_str(drawing);
    if is_continuing {
        line.push(CONTINUES_MARK);
        return line;
    }
    line.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_takes_the_columns_there_is_room_for_and_one_at_least() {
        let column_ends = [5, 10, 15, 40, 45];

        let pages = split(&column_ends, Some(12));
        let whole = split(&column_ends, None);

        let cuts: Vec<(usize, usize)> = pages.iter().map(|page| (page.from, page.to)).collect();
        assert_eq!(cuts, [(0, 10), (10, 15), (15, 40), (40, 45)]);
        assert_eq!(whole, [Page { from: 0, to: 45 }]);
    }
}
