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

//! Draws a circuit as text for a terminal, as SVG for a page, and as LaTeX for a paper: a line a
//! qubit, a double line a register of bits, and a column for what is done at one time, as Qiskit
//! draws it. What a run counted is drawn as a chart of bars, as SVG.
//!
//! ```
//! use qrace::{DrawOptions, QuantumCircuit, SvgOptions, draw, draw_svg};
//!
//! let bell = QuantumCircuit::from_qasm("qubit[2] q; h q[0]; cx q[0], q[1];")?;
//!
//! let drawing = draw(&bell, &DrawOptions::default())?;
//! let svg = draw_svg(&bell, &SvgOptions::default())?;
//!
//! assert_eq!(
//!     drawing,
//!     "     ┌───┐\n\
//!      q_0: ┤ H ├──■──\n\
//!      \x20    └───┘┌─┴─┐\n\
//!      q_1: ─────┤ X ├\n\
//!      \x20         └───┘\n"
//! );
//! assert!(svg.starts_with("<svg "));
//! # Ok::<(), qrace::Error>(())
//! ```

mod canvas;
mod conditions;
mod labels;
mod latex;
mod layout;
mod page;
mod paint;
mod svg;
mod symbols;
mod wires;

use std::collections::BTreeMap;

use qrace_control::{Error, ErrorKind, Result};

use crate::diagram::svg::palette::MAX_RUNS;
pub use crate::diagram::svg::palette::Theme;
use crate::diagram::wires::Wires;
use crate::evaluator::Evaluation;

/// How wide a drawing is before it goes on below, unless set: the width of a terminal.
const DEFAULT_FOLD: usize = 80;
/// How many columns a row of an SVG or LaTeX drawing has before it goes on below, unless set: Qiskit's.
const DEFAULT_PAGE_FOLD: usize = 25;

/// How a circuit is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawOptions {
    /// The most characters a line has: a longer drawing goes on below, marked with `»` and
    /// `«`. `None` for lines as long as the circuit. 80 unless set.
    pub fold: Option<usize>,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            fold: Some(DEFAULT_FOLD),
        }
    }
}

/// How a circuit is drawn as SVG.
#[derive(Debug, Clone, PartialEq)]
pub struct SvgOptions {
    /// The most columns of the circuit a row has: a longer drawing goes on in a row below,
    /// marked with `»` and `«`. `None` for one row as long as the circuit. 25 unless set.
    pub fold: Option<usize>,
    /// The most units a row is wide, before the drawing is scaled: a longer one goes on in a row
    /// below, as it does after `fold` columns. A row has one column at least. `None`, unless set,
    /// for rows as wide as their columns.
    pub width: Option<f64>,
    /// How many times its own size the drawing is shown at: 2 for twice as large. 1 unless set.
    pub scale: f64,
    /// Whether the drawing is for a light page or a dark one. Light unless set.
    pub theme: Theme,
}

impl Default for SvgOptions {
    fn default() -> Self {
        Self {
            fold: Some(DEFAULT_PAGE_FOLD),
            width: None,
            scale: 1.0,
            theme: Theme::Light,
        }
    }
}

/// How a circuit is drawn as LaTeX.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatexOptions {
    /// The most columns of the circuit a row has: a longer drawing goes on in a row below,
    /// marked with `…`. `None` for one row as long as the circuit. 25 unless set.
    pub fold: Option<usize>,
}

impl Default for LatexOptions {
    fn default() -> Self {
        Self {
            fold: Some(DEFAULT_PAGE_FOLD),
        }
    }
}

/// How the counts of a run are drawn as SVG.
#[derive(Debug, Clone, PartialEq)]
pub struct HistogramOptions {
    /// How many times its own size the chart is shown at: 2 for twice as large. 1 unless set.
    pub scale: f64,
    /// Whether the chart is for a light page or a dark one. Light unless set.
    pub theme: Theme,
    /// Whether a bar is as high as the part of the shots that had its key, and not as their
    /// count. Not unless set.
    pub should_show_probabilities: bool,
}

impl Default for HistogramOptions {
    fn default() -> Self {
        Self {
            scale: 1.0,
            theme: Theme::Light,
            should_show_probabilities: false,
        }
    }
}

/// A circuit as text. Each line ends with a line break.
pub(crate) fn draw(evaluation: &Evaluation, options: &DrawOptions) -> String {
    let wires = Wires::new(evaluation);
    let symbols = symbols::get_symbols(&evaluation.instructions, &wires);
    let columns = layout::arrange(symbols, wires.get_count());
    let painting = paint::paint(&columns, &wires);
    let mut text = labels::get_phase_line(&evaluation.instructions);
    text.push_str(&page::get_text(&painting, &wires, options.fold));
    text
}

/// A circuit as the text of an SVG file: one `<svg>` element that needs no other file. What is
/// in each column is what [`draw`] has in it.
pub(crate) fn draw_svg(evaluation: &Evaluation, options: &SvgOptions) -> String {
    let wires = Wires::new(evaluation);
    let symbols = symbols::get_symbols(&evaluation.instructions, &wires);
    let columns = layout::arrange(symbols, wires.get_count());
    let phase_line = labels::get_phase_line(&evaluation.instructions);
    svg::circuit::get_svg(&columns, &wires, phase_line.trim_end(), options)
}

/// A circuit as the text of a LaTeX file, which the package quantikz draws. What is in each
/// column is what [`draw`] has in it.
pub(crate) fn draw_latex(evaluation: &Evaluation, options: &LatexOptions) -> String {
    let wires = Wires::new(evaluation);
    let symbols = symbols::get_symbols(&evaluation.instructions, &wires);
    let columns = layout::arrange(symbols, wires.get_count());
    let phase_line = labels::get_phase_line(&evaluation.instructions);
    latex::get_latex(&columns, &wires, phase_line.trim_end(), options)
}

/// What a run counted as the text of an SVG file: a bar for each key in the order of the keys,
/// as high as its count. One `<svg>` element that needs no other file.
pub fn draw_histogram_svg(counts: &BTreeMap<String, u64>, options: &HistogramOptions) -> String {
    svg::histogram::get_svg(&[("", counts)], options)
}

/// What several runs counted as one such chart, to compare them: each key has a bar of each run
/// side by side, in the colour that the name of the run has above the chart.
///
/// # Errors
///
/// `InvalidInput` if there is no run, or there are more than 4.
pub fn draw_histogram_of_runs_svg(
    runs: &[(&str, &BTreeMap<String, u64>)],
    options: &HistogramOptions,
) -> Result<String> {
    if runs.is_empty() || runs.len() > MAX_RUNS {
        let count = runs.len();
        let message = format!("a histogram is of 1 to {MAX_RUNS} runs, and is given {count}");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(svg::histogram::get_svg(runs, options))
}
