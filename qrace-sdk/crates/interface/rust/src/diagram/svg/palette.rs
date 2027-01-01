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

//! The colours of a drawing, for a light page and for a dark one.

use crate::diagram::symbols::GateKind;

/// The most runs a chart has: each has a colour that is told from the others.
pub(crate) const MAX_RUNS: usize = 4;

/// The page a drawing is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Dark lines on white.
    #[default]
    Light,
    /// Light lines on near black.
    Dark,
}

/// The colours of one kind of gate.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GateColours {
    /// Its edges, its controls and the lines that tie them.
    pub(crate) edge: &'static str,
    /// The inside of its box.
    pub(crate) fill: &'static str,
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
    hadamard: GateColours,
    pauli: GateColours,
    phase: GateColours,
    rotation: GateColours,
    /// The inside of the box of what is no gate: a measurement, a reset or a delay.
    pub(crate) plain_fill: &'static str,
    /// The line a chart's bars stand on.
    pub(crate) axis: &'static str,
    /// The lines across a chart at the counts its axis names.
    pub(crate) grid: &'static str,
}

// The edges of the four kinds of gates differ in lightness too, so that they stay apart to readers who do
// not tell red from green.
const LIGHT: Palette = Palette {
    surface: "#ffffff",
    ink: "#191919",
    quiet_ink: "#666666",
    hadamard: GateColours {
        edge: "#821744",
        fill: "#f6d3df",
    },
    pauli: GateColours {
        edge: "#257de0",
        fill: "#cce3fd",
    },
    phase: GateColours {
        edge: "#22775b",
        fill: "#cfeadd",
    },
    rotation: GateColours {
        edge: "#c67a10",
        fill: "#fbe6c6",
    },
    plain_fill: "#efefef",
    axis: "#c2c2c2",
    grid: "#e7e7e7",
};

const DARK: Palette = Palette {
    surface: "#191919",
    ink: "#efefef",
    quiet_ink: "#9c9c9c",
    hadamard: GateColours {
        edge: "#c32265",
        fill: "#5c1433",
    },
    pauli: GateColours {
        edge: "#338ced",
        fill: "#0e3d7e",
    },
    phase: GateColours {
        edge: "#97edd0",
        fill: "#1f4d40",
    },
    rotation: GateColours {
        edge: "#ed961d",
        fill: "#5e3a08",
    },
    plain_fill: "#383838",
    axis: "#474747",
    grid: "#303030",
};

impl Palette {
    /// The colour of the bars of a run in a chart, by its place among the runs.
    pub(crate) fn get_run_colour(&self, place: usize) -> &'static str {
        let colours = [self.pauli, self.rotation, self.phase, self.hadamard];
        colours[place % MAX_RUNS].edge
    }

    pub(crate) fn get_gate_colours(&self, kind: GateKind) -> GateColours {
        match kind {
            GateKind::Hadamard => self.hadamard,
            GateKind::Pauli => self.pauli,
            GateKind::Phase => self.phase,
            GateKind::Rotation => self.rotation,
            GateKind::Delay => GateColours {
                edge: self.quiet_ink,
                fill: self.plain_fill,
            },
        }
    }
}

pub(crate) fn get_palette(theme: Theme) -> Palette {
    match theme {
        Theme::Light => LIGHT,
        Theme::Dark => DARK,
    }
}
