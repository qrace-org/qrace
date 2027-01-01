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

//! What a run counted is drawn as an SVG chart that is well formed and has a bar for each key.

use std::collections::BTreeMap;

use qrace::{ErrorKind, HistogramOptions, Theme, draw_histogram_of_runs_svg, draw_histogram_svg};

use crate::utils::snapshots::assert_matches_snapshot;
use crate::utils::xml::{Element, get_texts, read_drawing};

/// The elements a chart is made of: none runs a script or reads another file.
const ELEMENTS_DRAWN: [&str; 6] = ["svg", "rect", "line", "path", "title", "text"];

fn get_counts(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for (key, count) in pairs {
        counts.insert((*key).to_owned(), *count);
    }
    counts
}

/// Counts of every value of six bits, which differ from key to key and are the same each run.
fn get_counts_of_six_bits() -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for value in 0..64_u64 {
        let count = (value * 37 % 23) * 11 + value;
        counts.insert(format!("{value:06b}"), count);
    }
    counts
}

fn draw_default(counts: &BTreeMap<String, u64>) -> String {
    draw_histogram_svg(counts, &HistogramOptions::default())
}

#[test]
fn counts_are_drawn_as_a_bar_for_each_key_with_its_count_above_it() {
    let counts = get_counts(&[
        ("000", 498),
        ("001", 12),
        ("011", 0),
        ("110", 9),
        ("111", 505),
    ]);

    let svg = draw_default(&counts);

    assert_matches_snapshot("histogram.svg", &svg);
    let elements = read_drawing(&svg);
    let titles = get_texts(&elements, "title");
    assert_eq!(titles, ["000: 498", "001: 12", "110: 9", "111: 505"]);
    let texts = get_texts(&elements, "text");
    for text in [
        "498", "12", "0", "9", "505", "000", "001", "011", "110", "111",
    ] {
        assert!(texts.contains(&text), "{text} in {texts:?}");
    }
}

#[test]
fn a_bar_is_as_high_as_its_probability_if_asked() {
    let options = HistogramOptions {
        should_show_probabilities: true,
        ..HistogramOptions::default()
    };

    let svg = draw_histogram_svg(
        &get_counts(&[("00", 300), ("01", 1), ("11", 699)]),
        &options,
    );
    let none = read_drawing(&draw_histogram_svg(&get_counts(&[("0", 0)]), &options));

    let elements = read_drawing(&svg);
    let titles = get_texts(&elements, "title");
    assert_eq!(titles, ["00: 0.300", "01: 0.001", "11: 0.699"]);
    let texts = get_texts(&elements, "text");
    assert_eq!(texts[..4], ["0", "0.2", "0.4", "0.6"]);
    assert!(get_texts(&none, "title").is_empty());
}

#[test]
fn several_runs_have_a_bar_each_for_every_key_that_one_of_them_has() {
    let ideal = get_counts(&[("00", 512), ("11", 488)]);
    let noisy = get_counts(&[("00", 231), ("01", 14), ("10", 19), ("11", 236)]);
    let options = HistogramOptions {
        should_show_probabilities: true,
        ..HistogramOptions::default()
    };

    let svg = draw_histogram_of_runs_svg(&[("ideal", &ideal), ("noisy", &noisy)], &options);

    let svg = svg.expect("a chart of two runs");
    assert_matches_snapshot("histogram_of_runs.svg", &svg);
    let elements = read_drawing(&svg);
    let titles = get_texts(&elements, "title");
    let expected = [
        "ideal, 00: 0.512",
        "ideal, 11: 0.488",
        "noisy, 00: 0.462",
        "noisy, 01: 0.028",
        "noisy, 10: 0.038",
        "noisy, 11: 0.472",
    ];
    assert_eq!(titles, expected);
    let texts = get_texts(&elements, "text");
    assert_eq!(texts[..2], ["ideal", "noisy"]);
}

#[test]
fn one_named_run_is_drawn_as_its_counts_alone_are() {
    let counts = get_counts(&[("00", 503), ("11", 497)]);

    let svg = draw_histogram_of_runs_svg(&[("ideal", &counts)], &HistogramOptions::default());

    assert_eq!(svg, Ok(draw_default(&counts)));
}

#[test]
fn a_chart_of_no_run_or_of_more_than_it_has_colours_for_is_refused() {
    let counts = get_counts(&[("0", 1)]);

    for run_count in [0, 5] {
        let runs = vec![("run", &counts); run_count];
        let refusal = draw_histogram_of_runs_svg(&runs, &HistogramOptions::default()).unwrap_err();

        assert_eq!(refusal.kind, ErrorKind::InvalidInput);
        assert_eq!(
            refusal.message,
            format!("a histogram is of 1 to 4 runs, and is given {run_count}")
        );
    }
}

#[test]
fn many_keys_make_a_wider_chart_with_their_keys_turned_and_no_counts_above_the_bars() {
    let counts = get_counts_of_six_bits();

    let svg = draw_default(&counts);

    assert_matches_snapshot("histogram_of_64_keys.svg", &svg);
    let elements = read_drawing(&svg);
    let few = read_drawing(&draw_default(&get_counts(&[("0", 1), ("1", 2)])));
    let width: f64 = elements[0].get("width").parse().unwrap();
    let width_of_few: f64 = few[0].get("width").parse().unwrap();
    assert!(
        width > 1024.0 && width_of_few < 200.0,
        "{width} {width_of_few}"
    );
    let keys: Vec<&Element> = elements
        .iter()
        .filter(|element| element.get("transform").starts_with("rotate(-60 "))
        .collect();
    assert_eq!(keys.len(), 64);
    assert_eq!(keys[0].text, "000000");
    assert_eq!(keys[63].text, "111111");
    // The counts of the axis and the keys are all that is written.
    let texts = get_texts(&elements, "text");
    assert_eq!(texts[..6], ["0", "50", "100", "150", "200", "250"]);
    assert_eq!(texts.len(), 6 + 64);
}

#[test]
fn no_counts_are_a_chart_with_its_axis_and_no_bar() {
    let elements = read_drawing(&draw_default(&BTreeMap::new()));

    assert_eq!(elements[0].name, "svg");
    assert!(get_texts(&elements, "title").is_empty());
    assert_eq!(get_texts(&elements, "text"), ["0", "1"]);
}

#[test]
fn a_key_with_characters_of_xml_is_escaped() {
    let counts = get_counts(&[("a<b", 3), ("c&d", 4), ("e\"f>", 5)]);

    let svg = draw_default(&counts);

    let elements = read_drawing(&svg);
    let titles = get_texts(&elements, "title");
    assert_eq!(titles, ["a&lt;b: 3", "c&amp;d: 4", "e&quot;f&gt;: 5"]);
    let texts = get_texts(&elements, "text");
    for text in ["a&lt;b", "c&amp;d", "e&quot;f&gt;"] {
        assert!(texts.contains(&text), "{text} in {texts:?}");
    }
}

#[test]
fn every_chart_is_one_svg_element_that_is_well_formed_and_needs_no_other_file() {
    let charts = [
        BTreeMap::new(),
        get_counts(&[("0", 0)]),
        get_counts(&[("00", 503), ("11", 497)]),
        get_counts(&[("0 1", 1_000_000), ("1 0", 250_000)]),
        get_counts(&[("0", u64::MAX), ("1", 1)]),
        get_counts_of_six_bits(),
    ];

    for counts in charts {
        let svg = draw_default(&counts);

        let elements = read_drawing(&svg);
        let root = &elements[0];
        assert_eq!(root.name, "svg");
        assert_eq!(root.get("xmlns"), "http://www.w3.org/2000/svg");
        assert!(root.get("viewBox").starts_with("0 0 "), "{svg}");
        for element in &elements {
            assert!(
                ELEMENTS_DRAWN.contains(&element.name.as_str()),
                "<{}> in {svg}",
                element.name
            );
            assert_eq!(element.get("href"), "", "{svg}");
            assert_eq!(element.get("style"), "", "{svg}");
        }
    }
}

#[test]
fn an_axis_that_reaches_ten_thousand_is_written_short() {
    let counts = get_counts(&[("0", 60_000), ("1", 40_000)]);

    let elements = read_drawing(&draw_default(&counts));

    let texts = get_texts(&elements, "text");
    assert_eq!(texts[..4], ["0", "20K", "40K", "60K"]);
    assert!(texts.contains(&"60,000"), "{texts:?}");
}

#[test]
fn a_dark_chart_has_the_marks_of_a_light_one_in_other_colours() {
    let counts = get_counts(&[("00", 503), ("11", 497)]);
    let options = HistogramOptions {
        theme: Theme::Dark,
        ..HistogramOptions::default()
    };

    let dark = read_drawing(&draw_histogram_svg(&counts, &options));
    let light = read_drawing(&draw_default(&counts));

    assert_eq!(dark.len(), light.len());
    for (dark_element, light_element) in dark.iter().zip(&light) {
        assert_eq!(dark_element.name, light_element.name);
        assert_eq!(dark_element.text, light_element.text);
    }
    assert_eq!(dark[1].get("fill"), "#191919");
    assert_eq!(light[1].get("fill"), "#ffffff");
}

#[test]
fn a_scale_changes_the_size_a_chart_is_shown_at_and_nothing_of_the_chart() {
    let counts = get_counts(&[("00", 503), ("11", 497)]);
    let options = HistogramOptions {
        scale: 2.0,
        ..HistogramOptions::default()
    };

    let doubled = read_drawing(&draw_histogram_svg(&counts, &options));
    let plain = read_drawing(&draw_default(&counts));

    let height: f64 = plain[0].get("height").parse().unwrap();
    let doubled_height: f64 = doubled[0].get("height").parse().unwrap();
    assert_eq!(doubled_height, 2.0 * height);
    assert_eq!(doubled[0].get("viewBox"), plain[0].get("viewBox"));
    assert_eq!(doubled[1..], plain[1..]);
}
