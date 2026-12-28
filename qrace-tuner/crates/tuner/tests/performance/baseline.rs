// This code is part of rfqontrol-tuner.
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

//! The measures of a run, and how they compare with the baseline recorded on the same machine
//!
//! A measure's name ends in its unit, which says which way is better: less of `s`, `ms`
//! and `MiB`, more of a rate, `/s`.

use std::path::Path;

/// How much worse than the baseline a measure may be
const ALLOWED_WORSENING: f64 = 0.10;
/// A worsening this small is noise however large it is relative to the baseline
const NOISE_FLOORS: [(&str, f64); 3] = [("ms", 0.5), ("s", 0.05), ("MiB", 5.0)];

/// The measures of a run, in the order they were taken
pub type Measures = Vec<(String, f64)>;

/// The median of each measure over the runs
pub fn get_medians(runs: &[Measures]) -> Measures {
    let mut medians = Measures::new();
    for (name, _) in &runs[0] {
        let mut values = Vec::new();
        for run in runs {
            if let Some(value) = get_value(run, name) {
                values.push(value);
            }
        }
        values.sort_by(f64::total_cmp);
        medians.push((name.clone(), values[values.len() / 2]));
    }
    medians
}

/// The measures of a file [`write`] wrote
pub fn read(file: &Path) -> Measures {
    let text = std::fs::read_to_string(file)
        .unwrap_or_else(|error| panic!("{}: {error}; record one first", file.display()));
    let mut measures = Measures::new();
    for line in text.lines().skip(1) {
        if let Some((name, value)) = line.rsplit_once(',') {
            measures.push((name.to_owned(), value.parse().expect("a number")));
        }
    }
    measures
}

/// Writes the measures as CSV, to three decimals
pub fn write(file: &Path, measures: &Measures) {
    let mut text = String::from("measure,value\n");
    for (name, value) in measures {
        text.push_str(&format!("{name},{value:.3}\n"));
    }
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    std::fs::write(file, text).expect("the measures written");
}

/// The measures of the run worse than the baseline allows, each with both values
pub fn get_worse(baseline: &Measures, run: &Measures) -> Vec<String> {
    let mut worse = Vec::new();
    for (name, value) in run {
        let Some(base) = get_value(baseline, name) else {
            continue;
        };
        let worsening = if name.ends_with("/s") {
            base - value
        } else {
            value - base
        };
        if worsening > base.abs() * ALLOWED_WORSENING && worsening > get_noise_floor(name) {
            worse.push(format!("{name}: {value:.3} against {base:.3}"));
        }
    }
    worse
}

/// Prints the run beside the baseline
pub fn print(baseline: &Measures, run: &Measures) {
    println!("{:48}{:>14}{:>14}", "", "baseline", "this run");
    for (name, value) in run {
        let base = match get_value(baseline, name) {
            Some(base) => format!("{base:.3}"),
            None => "-".to_owned(),
        };
        println!("{name:48}{base:>14}{value:>14.3}");
    }
}

/// The value of the measure `name`, if it was taken
fn get_value(measures: &Measures, name: &str) -> Option<f64> {
    for (other, value) in measures {
        if other == name {
            return Some(*value);
        }
    }
    None
}

/// The worsening of the measure that is noise, by its unit
fn get_noise_floor(name: &str) -> f64 {
    for (unit, floor) in NOISE_FLOORS {
        if name.ends_with(&format!(" {unit}")) {
            return floor;
        }
    }
    0.0
}
