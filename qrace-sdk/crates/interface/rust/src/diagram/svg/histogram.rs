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

//! Draws what a run counted as SVG: a bar for each value its bits had, as high as its count.

use std::collections::BTreeMap;

use crate::diagram::HistogramOptions;
use crate::diagram::svg::palette::get_palette;
use crate::diagram::svg::picture::{
    Anchor, Lettering, Picture, Stroke, get_text_width, write_number,
};

const FONT_SIZE: f64 = 11.0;
/// How thick the lines across the chart are.
const GRID_WIDTH: f64 = 1.0;
/// The space around the chart.
const PADDING: f64 = 12.0;
/// How high the tallest bar is.
const PLOT_HEIGHT: f64 = 200.0;
/// How wide the bars are together, where each has no less and no more room than it may.
const PLOT_WIDTH: f64 = 480.0;
/// The least and the most room a bar has, with the air beside it.
const MIN_BAND: f64 = 16.0;
const MAX_BAND: f64 = 48.0;
/// A chart of no bars is this wide.
const EMPTY_WIDTH: f64 = 96.0;
/// A bar is no wider than this, however much room it has.
const MAX_BAR_WIDTH: f64 = 24.0;
/// The air between a bar and the next.
const BAR_GAP: f64 = 4.0;
/// How round the top corners of a bar are. Its foot is square, as it stands on the axis.
const BAR_RADIUS: f64 = 4.0;
/// The most lines across the chart above the axis.
const MAX_TICKS: u64 = 5;
/// The step from one line across the chart to the next is one of these, times a power of 10.
const ROUND_STEPS: [u64; 3] = [1, 2, 5];
/// Between the chart and what is written beside it, above it and below it.
const LABEL_GAP: f64 = 6.0;
/// The least air between the keys of neighbouring bars, written flat.
const KEY_AIR: f64 = 6.0;
/// The least air between the counts above neighbouring bars.
const COUNT_AIR: f64 = 4.0;
/// How far a key that is too long to be written flat is turned, in degrees.
const KEY_TURN: f64 = 60.0;
/// An axis that reaches this count is written short: `10K`, not `10,000`.
const SHORT_FROM: u64 = 10_000;
/// The letters a count written short ends with, the largest first, and what each stands for.
const SHORT_UNITS: [(&str, u64); 4] = [
    ("T", 1_000_000_000_000),
    ("B", 1_000_000_000),
    ("M", 1_000_000),
    ("K", 1_000),
];

/// Where the bars are, and how high a count is drawn.
struct Plot {
    left: f64,
    /// The height of the axis the bars stand on.
    bottom: f64,
    width: f64,
    /// The room of each bar, with the air beside it.
    band: f64,
    /// The count of the tallest bar, and 1 at least.
    highest: u64,
}

/// Counts as the text of an SVG file: a bar for each key, in the order of the keys.
pub(crate) fn get_svg(counts: &BTreeMap<String, u64>, options: &HistogramOptions) -> String {
    let highest = get_highest(counts);
    let ticks = get_ticks(highest);
    let band = get_band(counts.len());
    let key_width = get_key_width(counts);
    let is_key_turned = key_width + KEY_AIR > band;
    let plot = Plot {
        left: get_plot_left(&ticks, highest, key_width, is_key_turned, band),
        bottom: PADDING + FONT_SIZE + LABEL_GAP + PLOT_HEIGHT,
        width: get_plot_width(counts.len(), band),
        band,
        highest,
    };
    let mut picture = Picture::new(get_palette(options.theme));
    paint_axis(&mut picture, &plot, &ticks);
    paint_bars(&mut picture, &plot, counts);
    if is_room_for_counts(counts, band) {
        paint_counts(&mut picture, &plot, counts);
    }
    paint_keys(&mut picture, &plot, counts, is_key_turned);
    let width = plot.left + plot.width + PADDING;
    let height = plot.bottom + get_keys_height(key_width, is_key_turned) + PADDING;
    picture.finish(width, height, options.scale)
}

impl Plot {
    /// The middle of the bar of a place among the bars.
    fn get_x(&self, place: usize) -> f64 {
        self.left + (place as f64 + 0.5) * self.band
    }

    /// The height a count is drawn at: the axis for 0, and the top of the plot for the highest.
    fn get_y(&self, count: u64) -> f64 {
        self.bottom - count as f64 / self.highest as f64 * PLOT_HEIGHT
    }
}

/// The highest count, and 1 where there is none above 0, so that it can be divided by.
fn get_highest(counts: &BTreeMap<String, u64>) -> u64 {
    let mut highest = 1;
    for count in counts.values() {
        highest = highest.max(*count);
    }
    highest
}

/// The counts the lines across the chart are at: 0, then round numbers up to the highest count.
fn get_ticks(highest: u64) -> Vec<u64> {
    let step = get_tick_step(highest);
    let mut ticks = vec![0];
    let mut tick = step;
    while tick <= highest {
        ticks.push(tick);
        // The highest count can be near the largest number a `u64` holds.
        match tick.checked_add(step) {
            Some(next) => tick = next,
            None => break,
        }
    }
    ticks
}

/// The smallest round step that has no more ticks than a chart is to have.
fn get_tick_step(highest: u64) -> u64 {
    let mut power_of_ten = 1;
    loop {
        for round_step in ROUND_STEPS {
            let step = round_step * power_of_ten;
            if highest / step <= MAX_TICKS {
                return step;
            }
        }
        power_of_ten *= 10;
    }
}

/// The room each bar has: more keys have less each, down to the least a bar and its key need.
/// From there on, more keys make a wider chart.
fn get_band(key_count: usize) -> f64 {
    let even_share = PLOT_WIDTH / key_count.max(1) as f64;
    even_share.clamp(MIN_BAND, MAX_BAND)
}

fn get_plot_width(key_count: usize, band: f64) -> f64 {
    if key_count == 0 {
        return EMPTY_WIDTH;
    }
    key_count as f64 * band
}

/// How wide the longest key is.
fn get_key_width(counts: &BTreeMap<String, u64>) -> f64 {
    let mut width: f64 = 0.0;
    for key in counts.keys() {
        width = width.max(get_text_width(key, FONT_SIZE));
    }
    width
}

/// Where the plot starts: after the counts of its axis, or further if the key of the first bar,
/// turned, reaches further left than they do.
fn get_plot_left(
    ticks: &[u64],
    highest: u64,
    key_width: f64,
    is_key_turned: bool,
    band: f64,
) -> f64 {
    let mut tick_width: f64 = 0.0;
    for tick in ticks {
        let text = write_tick(*tick, highest);
        tick_width = tick_width.max(get_text_width(&text, FONT_SIZE));
    }
    let mut room = tick_width + LABEL_GAP;
    if is_key_turned {
        let key_reach = key_width * KEY_TURN.to_radians().cos() - band / 2.0;
        room = room.max(key_reach);
    }
    PADDING + room
}

/// Draws a line across the chart at each tick with its count before it. The line at 0 is the
/// axis the bars stand on.
fn paint_axis(picture: &mut Picture, plot: &Plot, ticks: &[u64]) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.quiet_ink,
        anchor: Anchor::End,
    };
    for tick in ticks {
        let y = plot.get_y(*tick);
        let colour = if *tick == 0 {
            picture.palette.axis
        } else {
            picture.palette.grid
        };
        let stroke = Stroke {
            colour,
            width: GRID_WIDTH,
        };
        picture.add_line(plot.left, y, plot.left + plot.width, y, stroke);
        let text = write_tick(*tick, plot.highest);
        picture.add_text(plot.left - LABEL_GAP, y, &text, lettering);
    }
}

/// Draws the bar of each count that is above 0. Its title says its key and its count.
fn paint_bars(picture: &mut Picture, plot: &Plot, counts: &BTreeMap<String, u64>) {
    let width = (plot.band - BAR_GAP).min(MAX_BAR_WIDTH);
    for (place, (key, count)) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        let left = plot.get_x(place) - width / 2.0;
        let path = get_bar_path(left, plot.get_y(*count), width, plot.bottom);
        let title = format!("{key}: {}", write_in_full(*count));
        picture.add_titled_shape(&path, picture.palette.accent, &title);
    }
}

/// The outline of a bar: up its left side, round its two top corners, and down its right side.
fn get_bar_path(left: f64, top: f64, width: f64, bottom: f64) -> String {
    let radius = BAR_RADIUS.min(bottom - top);
    let right = write_number(left + width);
    let corner_left = write_number(left + radius);
    let corner_right = write_number(left + width - radius);
    let shoulder = write_number(top + radius);
    let left = write_number(left);
    let top = write_number(top);
    let bottom = write_number(bottom);
    format!(
        "M {left} {bottom} L {left} {shoulder} Q {left} {top} {corner_left} {top} \
         L {corner_right} {top} Q {right} {top} {right} {shoulder} L {right} {bottom} Z"
    )
}

/// Whether the count of every bar can be written above it without touching its neighbours'.
fn is_room_for_counts(counts: &BTreeMap<String, u64>, band: f64) -> bool {
    let mut widest: f64 = 0.0;
    for count in counts.values() {
        let text = write_in_full(*count);
        widest = widest.max(get_text_width(&text, FONT_SIZE));
    }
    widest + COUNT_AIR <= band
}

fn paint_counts(picture: &mut Picture, plot: &Plot, counts: &BTreeMap<String, u64>) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.ink,
        anchor: Anchor::Middle,
    };
    for (place, count) in counts.values().enumerate() {
        let y = plot.get_y(*count) - LABEL_GAP - FONT_SIZE / 2.0;
        picture.add_text(plot.get_x(place), y, &write_in_full(*count), lettering);
    }
}

/// Writes each key under its bar: flat where there is room, and turned to end under the bar
/// where there is not.
fn paint_keys(
    picture: &mut Picture,
    plot: &Plot,
    counts: &BTreeMap<String, u64>,
    is_key_turned: bool,
) {
    let colour = picture.palette.quiet_ink;
    let y = plot.bottom + LABEL_GAP + FONT_SIZE / 2.0;
    for (place, key) in counts.keys().enumerate() {
        let x = plot.get_x(place);
        if is_key_turned {
            let lettering = Lettering {
                size: FONT_SIZE,
                colour,
                anchor: Anchor::End,
            };
            picture.add_turned_text(x, y, key, lettering, -KEY_TURN);
        } else {
            let lettering = Lettering {
                size: FONT_SIZE,
                colour,
                anchor: Anchor::Middle,
            };
            picture.add_text(x, y, key, lettering);
        }
    }
}

/// How far below the axis the keys reach.
fn get_keys_height(key_width: f64, is_key_turned: bool) -> f64 {
    if is_key_turned {
        LABEL_GAP + FONT_SIZE + key_width * KEY_TURN.to_radians().sin()
    } else {
        LABEL_GAP + FONT_SIZE
    }
}

/// A count of the axis: in full where the axis stays below 10,000, and short where it does not.
fn write_tick(count: u64, highest: u64) -> String {
    if highest < SHORT_FROM {
        return write_in_full(count);
    }
    for (letter, size) in SHORT_UNITS {
        if count >= size {
            return format!("{}{letter}", write_number(count as f64 / size as f64));
        }
    }
    count.to_string()
}

/// A count with a comma before every three digits: `1,024`.
fn write_in_full(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        let digits_left = digits.len() - place;
        if place > 0 && digits_left.is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round_numbers_up_to_the_highest_count() {
        let cases: [(u64, &[u64]); 8] = [
            (1, &[0, 1]),
            (3, &[0, 1, 2, 3]),
            (7, &[0, 2, 4, 6]),
            (498, &[0, 100, 200, 300, 400]),
            (1024, &[0, 200, 400, 600, 800, 1000]),
            (1200, &[0, 500, 1000]),
            (60_000, &[0, 20_000, 40_000, 60_000]),
            (
                u64::MAX,
                &[
                    0,
                    5_000_000_000_000_000_000,
                    10_000_000_000_000_000_000,
                    15_000_000_000_000_000_000,
                ],
            ),
        ];

        for (highest, expected) in cases {
            assert_eq!(get_ticks(highest), expected, "{highest}");
        }
    }

    #[test]
    fn a_count_is_written_in_full_with_commas_and_short_on_a_long_axis() {
        assert_eq!(write_in_full(0), "0");
        assert_eq!(write_in_full(999), "999");
        assert_eq!(write_in_full(1024), "1,024");
        assert_eq!(write_in_full(1_234_567), "1,234,567");
        assert_eq!(write_tick(2000, 9999), "2,000");
        assert_eq!(write_tick(0, 60_000), "0");
        assert_eq!(write_tick(20_000, 60_000), "20K");
        assert_eq!(write_tick(2_500_000, 9_000_000), "2.5M");
        assert_eq!(write_tick(5_000_000_000_000, u64::MAX), "5T");
    }

    #[test]
    fn more_keys_have_less_room_each_and_then_make_a_wider_chart() {
        assert_eq!(get_band(0), MAX_BAND);
        assert_eq!(get_band(4), MAX_BAND);
        assert_eq!(get_band(16), 30.0);
        assert_eq!(get_band(64), MIN_BAND);
        assert_eq!(get_plot_width(64, get_band(64)), 1024.0);
        assert_eq!(get_plot_width(0, get_band(0)), EMPTY_WIDTH);
    }
}
