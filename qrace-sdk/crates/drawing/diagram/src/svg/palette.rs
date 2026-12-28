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

//! The colours of a drawing, for a light page and for a dark one.

/// The page a drawing is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Dark lines on white.
    #[default]
    Light,
    /// Light lines on near black.
    Dark,
}

/// The colour of each part of a drawing, as SVG writes a colour: `#257de0`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Palette {
    /// What the drawing is drawn on.
    pub(crate) surface: &'static str,
    /// Wires of qubits and what is written.
    pub(crate) ink: &'static str,
    /// What is of the bits, and what is said beside the drawing.
    pub(crate) quiet_ink: &'static str,
    /// The edges of gates, their controls and the lines that tie them, and the bars of a chart.
    pub(crate) accent: &'static str,
    /// The inside of the box of a gate.
    pub(crate) gate_fill: &'static str,
    /// The inside of the box of a measurement or a reset.
    pub(crate) plain_fill: &'static str,
    /// The line a chart's bars stand on.
    pub(crate) axis: &'static str,
    /// The lines across a chart at the counts its axis names.
    pub(crate) grid: &'static str,
}

const LIGHT: Palette = Palette {
    surface: "#ffffff",
    ink: "#191919",
    quiet_ink: "#666666",
    accent: "#257de0",
    gate_fill: "#cce3fd",
    plain_fill: "#efefef",
    axis: "#c2c2c2",
    grid: "#e7e7e7",
};

const DARK: Palette = Palette {
    surface: "#191919",
    ink: "#efefef",
    quiet_ink: "#9c9c9c",
    accent: "#338ced",
    gate_fill: "#0e3d7e",
    plain_fill: "#383838",
    axis: "#474747",
    grid: "#303030",
};

pub(crate) fn get_palette(theme: Theme) -> Palette {
    match theme {
        Theme::Light => LIGHT,
        Theme::Dark => DARK,
    }
}
