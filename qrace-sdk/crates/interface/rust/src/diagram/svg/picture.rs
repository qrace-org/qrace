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

//! An SVG picture, written an element a line. SVG is text, so a `String` is all it takes.

use crate::diagram::svg::palette::Palette;

const NAMESPACE: &str = "http://www.w3.org/2000/svg";
/// Monospace, so that the width of a text is known from how many characters it has.
const FONT_FAMILY: &str = "ui-monospace, Menlo, Consolas, DejaVu Sans Mono, monospace";
/// The width of a character of a monospace font, as a part of the font's size.
const CHARACTER_ASPECT: f64 = 0.6;
/// From the middle of a line of text down to its baseline, as a part of the font's size.
const BASELINE_DROP: f64 = 0.35;
/// The lengths of the dashes of a dashed line, and of the gaps between them.
const DASHES: &str = "4 3";

/// A picture being drawn in the colours of its palette. What is added later is drawn over
/// what was added before.
pub(crate) struct Picture {
    pub(crate) palette: Palette,
    elements: String,
}

/// The line something is drawn with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stroke {
    pub(crate) colour: &'static str,
    pub(crate) width: f64,
}

/// How a text is written.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lettering {
    pub(crate) size: f64,
    pub(crate) colour: &'static str,
    pub(crate) anchor: Anchor,
}

/// The point of a text that is put at its `x`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Anchor {
    Start,
    Middle,
    End,
}

impl Picture {
    pub(crate) fn new(palette: Palette) -> Self {
        Self {
            palette,
            elements: String::new(),
        }
    }

    pub(crate) fn add_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, stroke: Stroke) {
        let points = write_line_points(x1, y1, x2, y2);
        let stroke = write_stroke(stroke);
        self.add_element(&format!("<line {points} {stroke}/>"));
    }

    pub(crate) fn add_dashed_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, stroke: Stroke) {
        let points = write_line_points(x1, y1, x2, y2);
        let stroke = write_stroke(stroke);
        self.add_element(&format!(
            r#"<line {points} {stroke} stroke-dasharray="{DASHES}"/>"#
        ));
    }

    /// Adds a box with round corners, from its top left corner.
    pub(crate) fn add_box(
        &mut self,
        corner: (f64, f64),
        size: (f64, f64),
        radius: f64,
        fill: &str,
        stroke: Stroke,
    ) {
        let x = write_number(corner.0);
        let y = write_number(corner.1);
        let width = write_number(size.0);
        let height = write_number(size.1);
        let radius = write_number(radius);
        let stroke = write_stroke(stroke);
        self.add_element(&format!(
            r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}" fill="{fill}" {stroke}/>"#
        ));
    }

    pub(crate) fn add_circle(&mut self, x: f64, y: f64, radius: f64, fill: &str, stroke: Stroke) {
        let x = write_number(x);
        let y = write_number(y);
        let radius = write_number(radius);
        let stroke = write_stroke(stroke);
        self.add_element(&format!(
            r#"<circle cx="{x}" cy="{y}" r="{radius}" fill="{fill}" {stroke}/>"#
        ));
    }

    /// Adds a line along a path, which is written as SVG writes one: `M 0 0 L 4 4`.
    pub(crate) fn add_curve(&mut self, path: &str, stroke: Stroke) {
        let stroke = write_stroke(stroke);
        self.add_element(&format!(r#"<path d="{path}" fill="none" {stroke}/>"#));
    }

    /// Adds what a closed path holds, filled with a colour.
    pub(crate) fn add_shape(&mut self, path: &str, fill: &str) {
        self.add_element(&format!(r#"<path d="{path}" fill="{fill}"/>"#));
    }

    /// Adds what a closed path holds, filled with a colour, and says a title for it: what a
    /// browser shows when the pointer rests on it.
    pub(crate) fn add_titled_shape(&mut self, path: &str, fill: &str, title: &str) {
        let title = escape(title);
        self.add_element(&format!(
            r#"<path d="{path}" fill="{fill}"><title>{title}</title></path>"#
        ));
    }

    /// Adds a line of text, with its middle at the height of `y`.
    pub(crate) fn add_text(&mut self, x: f64, y: f64, text: &str, lettering: Lettering) {
        let attributes = write_text_attributes(x, y, lettering);
        let text = escape(text);
        self.add_element(&format!("<text {attributes}>{text}</text>"));
    }

    /// Adds a line of text turned about the point its anchor is at, by degrees clockwise.
    pub(crate) fn add_turned_text(
        &mut self,
        x: f64,
        y: f64,
        text: &str,
        lettering: Lettering,
        degrees: f64,
    ) {
        let attributes = write_text_attributes(x, y, lettering);
        let turn = format!(
            "rotate({} {} {})",
            write_number(degrees),
            write_number(x),
            write_number(y)
        );
        let text = escape(text);
        self.add_element(&format!(
            r#"<text {attributes} transform="{turn}">{text}</text>"#
        ));
    }

    fn add_element(&mut self, element: &str) {
        self.elements.push_str(element);
        self.elements.push('\n');
    }

    /// The picture as the text of an SVG file, on a surface of the palette's colour. It is
    /// shown `scale` times as large as its own units make it.
    pub(crate) fn finish(self, width: f64, height: f64, scale: f64) -> String {
        let shown_width = write_number(width * scale);
        let shown_height = write_number(height * scale);
        let width = write_number(width);
        let height = write_number(height);
        let surface = self.palette.surface;
        let mut svg = format!(
            r#"<svg xmlns="{NAMESPACE}" width="{shown_width}" height="{shown_height}" viewBox="0 0 {width} {height}" font-family="{FONT_FAMILY}">"#
        );
        svg.push('\n');
        svg.push_str(&format!(
            r#"<rect width="{width}" height="{height}" fill="{surface}"/>"#
        ));
        svg.push('\n');
        svg.push_str(&self.elements);
        svg.push_str("</svg>\n");
        svg
    }
}

/// How wide a text is in a monospace font of a size.
pub(crate) fn get_text_width(text: &str, font_size: f64) -> f64 {
    text.chars().count() as f64 * CHARACTER_ASPECT * font_size
}

/// A number with two decimals at most, without the zeros that end them: `12`, `8.4`.
pub(crate) fn write_number(number: f64) -> String {
    let fixed = format!("{number:.2}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        return "0".to_owned();
    }
    trimmed.to_owned()
}

/// A text with the characters XML reads as its own written as XML writes them.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn write_line_points(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    format!(
        r#"x1="{}" y1="{}" x2="{}" y2="{}""#,
        write_number(x1),
        write_number(y1),
        write_number(x2),
        write_number(y2)
    )
}

/// The attributes of a text whose middle is at the height of `y`.
fn write_text_attributes(x: f64, y: f64, lettering: Lettering) -> String {
    let x = write_number(x);
    let baseline = write_number(y + BASELINE_DROP * lettering.size);
    let size = write_number(lettering.size);
    let colour = lettering.colour;
    let anchor = match lettering.anchor {
        Anchor::Start => "start",
        Anchor::Middle => "middle",
        Anchor::End => "end",
    };
    format!(r#"x="{x}" y="{baseline}" font-size="{size}" fill="{colour}" text-anchor="{anchor}""#)
}

fn write_stroke(stroke: Stroke) -> String {
    format!(
        r#"stroke="{}" stroke-width="{}""#,
        stroke.colour,
        write_number(stroke.width)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_written_without_the_zeros_that_end_it() {
        let cases = [
            (12.0, "12"),
            (8.4, "8.4"),
            (0.126, "0.13"),
            (-0.001, "0"),
            (100.0, "100"),
            (-3.5, "-3.5"),
        ];

        for (number, expected) in cases {
            assert_eq!(write_number(number), expected, "{number}");
        }
    }

    #[test]
    fn what_xml_reads_as_its_own_is_escaped() {
        assert_eq!(escape(r#"a<b & "c">d"#), "a&lt;b &amp; &quot;c&quot;&gt;d");
        assert_eq!(escape("Rz(π/2)"), "Rz(π/2)");
    }
}
