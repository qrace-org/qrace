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

//! The logo of qrace, in the characters of a terminal.

use clap::builder::StyledStr;
use clap::builder::styling::{Ansi256Color, Style};

/// The ring of each line of the logo, and what is of the tail right of it.
// From his fullness we all received grace upon grace. John 1:16
const LINES: [(&str, &str); 8] = [
    ("    ▄▄▄▄▄▄▄", ""),
    ("  ▄█▀▀   ▀▀█▄", ""),
    (" ██         ██", ""),
    (" █          ", "███"),
    (" █▄     ", "██▄ ▀▀▀"),
    (" ▀█▄     ", "▀██▄"),
    ("   ▀██████▀", "▀██▄"),
    ("             ", "▀▀"),
];
const GREEN: Ansi256Color = Ansi256Color(36);
const ORANGE: Ansi256Color = Ansi256Color(166);

/// Draws the logo. clap leaves the colours out where the help does not go to a terminal that has them.
pub(crate) fn draw_logo() -> StyledStr {
    let ring = Style::new().fg_color(Some(GREEN.into()));
    let tail = Style::new().fg_color(Some(ORANGE.into()));
    let lines = LINES.map(|(ring_part, tail_part)| {
        format!("{ring}{ring_part}{ring:#}{tail}{tail_part}{tail:#}")
    });
    StyledStr::from(lines.join("\n"))
}
