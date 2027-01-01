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

//! Draws what runs counted as SVG: a bar for each value their bits had, as high as its count or
//! its probability.

use std::collections::{BTreeMap, BTreeSet};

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
/// The most room of a bar that has others of its key beside it, so that they are seen as a group.
const MAX_GROUPED_BAND: f64 = 38.0;
/// A chart of no bars is this wide.
const EMPTY_WIDTH: f64 = 96.0;
/// A bar is no wider than this, however much room it has.
const MAX_BAR_WIDTH: f64 = 24.0;
/// The air between a bar and the next.
const BAR_GAP: f64 = 4.0;
/// The air between the bars of one key and those of the next, where a key has several.
const GROUP_GAP: f64 = 24.0;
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
/// How many steps of the axis a probability of 1 is.
const PROBABILITY_STEPS: f64 = 1e6;
/// The side of the square before the name of a run.
const SWATCH_SIZE: f64 = 10.0;
/// Between the name of a run and the square of the next.
const LEGEND_GAP: f64 = 16.0;
/// The letters a count written short ends with, the largest first, and what each stands for.
const SHORT_UNITS: [(&str, u64); 4] = [
    ("T", 1_000_000_000_000),
    ("B", 1_000_000_000),
    ("M", 1_000_000),
    ("K", 1_000),
];

/// What the runs are drawn as: their keys, a row of bars for each run, and the lines across.
struct Chart {
    keys: Vec<String>,
    runs: Vec<Run>,
    ticks: Vec<Mark>,
}

/// One run: its name, and a bar for each key of the chart.
struct Run {
    name: String,
    bars: Vec<Mark>,
}

/// A bar, or a line across the chart.
struct Mark {
    /// How high it is, where the highest bar is 1.
    height: f64,
    /// What is written beside it.
    text: String,
}

/// Where the bars are.
struct Plot {
    left: f64,
    /// The height of the axis the bars stand on.
    bottom: f64,
    width: f64,
    /// The room of each bar, with the air beside it.
    slot: f64,
    /// The room of the bars of one key, with the air beside them.
    band: f64,
}

/// What runs counted as the text of an SVG file, each run with its name: a bar of each run for
/// each key, in the order of the keys. The names are written where there is more than one run.
pub(crate) fn get_svg(
    runs: &[(&str, &BTreeMap<String, u64>)],
    options: &HistogramOptions,
) -> String {
    let chart = if options.should_show_probabilities {
        get_chart_of_probabilities(runs)
    } else {
        get_chart_of_counts(runs)
    };
    let has_legend = chart.runs.len() > 1;
    let legend_height = if has_legend { FONT_SIZE + PADDING } else { 0.0 };
    let slot = get_slot(chart.keys.len(), chart.runs.len());
    let band = get_band(slot, chart.runs.len());
    let key_width = get_longest_width(&chart.keys);
    let is_key_turned = key_width + KEY_AIR > band;
    let plot = Plot {
        left: get_plot_left(&chart.ticks, key_width, is_key_turned, band),
        bottom: PADDING + legend_height + FONT_SIZE + LABEL_GAP + PLOT_HEIGHT,
        width: get_plot_width(chart.keys.len(), band),
        slot,
        band,
    };
    let mut picture = Picture::new(get_palette(options.theme));
    if has_legend {
        paint_legend(&mut picture, &chart.runs);
    }
    paint_axis(&mut picture, &plot, &chart.ticks);
    paint_bars(&mut picture, &plot, &chart);
    if is_room_for_values(&chart.runs, slot) {
        paint_values(&mut picture, &plot, &chart.runs);
    }
    paint_keys(&mut picture, &plot, &chart.keys, is_key_turned);
    let mut width = plot.left + plot.width + PADDING;
    if has_legend {
        width = width.max(get_legend_width(&chart.runs));
    }
    let height = plot.bottom + get_keys_height(key_width, is_key_turned) + PADDING;
    picture.finish(width, height, options.scale)
}

impl Plot {
    /// The middle of the bars of a key.
    fn get_key_x(&self, key: usize) -> f64 {
        self.left + (key as f64 + 0.5) * self.band
    }

    /// The middle of the bar that one of `run_count` runs has for a key.
    fn get_bar_x(&self, key: usize, run: usize, run_count: usize) -> f64 {
        let places_from_middle = run as f64 - (run_count as f64 - 1.0) / 2.0;
        self.get_key_x(key) + places_from_middle * self.slot
    }

    /// Where a mark is: on the axis for 0, and at the top of the plot for the highest.
    fn get_y(&self, mark: &Mark) -> f64 {
        self.bottom - mark.height * PLOT_HEIGHT
    }
}

fn get_chart_of_counts(runs: &[(&str, &BTreeMap<String, u64>)]) -> Chart {
    // The highest is 1 where there is no count above 0, so that it can be divided by.
    let mut highest = 1;
    for (_, counts) in runs {
        highest = counts.values().copied().fold(highest, u64::max);
    }
    let get_height = |count: u64| count as f64 / highest as f64;
    let ticks = get_ticks(highest).into_iter().map(|tick| Mark {
        height: get_height(tick),
        text: write_tick(tick, highest),
    });
    let ticks = ticks.collect();
    get_chart(runs, ticks, |count, _| Mark {
        height: get_height(count),
        text: write_in_full(count),
    })
}

/// The same with the part of its run that each count is.
fn get_chart_of_probabilities(runs: &[(&str, &BTreeMap<String, u64>)]) -> Chart {
    let mut highest: f64 = 0.0;
    for (_, counts) in runs {
        let shots = get_shots(counts);
        for count in counts.values() {
            highest = highest.max(get_probability(*count, shots));
        }
    }
    if highest == 0.0 {
        highest = 1.0;
    }
    let highest_step = (highest * PROBABILITY_STEPS).round() as u64;
    let ticks = get_ticks(highest_step.max(1)).into_iter().map(|tick| {
        let probability = tick as f64 / PROBABILITY_STEPS;
        Mark {
            height: probability / highest,
            text: probability.to_string(),
        }
    });
    let ticks = ticks.collect();
    get_chart(runs, ticks, |count, shots| {
        let probability = get_probability(count, shots);
        Mark {
            height: probability / highest,
            text: format!("{probability:.3}"),
        }
    })
}

/// A chart of every key that a run has. `get_bar` makes the bar of a count in a run of so many
/// shots, and the count is 0 for a key that its run has not.
fn get_chart(
    runs: &[(&str, &BTreeMap<String, u64>)],
    ticks: Vec<Mark>,
    get_bar: impl Fn(u64, f64) -> Mark,
) -> Chart {
    let mut keys = BTreeSet::new();
    for (_, counts) in runs {
        keys.extend(counts.keys().cloned());
    }
    let mut drawn_runs = Vec::with_capacity(runs.len());
    for (name, counts) in runs {
        let shots = get_shots(counts);
        let mut bars = Vec::with_capacity(keys.len());
        for key in &keys {
            bars.push(get_bar(counts.get(key).copied().unwrap_or(0), shots));
        }
        drawn_runs.push(Run {
            name: (*name).to_owned(),
            bars,
        });
    }
    Chart {
        keys: keys.into_iter().collect(),
        runs: drawn_runs,
        ticks,
    }
}

/// How many shots were counted. As a float, which counts near the largest `u64` add up to.
fn get_shots(counts: &BTreeMap<String, u64>) -> f64 {
    counts.values().map(|count| *count as f64).sum()
}

fn get_probability(count: u64, shots: f64) -> f64 {
    if count == 0 {
        return 0.0;
    }
    count as f64 / shots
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

/// The room each bar has: more bars have less each, down to the least a bar needs. From there
/// on, more bars make a wider chart.
fn get_slot(key_count: usize, run_count: usize) -> f64 {
    let even_share = PLOT_WIDTH / (key_count * run_count).max(1) as f64;
    let most = if run_count > 1 {
        MAX_GROUPED_BAND
    } else {
        MAX_BAND
    };
    even_share.clamp(MIN_BAND, most)
}

/// The room the bars of one key have: one bar of each run.
fn get_band(slot: f64, run_count: usize) -> f64 {
    if run_count > 1 {
        run_count as f64 * slot + GROUP_GAP
    } else {
        slot
    }
}

fn get_plot_width(key_count: usize, band: f64) -> f64 {
    if key_count == 0 {
        return EMPTY_WIDTH;
    }
    key_count as f64 * band
}

/// How wide the longest of some texts is.
fn get_longest_width<'a>(texts: impl IntoIterator<Item = &'a String>) -> f64 {
    let mut width: f64 = 0.0;
    for text in texts {
        width = width.max(get_text_width(text, FONT_SIZE));
    }
    width
}

/// Where the plot starts: after what is written beside its axis, or further if the key of the
/// first bar, turned, reaches further left than that.
fn get_plot_left(ticks: &[Mark], key_width: f64, is_key_turned: bool, band: f64) -> f64 {
    let mut room = get_longest_width(ticks.iter().map(|tick| &tick.text)) + LABEL_GAP;
    if is_key_turned {
        let key_reach = key_width * KEY_TURN.to_radians().cos() - band / 2.0;
        room = room.max(key_reach);
    }
    PADDING + room
}

/// How wide a chart is for the names of its runs to be in one line.
fn get_legend_width(runs: &[Run]) -> f64 {
    let mut width = 2.0 * PADDING - LEGEND_GAP;
    for run in runs {
        width += get_entry_width(run);
    }
    width
}

/// The room of the name of a run, with its square before it and the air after it.
fn get_entry_width(run: &Run) -> f64 {
    SWATCH_SIZE + LABEL_GAP + get_text_width(&run.name, FONT_SIZE) + LEGEND_GAP
}

/// Writes the name of each run above the chart, after a square of the colour of its bars.
fn paint_legend(picture: &mut Picture, runs: &[Run]) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.ink,
        anchor: Anchor::Start,
    };
    let y = PADDING + FONT_SIZE / 2.0;
    let mut left = PADDING;
    for (place, run) in runs.iter().enumerate() {
        let colour = picture.palette.get_run_colour(place);
        let bottom = y + SWATCH_SIZE / 2.0;
        let square = get_bar_path(left, bottom - SWATCH_SIZE, SWATCH_SIZE, bottom);
        picture.add_shape(&square, colour);
        picture.add_text(left + SWATCH_SIZE + LABEL_GAP, y, &run.name, lettering);
        left += get_entry_width(run);
    }
}

/// Draws a line across the chart at each tick with its number before it. The line at 0 is the
/// axis the bars stand on.
fn paint_axis(picture: &mut Picture, plot: &Plot, ticks: &[Mark]) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.quiet_ink,
        anchor: Anchor::End,
    };
    for tick in ticks {
        let y = plot.get_y(tick);
        let colour = if tick.height == 0.0 {
            picture.palette.axis
        } else {
            picture.palette.grid
        };
        let stroke = Stroke {
            colour,
            width: GRID_WIDTH,
        };
        picture.add_line(plot.left, y, plot.left + plot.width, y, stroke);
        picture.add_text(plot.left - LABEL_GAP, y, &tick.text, lettering);
    }
}

/// Draws each bar that is above 0. Its title says its run, if there are several, its key and how
/// high it is.
fn paint_bars(picture: &mut Picture, plot: &Plot, chart: &Chart) {
    let width = (plot.slot - BAR_GAP).min(MAX_BAR_WIDTH);
    let run_count = chart.runs.len();
    for (run_place, run) in chart.runs.iter().enumerate() {
        let colour = picture.palette.get_run_colour(run_place);
        for (key_place, bar) in run.bars.iter().enumerate() {
            if bar.height == 0.0 {
                continue;
            }
            let left = plot.get_bar_x(key_place, run_place, run_count) - width / 2.0;
            let path = get_bar_path(left, plot.get_y(bar), width, plot.bottom);
            let mut title = format!("{}: {}", chart.keys[key_place], bar.text);
            if run_count > 1 {
                title = format!("{}, {title}", run.name);
            }
            picture.add_titled_shape(&path, colour, &title);
        }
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

/// Whether what every bar stands for can be written above it without touching its neighbours'.
fn is_room_for_values(runs: &[Run], slot: f64) -> bool {
    let bars = runs.iter().flat_map(|run| &run.bars);
    get_longest_width(bars.map(|bar| &bar.text)) + COUNT_AIR <= slot
}

fn paint_values(picture: &mut Picture, plot: &Plot, runs: &[Run]) {
    let lettering = Lettering {
        size: FONT_SIZE,
        colour: picture.palette.ink,
        anchor: Anchor::Middle,
    };
    for (run_place, run) in runs.iter().enumerate() {
        for (key_place, bar) in run.bars.iter().enumerate() {
            let x = plot.get_bar_x(key_place, run_place, runs.len());
            let y = plot.get_y(bar) - LABEL_GAP - FONT_SIZE / 2.0;
            picture.add_text(x, y, &bar.text, lettering);
        }
    }
}

/// Writes each key under its bars: flat where there is room, and turned to end under them where
/// there is not.
fn paint_keys(picture: &mut Picture, plot: &Plot, keys: &[String], is_key_turned: bool) {
    let colour = picture.palette.quiet_ink;
    let y = plot.bottom + LABEL_GAP + FONT_SIZE / 2.0;
    for (place, key) in keys.iter().enumerate() {
        let x = plot.get_key_x(place);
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
    fn more_bars_have_less_room_each_and_then_make_a_wider_chart() {
        assert_eq!(get_slot(0, 1), MAX_BAND);
        assert_eq!(get_slot(4, 1), MAX_BAND);
        assert_eq!(get_slot(16, 1), 30.0);
        assert_eq!(get_slot(64, 1), MIN_BAND);
        assert_eq!(get_slot(2, 2), MAX_GROUPED_BAND);
        assert_eq!(get_slot(16, 2), MIN_BAND);
        assert_eq!(get_plot_width(64, get_slot(64, 1)), 1024.0);
        assert_eq!(get_plot_width(0, get_slot(0, 1)), EMPTY_WIDTH);
    }
}
