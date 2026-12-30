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

//! Draws the columns of a circuit as a LaTeX document, with the package quantikz: a table with a
//! row for each wire and a cell for what a column has on it.

mod marks;
mod text;

use crate::diagram::LatexOptions;
use crate::diagram::latex::marks::get_cells;
use crate::diagram::latex::text::{escape, get_wire_name};
use crate::diagram::symbols::Symbol;
use crate::diagram::wires::Wires;

/// What comes before the circuit. quantikz has no mark of its own for a barrier on some of the
/// qubits, nor a place for the number of a bit, so each is a style.
const PREAMBLE: &str = r"\documentclass[border=4pt, varwidth=\maxdimen]{standalone}
\usepackage{tikz}
\usetikzlibrary{quantikz2}
\tikzset{
  barrier/.style={draw=none, inner xsep=2pt, path picture={
    \draw[dashed] (path picture bounding box.north) -- (path picture bounding box.south);
  }},
  bit number/.style={pos=1, above right, font=\scriptsize},
}
\begin{document}
";
const END: &str = "\\end{document}\n";
/// Ends a wire that goes on below, and starts one that goes on from above.
const FOLD_MARK: &str = r"\ \ldots\ ";

/// The columns of a circuit as the text of a LaTeX file. `phase_line` is what is said above the
/// drawing of a phase of the whole circuit, or nothing.
pub(crate) fn get_latex(
    columns: &[Vec<Symbol>],
    wires: &Wires,
    phase_line: &str,
    options: &LatexOptions,
) -> String {
    let mut parts = Vec::new();
    if !phase_line.is_empty() {
        parts.push(format!("{}\n", escape(phase_line)));
    }
    let rows = if wires.get_count() > 0 {
        get_rows(columns, options.fold)
    } else {
        Vec::new()
    };
    for (index, row) in rows.iter().enumerate() {
        let is_continued = index > 0;
        let is_continuing = index + 1 < rows.len();
        parts.push(get_table(row, wires, is_continued, is_continuing));
    }
    // An empty line starts a new paragraph, so each part is below the one before it.
    format!("{PREAMBLE}{}{END}", parts.join("\n"))
}

/// The columns cut into rows of `fold` columns at most. A circuit with no column is one row of
/// bare wires.
fn get_rows(columns: &[Vec<Symbol>], fold: Option<usize>) -> Vec<&[Vec<Symbol>]> {
    if columns.is_empty() {
        return vec![columns];
    }
    let columns_a_row = fold.unwrap_or(columns.len()).max(1);
    columns.chunks(columns_a_row).collect()
}

/// Some columns as one circuit of quantikz: a line of text for each wire.
fn get_table(
    columns: &[Vec<Symbol>],
    wires: &Wires,
    is_continued: bool,
    is_continuing: bool,
) -> String {
    let mut lines = Vec::with_capacity(wires.get_count());
    for wire in 0..wires.get_count() {
        lines.push(get_line_start(wire, wires, is_continued));
    }
    for symbols in columns {
        let cells = get_cells(symbols, wires.get_count());
        for (line, cell) in lines.iter_mut().zip(cells) {
            line.push(cell);
        }
    }
    // An empty cell at the end is a last piece of wire.
    let end = if is_continuing { FOLD_MARK } else { "" };
    let mut texts = Vec::with_capacity(lines.len());
    for mut line in lines {
        line.push(end.to_owned());
        texts.push(line.join(" & ").trim_end().to_owned());
    }
    let table = texts.join(" \\\\\n");
    format!("\\begin{{quantikz}}\n{table}\n\\end{{quantikz}}\n")
}

/// The first cells of a wire: its name, and for a register a double line and how many bits it
/// has.
fn get_line_start(wire: usize, wires: &Wires, is_continued: bool) -> Vec<String> {
    let name = get_wire_name(&wires.names[wire], wires.are_numbered[wire]);
    let mut cells = vec![format!(r"\lstick{{{name}}}")];
    if is_continued {
        cells.push(FOLD_MARK.to_owned());
    }
    if wires.is_qubit(wire) {
        cells.push(String::new());
    } else {
        cells[0].push_str(r"\setwiretype{c}");
        cells.push(format!(r"\qwbundle{{{}}}", wires.get_register_size(wire)));
    }
    cells
}
